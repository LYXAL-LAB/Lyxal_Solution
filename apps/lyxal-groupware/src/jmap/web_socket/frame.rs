// SPDX-License-Identifier: AGPL-3.0-only

//! Trames WebSocket côté serveur (RFC 6455 §5), sans extension. L'en-tête et les codes de fermeture
//! viennent de `tungstenite` ; la lecture et l'écriture sont ici, parce que la place d'un message
//! doit être prise dans le budget du nœud **avant** ses octets, et rendue avec lui.
//!
//! Lecture et écriture peuvent être abandonnées à tout moment sans rien perdre : l'avancement est
//! dans [`Reader`] et [`Writer`], jamais dans le futur.

use axum::body::Bytes;
use lyxal_mail::net::MemoryReservation;
use std::io::Cursor;
use std::time::Duration;
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};
use tokio::time::Instant;
pub(super) use tungstenite::protocol::frame::coding::CloseCode;
use tungstenite::protocol::frame::coding::{Control, Data, OpCode};
use tungstenite::protocol::frame::FrameHeader;

/// Première place d'un message ; elle double ensuite.
const FIRST_CAPACITY: usize = 4 * 1024;
/// Contenu d'une trame de contrôle au plus.
const MAX_CONTROL: usize = 125;
/// En-tête le plus long.
const MAX_HEADER: usize = 14;

/// Ce qu'un client a envoyé.
#[derive(Debug)]
pub(super) enum Incoming {
    /// Message entier, en UTF-8, et la mémoire qui le compte.
    Text(Vec<u8>, MemoryReservation),
    Ping(Vec<u8>),
    Pong,
    /// Demande de fermeture.
    Close,
}

/// Connexion à fermer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Broken {
    /// Client parti.
    Gone,
    /// Faute du client, ou mémoire du nœud épuisée : le code à lui donner.
    Close(CloseCode),
}

/// Trame en cours de lecture.
#[derive(Clone, Copy)]
struct Frame {
    opcode: OpCode,
    last: bool,
    mask: [u8; 4],
    length: usize,
    read: usize,
}

/// Lecture des messages d'un client.
pub(super) struct Reader<R> {
    io: R,
    header: [u8; MAX_HEADER],
    have: usize,
    frame: Option<Frame>,
    /// Contenu de la trame de contrôle en cours.
    control: Vec<u8>,
    /// Message en cours, trame après trame.
    message: Option<Partial>,
    max: usize,
    /// Réserve vide d'un message.
    memory: Box<dyn Fn() -> MemoryReservation + Send>,
    /// Temps laissé à un message pour arriver en entier.
    timeout: Duration,
}

struct Partial {
    bytes: Vec<u8>,
    memory: MemoryReservation,
    deadline: Instant,
}

impl<R: AsyncRead + Unpin> Reader<R> {
    /// Messages de `max` octets au plus, chacun dans une réserve neuve de `memory`.
    pub(super) fn new(
        io: R,
        max: usize,
        memory: impl Fn() -> MemoryReservation + Send + 'static,
        timeout: Duration,
    ) -> Self {
        Self {
            io,
            header: [0; MAX_HEADER],
            have: 0,
            frame: None,
            control: Vec::new(),
            message: None,
            max,
            memory: Box::new(memory),
            timeout,
        }
    }

    /// Message ou trame de contrôle suivant.
    pub(super) async fn next(&mut self) -> Result<Incoming, Broken> {
        loop {
            // Un message commencé garde de la mémoire : il doit finir
            let deadline = self.message.as_ref().map(|message| message.deadline);
            let read = match deadline {
                Some(deadline) => tokio::time::timeout_at(deadline, self.advance())
                    .await
                    .unwrap_or(Err(Broken::Close(CloseCode::Policy))),
                None => self.advance().await,
            };
            if let Some(incoming) = read? {
                return Ok(incoming);
            }
        }
    }

    /// Attend que le client ferme à son tour, sans plus rien servir.
    pub(super) async fn closed(&mut self) {
        while !matches!(self.next().await, Ok(Incoming::Close) | Err(_)) {}
    }

    /// Jette ce qui arrive encore, jusqu'à la fin du flux : après une faute, les trames ne se
    /// lisent plus.
    pub(super) async fn drain(&mut self) {
        let mut ignored = [0; 1024];
        while matches!(self.io.read(&mut ignored).await, Ok(read) if read > 0) {}
    }

    /// Lit un en-tête, ou une part d'un contenu.
    async fn advance(&mut self) -> Result<Option<Incoming>, Broken> {
        let frame = match self.frame {
            Some(frame) => frame,
            None => self.read_header().await?,
        };
        if !self.read_payload(frame).await? {
            return Ok(None);
        }
        self.frame = None;
        self.finished(frame)
    }

    async fn read_header(&mut self) -> Result<Frame, Broken> {
        loop {
            let needed = match self.header[..self.have] {
                [_, second, ..] => {
                    let length = match second & 0x7f {
                        126 => 2,
                        127 => 8,
                        _ => 0,
                    };
                    2 + length + if second & 0x80 == 0 { 0 } else { 4 }
                }
                _ => 2,
            };
            if self.have == needed {
                break;
            }
            let read = self.io.read(&mut self.header[self.have..needed]).await;
            match read {
                Ok(0) | Err(_) => return Err(Broken::Gone),
                Ok(read) => self.have += read,
            }
        }
        let fault = Broken::Close(CloseCode::Protocol);
        let parsed = FrameHeader::parse(&mut Cursor::new(&self.header[..self.have]));
        self.have = 0;
        let (header, length) = parsed.ok().flatten().ok_or(fault)?;
        let (Some(mask), false) = (header.mask, header.rsv1 | header.rsv2 | header.rsv3) else {
            return Err(fault);
        };
        let length = usize::try_from(length).unwrap_or(usize::MAX);
        match header.opcode {
            OpCode::Control(_) if !header.is_final || length > MAX_CONTROL => return Err(fault),
            OpCode::Control(_) => {}
            // Une suite sans début, ou un début avant la fin du précédent
            OpCode::Data(kind) if (kind == Data::Continue) != self.message.is_some() => {
                return Err(fault)
            }
            OpCode::Data(Data::Binary) => return Err(Broken::Close(CloseCode::Unsupported)),
            OpCode::Data(_) => {
                let known = self.message.as_ref().map_or(0, |known| known.bytes.len());
                if known.saturating_add(length) > self.max {
                    return Err(Broken::Close(CloseCode::Size));
                }
                self.message.get_or_insert_with(|| Partial {
                    bytes: Vec::new(),
                    memory: (self.memory)(),
                    deadline: Instant::now() + self.timeout,
                });
            }
        }
        let frame = Frame {
            opcode: header.opcode,
            last: header.is_final,
            mask,
            length,
            read: 0,
        };
        self.frame = Some(frame);
        Ok(frame)
    }

    /// Lit une part du contenu ; vrai quand la trame est entière.
    async fn read_payload(&mut self, mut frame: Frame) -> Result<bool, Broken> {
        let left = frame.length - frame.read;
        if left == 0 {
            return Ok(true);
        }
        let bytes = match (&mut self.message, frame.opcode) {
            (Some(message), OpCode::Data(_)) => {
                message.make_room(left)?;
                &mut message.bytes
            }
            _ => &mut self.control,
        };
        let start = bytes.len();
        // Jamais au-delà de la place comptée
        let room = match frame.opcode {
            OpCode::Data(_) => left.min(bytes.capacity() - start),
            OpCode::Control(_) => left,
        };
        let read = (&mut self.io).take(room as u64).read_buf(bytes).await;
        let read = read.map_err(|_| Broken::Gone)?;
        if read == 0 {
            return Err(Broken::Gone);
        }
        for (index, byte) in bytes[start..].iter_mut().enumerate() {
            *byte ^= frame.mask[(frame.read + index) % 4];
        }
        frame.read += read;
        self.frame = Some(frame);
        Ok(frame.read == frame.length)
    }

    /// Trame entière : ce qu'elle finit.
    fn finished(&mut self, frame: Frame) -> Result<Option<Incoming>, Broken> {
        let kind = match frame.opcode {
            OpCode::Data(_) if !frame.last => return Ok(None),
            OpCode::Data(_) => {
                let Some(message) = self.message.take() else {
                    return Ok(None);
                };
                if std::str::from_utf8(&message.bytes).is_err() {
                    return Err(Broken::Close(CloseCode::Invalid));
                }
                return Ok(Some(Incoming::Text(message.bytes, message.memory)));
            }
            OpCode::Control(kind) => kind,
        };
        let content = std::mem::take(&mut self.control);
        match kind {
            Control::Ping => Ok(Some(Incoming::Ping(content))),
            Control::Pong => Ok(Some(Incoming::Pong)),
            Control::Close if is_close(&content) => Ok(Some(Incoming::Close)),
            _ => Err(Broken::Close(CloseCode::Protocol)),
        }
    }
}

impl Partial {
    /// Place comptée pour une part au moins des `left` octets attendus. Elle suit ce qui arrive, pas
    /// ce que le client annonce.
    fn make_room(&mut self, left: usize) -> Result<(), Broken> {
        let (length, capacity) = (self.bytes.len(), self.bytes.capacity());
        if length < capacity {
            return Ok(());
        }
        let wanted = length + left;
        let capacity = wanted.min((capacity * 2).max(FIRST_CAPACITY));
        if !self.memory.reserve_to(capacity as u64) {
            return Err(Broken::Close(CloseCode::Again));
        }
        self.bytes.reserve_exact(capacity - length);
        Ok(())
    }
}

/// Contenu permis d'une trame de fermeture : rien, ou un code et un texte en UTF-8.
fn is_close(content: &[u8]) -> bool {
    match content {
        [] => true,
        [high, low, reason @ ..] => {
            let code = CloseCode::from(u16::from_be_bytes([*high, *low]));
            code.is_allowed() && std::str::from_utf8(reason).is_ok()
        }
        [_] => false,
    }
}

/// Message en attente ou en cours d'écriture, avec ce qui le compte.
struct Outgoing {
    header: Bytes,
    content: Bytes,
    _held: Box<dyn Send>,
}

/// Écriture vers un client : un message à la fois, et une trame de contrôle entre deux.
pub(super) struct Writer<W> {
    io: W,
    current: Option<Outgoing>,
    message: Option<Outgoing>,
    /// La dernière demandée suffit (RFC 6455 §5.5.3).
    control: Option<Outgoing>,
    /// Tout ce qui a été écrit a quitté les tampons.
    flushed: bool,
}

fn frame(opcode: OpCode, content: Bytes, held: Box<dyn Send>) -> Outgoing {
    let header = FrameHeader {
        opcode,
        ..FrameHeader::default()
    };
    let length = content.len() as u64;
    let mut written = Vec::with_capacity(header.len(length));
    // Écrire dans un `Vec` ne peut pas échouer
    let _ = header.format(length, &mut written);
    Outgoing {
        header: written.into(),
        content,
        _held: held,
    }
}

impl<W: AsyncWrite + Unpin> Writer<W> {
    pub(super) fn new(io: W) -> Self {
        Self {
            io,
            current: None,
            message: None,
            control: None,
            flushed: true,
        }
    }

    /// Vrai si un message peut être remis : le précédent est parti.
    pub(super) fn is_ready(&self) -> bool {
        self.message.is_none()
            && self
                .current
                .as_ref()
                .is_none_or(|current| current.content.len() <= MAX_CONTROL)
    }

    /// Vrai si tout est parti.
    pub(super) fn is_idle(&self) -> bool {
        self.flushed && self.message.is_none() && self.current.is_none()
    }

    /// Message suivant, quand [`Self::is_ready`] ; `held` est rendu une fois le message parti.
    pub(super) fn text(&mut self, content: Bytes, held: impl Send + 'static) {
        self.message = Some(frame(OpCode::Data(Data::Text), content, Box::new(held)));
    }

    pub(super) fn ping(&mut self) {
        self.control = Some(frame(
            OpCode::Control(Control::Ping),
            Bytes::new(),
            Box::new(()),
        ));
    }

    pub(super) fn pong(&mut self, content: Vec<u8>) {
        let kind = OpCode::Control(Control::Pong);
        self.control = Some(frame(kind, content.into(), Box::new(())));
    }

    /// Finit une fois parti tout ce qui attendait ; attend pour toujours s'il n'y a rien. Rend
    /// `Err` si le client ne lit plus.
    pub(super) async fn run(&mut self) -> Result<(), Broken> {
        if self.is_idle() && self.control.is_none() {
            std::future::pending::<()>().await;
        }
        self.flush().await
    }

    async fn flush(&mut self) -> Result<(), Broken> {
        loop {
            if self.current.is_none() {
                self.current = self.control.take().or_else(|| self.message.take());
            }
            let Some(current) = &mut self.current else {
                self.io.flush().await.map_err(|_| Broken::Gone)?;
                self.flushed = true;
                return Ok(());
            };
            self.flushed = false;
            let part = if current.header.is_empty() {
                &mut current.content
            } else {
                &mut current.header
            };
            if part.is_empty() {
                self.current = None;
                continue;
            }
            match self.io.write(part).await {
                Ok(0) | Err(_) => return Err(Broken::Gone),
                Ok(written) => drop(part.split_to(written)),
            }
        }
    }

    /// Envoie la trame de fermeture et ferme le flux. Un message déjà commencé ne finit pas : la
    /// connexion est alors seulement coupée.
    pub(super) async fn close(&mut self, code: CloseCode) -> Result<(), Broken> {
        (self.message, self.control) = (None, None);
        let begun = self
            .current
            .as_ref()
            .is_some_and(|current| current.content.len() > MAX_CONTROL);
        if !begun {
            let content = Bytes::copy_from_slice(&u16::from(code).to_be_bytes());
            let kind = OpCode::Control(Control::Close);
            self.control = Some(frame(kind, content, Box::new(())));
            self.flush().await?;
        }
        self.io.shutdown().await.map_err(|_| Broken::Gone)
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod tests {
    use super::*;
    use lyxal_mail::net::{MemoryBudget, MemoryClass};
    use std::pin::Pin;
    use std::task::{Context, Poll};
    use tungstenite::protocol::{Message, Role, WebSocketConfig};
    use tungstenite::WebSocket;

    const MASK: [u8; 4] = [7, 0, 255, 90];

    /// Octets remis par morceaux d'une taille tirée au hasard, avec des attentes.
    struct Pieces(Vec<u8>, fastrand::Rng);

    impl AsyncRead for Pieces {
        fn poll_read(
            mut self: Pin<&mut Self>,
            cx: &mut Context<'_>,
            buffer: &mut tokio::io::ReadBuf<'_>,
        ) -> Poll<std::io::Result<()>> {
            if !self.0.is_empty() && self.1.u8(0..4) == 0 {
                cx.waker().wake_by_ref();
                return Poll::Pending;
            }
            let length = self
                .1
                .usize(1..=20)
                .min(self.0.len())
                .min(buffer.remaining());
            buffer.put_slice(&self.0.drain(..length).collect::<Vec<_>>());
            Poll::Ready(Ok(()))
        }
    }

    fn frame(first: u8, content: &[u8], mask: Option<[u8; 4]>) -> Vec<u8> {
        let masked = if mask.is_some() { 0x80 } else { 0 };
        let mut frame = vec![first];
        match content.len() {
            length @ 0..=125 => frame.push(masked | u8::try_from(length).unwrap()),
            length @ 126..=0xffff => {
                frame.push(masked | 126);
                frame.extend(u16::try_from(length).unwrap().to_be_bytes());
            }
            length => {
                frame.push(masked | 127);
                frame.extend((length as u64).to_be_bytes());
            }
        }
        frame.extend(mask.iter().flatten());
        let mask = mask.unwrap_or_default();
        frame.extend(
            content
                .iter()
                .enumerate()
                .map(|(i, byte)| byte ^ mask[i % 4]),
        );
        frame
    }

    fn masked(first: u8, content: &[u8]) -> Vec<u8> {
        frame(first, content, Some(MASK))
    }

    fn reader(bytes: Vec<u8>, max: usize, budget: &MemoryBudget) -> Reader<Pieces> {
        let budget = budget.clone();
        let memory = move || budget.reservation(MemoryClass::Read, 32 << 20);
        let pieces = Pieces(bytes, fastrand::Rng::new());
        Reader::new(pieces, max, memory, Duration::from_secs(30))
    }

    /// Tout ce que rend une suite d'octets, puis ce qui l'arrête. Chaque lecture est abandonnée de
    /// temps en temps : rien ne doit se perdre.
    async fn read(bytes: Vec<u8>, max: usize) -> (Vec<String>, Broken) {
        let budget = MemoryBudget::new(64 << 20);
        let mut reader = reader(bytes, max, &budget);
        let mut found = Vec::new();
        let end = loop {
            let read = tokio::select! {
                biased;
                read = reader.next() => read,
                () = tokio::task::yield_now() => continue,
            };
            found.push(match read {
                Ok(Incoming::Text(text, _)) => format!("text {}", String::from_utf8(text).unwrap()),
                Ok(Incoming::Ping(content)) => format!("ping {content:?}"),
                Ok(Incoming::Pong) => "pong".to_owned(),
                Ok(Incoming::Close) => "close".to_owned(),
                Err(end) => break end,
            });
        };
        drop(reader);
        assert_eq!(budget.used(), 0);
        (found, end)
    }

    #[tokio::test]
    async fn messages_are_read_whole_and_faults_named() {
        let long = "é".repeat(50_000);
        let bytes = [
            masked(0x81, b"un"),
            masked(0x01, b"d"),
            masked(0x89, b"ici"),
            masked(0x00, b"eu"),
            masked(0x8a, b""),
            masked(0x80, b"x"),
            masked(0x81, long.as_bytes()),
            masked(0x81, b""),
            masked(0x88, &[3, 232, b'o', b'k']),
        ];
        let (found, end) = read(bytes.concat(), 100_000).await;
        let expected = [
            "text un".to_owned(),
            "ping [105, 99, 105]".to_owned(),
            "pong".to_owned(),
            "text deux".to_owned(),
            format!("text {long}"),
            "text ".to_owned(),
            "close".to_owned(),
        ];
        assert_eq!((found, end), (expected.to_vec(), Broken::Gone));

        let half = masked(0x01, b"debut");
        for (bytes, code) in [
            (frame(0x81, b"sans masque", None), CloseCode::Protocol),
            (masked(0xc1, b"compresse"), CloseCode::Protocol),
            (masked(0x80, b"suite de rien"), CloseCode::Protocol),
            ([half.clone(), half.clone()].concat(), CloseCode::Protocol),
            (masked(0x83, b""), CloseCode::Protocol),
            (masked(0x8b, b""), CloseCode::Protocol),
            (masked(0x09, b"ping en morceaux"), CloseCode::Protocol),
            (masked(0x89, &[0; 126]), CloseCode::Protocol),
            (masked(0x88, &[3]), CloseCode::Protocol),
            (masked(0x88, &1005u16.to_be_bytes()), CloseCode::Protocol),
            (masked(0x82, b"binaire"), CloseCode::Unsupported),
            (masked(0x81, &[0xc3]), CloseCode::Invalid),
            (masked(0x81, &[b'a'; 1_001]), CloseCode::Size),
            (
                [masked(0x01, &[b'a'; 600]), masked(0x80, &[b'a'; 401])].concat(),
                CloseCode::Size,
            ),
            // Longueur annoncée, jamais reçue
            ([&[0x81, 0xff][..], &[0xff; 12]].concat(), CloseCode::Size),
        ] {
            assert_eq!(read(bytes, 1_000).await, (vec![], Broken::Close(code)));
        }
    }

    /// Un client qui annonce beaucoup sans rien envoyer ne prend rien ; un message inachevé finit.
    #[tokio::test(start_paused = true)]
    async fn memory_follows_what_arrives_and_does_not_wait() {
        let budget = MemoryBudget::new(64 << 20);
        let (mut client, server) = tokio::io::duplex(1 << 20);
        let taken = budget.clone();
        let memory = move || taken.reservation(MemoryClass::Read, 32 << 20);
        let mut reader = Reader::new(server, 10_000_000, memory, Duration::from_secs(30));
        let announced = [&[0x81, 0xff][..], &9_000_000u64.to_be_bytes(), &MASK].concat();
        client.write_all(&announced).await.unwrap();
        client.write_all(&[0; 5_000]).await.unwrap();
        let started = Instant::now();
        assert_eq!(
            reader.next().await.unwrap_err(),
            Broken::Close(CloseCode::Policy)
        );
        assert_eq!(started.elapsed().as_secs(), 30);
        assert_eq!(budget.used(), 64 << 10);
        drop(reader);
        assert_eq!(budget.used(), 0);

        // Plus de mémoire : dit comme tel
        let full = MemoryBudget::new(64 << 10);
        let mut reader = self::reader(masked(0x81, &[b'a'; 200_000]), 1 << 20, &full);
        let end = loop {
            if let Err(end) = reader.next().await {
                break end;
            }
        };
        assert_eq!(end, Broken::Close(CloseCode::Again));
    }

    /// Suites de trames tirées au hasard, justes et fausses : même lecture que `tungstenite`.
    #[tokio::test]
    async fn random_frames_are_read_as_tungstenite_does() {
        // Fermeture demandée, puis une suite fausse
        let known = std::iter::once(5_790_533_647_162_178_878);
        let drawn = std::iter::repeat_with(|| fastrand::u64(..)).take(3_000);
        for seed in known.chain(drawn) {
            let mut rng = fastrand::Rng::with_seed(seed);
            let mut bytes = Vec::new();
            for _ in 0..rng.usize(1..8) {
                let first = match rng.u8(0..12) {
                    0..=3 => 0x81,
                    4 | 5 => 0x01,
                    6 | 7 => 0x80,
                    8 => 0x00,
                    9 => 0x89,
                    10 => 0x8a,
                    _ => rng.u8(..),
                };
                let length = *rng.choice(&[0, 1, 3, 125, 126, 300, 70_000]).unwrap();
                let content = vec![if rng.u8(0..20) == 0 { 0xff } else { b'a' }; length];
                let mask = [rng.u8(..), rng.u8(..), rng.u8(..), rng.u8(..)];
                bytes.extend(frame(first, &content, (rng.u8(0..30) > 0).then_some(mask)));
            }
            if rng.u8(0..4) == 0 {
                bytes.truncate(rng.usize(0..=bytes.len()));
            }
            let (found, end) = read(bytes.clone(), 100_000).await;

            let config = WebSocketConfig::default()
                .max_message_size(Some(100_000))
                .max_frame_size(Some(100_000));
            let stream = Both(std::io::Cursor::new(bytes));
            let mut oracle = WebSocket::from_raw_socket(stream, Role::Server, Some(config));
            let mut expected = Vec::new();
            // Texte faux vu avant la fin de son message : ici, à la fin seulement
            let mut early = false;
            let refused = loop {
                match oracle.read() {
                    Ok(Message::Text(text)) => expected.push(format!("text {text}")),
                    Ok(Message::Ping(content)) => expected.push(format!("ping {:?}", &content[..])),
                    Ok(Message::Pong(_)) => expected.push("pong".to_owned()),
                    Ok(Message::Close(_)) => {
                        expected.push("close".to_owned());
                        break false;
                    }
                    // Refusé ici, accepté par `tungstenite`
                    Ok(Message::Binary(_)) => break true,
                    Ok(Message::Frame(_)) => {}
                    Err(tungstenite::Error::Io(_) | tungstenite::Error::ConnectionClosed) => {
                        break false
                    }
                    Err(tungstenite::Error::Protocol(
                        tungstenite::error::ProtocolError::ResetWithoutClosingHandshake,
                    )) => break false,
                    Err(tungstenite::Error::Utf8(_)) => {
                        early = true;
                        break true;
                    }
                    Err(_) => break true,
                }
            };
            // Une faute peut être vue plus tôt ici (binaire, taille) : jamais un message de plus
            let common = found.len().min(expected.len());
            assert_eq!(found[..common], expected[..common], "graine {seed}");
            if early {
                let more = &found[common..];
                assert!(
                    more.iter().all(|other| !other.starts_with("text")),
                    "graine {seed}"
                );
                continue;
            }
            match end {
                Broken::Gone if !refused => assert!(found.len() >= expected.len(), "graine {seed}"),
                Broken::Gone => panic!("faute non vue, graine {seed}"),
                // `tungstenite` s'arrête à une demande de fermeture ; ici, l'appelant
                Broken::Close(_) => assert!(
                    found.len() <= expected.len()
                        || expected.last().is_some_and(|last| last == "close"),
                    "graine {seed}"
                ),
            }
        }
    }

    /// Flux synchrone qui ne garde rien de ce qui lui est écrit.
    struct Both(std::io::Cursor<Vec<u8>>);

    impl std::io::Read for Both {
        fn read(&mut self, buffer: &mut [u8]) -> std::io::Result<usize> {
            std::io::Read::read(&mut self.0, buffer)
        }
    }

    impl std::io::Write for Both {
        fn write(&mut self, buffer: &[u8]) -> std::io::Result<usize> {
            Ok(buffer.len())
        }

        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    /// Ce qui est écrit, même interrompu, se lit comme l'attend un client.
    #[tokio::test]
    async fn what_is_written_is_read_by_a_client() {
        let (mut client, server) = tokio::io::duplex(37);
        let mut writer = Writer::new(server);
        let long = "a".repeat(100_000);
        let write = async {
            for text in ["un", &long, "trois"] {
                while !writer.is_ready() {
                    let _ = tokio::time::timeout(Duration::from_micros(200), writer.run()).await;
                }
                writer.text(Bytes::copy_from_slice(text.as_bytes()), ());
                writer.pong(b"p".to_vec());
            }
            while !writer.is_idle() {
                let _ = tokio::time::timeout(Duration::from_micros(200), writer.run()).await;
            }
            writer.close(CloseCode::Away).await.unwrap();
        };
        let mut bytes = Vec::new();
        let (_, read) = tokio::join!(write, client.read_to_end(&mut bytes));
        read.unwrap();
        let mut socket =
            WebSocket::from_raw_socket(Both(std::io::Cursor::new(bytes)), Role::Client, None);
        let mut texts = Vec::new();
        let mut pongs = 0;
        loop {
            match socket.read().unwrap() {
                Message::Text(text) => texts.push(text.to_string()),
                Message::Pong(content) => {
                    assert_eq!(&content[..], b"p");
                    pongs += 1;
                }
                Message::Close(close) => {
                    assert_eq!(close.unwrap().code, CloseCode::Away);
                    break;
                }
                other => panic!("{other:?}"),
            }
        }
        assert_eq!(texts, ["un", &long, "trois"]);
        assert!(pongs >= 1);
    }
}
