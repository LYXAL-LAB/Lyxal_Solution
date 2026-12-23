//! Faux fournisseur HTTP sur la boucle locale pour les essais d'exécution : réponses préparées
//! par chemin (statut, en-têtes, corps, délai), puis `200 {}` ; chaque requête reçue est notée
//! (méthode, chemin, paramètres, en-têtes, corps). Les hôtes déclarés des connecteurs y sont
//! menés par le résolveur des essais (`StaticResolver`), l'adresse `https://` étant appelée en
//! HTTP par le client sortant des essais.

use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde_json::Value;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

/// Requête reçue.
#[derive(Debug, Clone)]
pub struct Received {
    pub method: String,
    /// Cible reçue telle quelle (chemin et paramètres encodés).
    pub target: String,
    pub path: String,
    /// Paramètres décodés, dans l'ordre (un nom peut revenir).
    pub query: Vec<(String, String)>,
    /// En-têtes, noms en minuscules.
    pub headers: HashMap<String, String>,
    pub body: Vec<u8>,
}

impl Received {
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers.get(name).map(String::as_str)
    }

    pub fn json(&self) -> Value {
        serde_json::from_slice(&self.body).expect("corps JSON")
    }

    pub fn form(&self) -> HashMap<String, String> {
        pairs(&String::from_utf8_lossy(&self.body))
            .into_iter()
            .collect()
    }

    pub fn text(&self) -> String {
        String::from_utf8(self.body.clone()).expect("corps texte")
    }
}

/// Paires décodées d'un texte `application/x-www-form-urlencoded`.
fn pairs(text: &str) -> Vec<(String, String)> {
    lyxal_outbound::Url::parse(&format!("http://x/?{text}"))
        .map(|url| url.query_pairs().into_owned().collect())
        .unwrap_or_default()
}

/// Réponse préparée.
#[derive(Debug, Clone)]
pub struct Reply {
    pub status: u16,
    pub headers: Vec<(String, String)>,
    pub body: String,
    pub delay: Duration,
}

impl Reply {
    pub fn json(status: u16, body: Value) -> Self {
        Self {
            status,
            headers: vec![("content-type".into(), "application/json".into())],
            body: if body.is_null() {
                String::new()
            } else {
                body.to_string()
            },
            delay: Duration::from_millis(5),
        }
    }

    /// En-tête de la réponse (remplace celui de même nom).
    pub fn header(mut self, name: &str, value: &str) -> Self {
        self.headers
            .retain(|(known, _)| !known.eq_ignore_ascii_case(name));
        self.headers.push((name.to_string(), value.to_string()));
        self
    }

    pub fn after(mut self, delay: Duration) -> Self {
        self.delay = delay;
        self
    }
}

#[derive(Clone)]
pub struct Provider {
    pub address: std::net::SocketAddr,
    pub base: String,
    replies: Arc<Mutex<HashMap<String, VecDeque<Reply>>>>,
    received: Arc<Mutex<Vec<Received>>>,
}

impl Provider {
    pub async fn start() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("écoute");
        let address = listener.local_addr().expect("adresse");
        let provider = Self {
            address,
            base: format!("http://{address}"),
            replies: Arc::new(Mutex::new(HashMap::new())),
            received: Arc::new(Mutex::new(Vec::new())),
        };
        let server = provider.clone();
        tokio::spawn(async move {
            while let Ok((stream, _)) = listener.accept().await {
                let server = server.clone();
                tokio::spawn(async move { server.serve(stream).await });
            }
        });
        provider
    }

    /// Réponse servie à la prochaine requête sur `path`.
    pub fn reply(&self, path: &str, reply: Reply) {
        self.replies
            .lock()
            .expect("verrou")
            .entry(path.to_string())
            .or_default()
            .push_back(reply);
    }

    /// Requêtes reçues sur `path`.
    pub fn received(&self, path: &str) -> Vec<Received> {
        self.received
            .lock()
            .expect("verrou")
            .iter()
            .filter(|seen| seen.path == path)
            .cloned()
            .collect()
    }

    /// Toutes les requêtes reçues.
    pub fn all(&self) -> Vec<Received> {
        self.received.lock().expect("verrou").clone()
    }

    async fn serve(&self, mut stream: TcpStream) {
        let mut buffer = Vec::new();
        let mut chunk = [0u8; 8192];
        let head_end = loop {
            if let Some(at) = buffer.windows(4).position(|w| w == b"\r\n\r\n") {
                break at + 4;
            }
            match stream.read(&mut chunk).await {
                Ok(0) | Err(_) => return,
                Ok(n) => buffer.extend_from_slice(&chunk[..n]),
            }
        };
        let head = String::from_utf8_lossy(&buffer[..head_end]).to_string();
        let mut lines = head.split("\r\n");
        let mut first = lines.next().unwrap_or_default().split(' ');
        let method = first.next().unwrap_or_default().to_string();
        let target = first.next().unwrap_or_default().to_string();
        let headers: HashMap<String, String> = lines
            .filter_map(|line| line.split_once(':'))
            .map(|(name, value)| (name.trim().to_ascii_lowercase(), value.trim().to_string()))
            .collect();
        let length: usize = headers
            .get("content-length")
            .and_then(|value| value.parse().ok())
            .unwrap_or(0);
        while buffer.len() < head_end + length {
            match stream.read(&mut chunk).await {
                Ok(0) | Err(_) => return,
                Ok(n) => buffer.extend_from_slice(&chunk[..n]),
            }
        }
        let body = buffer[head_end..head_end + length].to_vec();
        let (path, query) = match target.split_once('?') {
            Some((path, query)) => (path.to_string(), query.to_string()),
            None => (target.clone(), String::new()),
        };
        let query = pairs(&query);
        self.received.lock().expect("verrou").push(Received {
            method,
            target: target.clone(),
            path: path.clone(),
            query,
            headers,
            body,
        });
        let reply = self
            .replies
            .lock()
            .expect("verrou")
            .get_mut(&path)
            .and_then(VecDeque::pop_front)
            .unwrap_or_else(|| Reply::json(200, serde_json::json!({})));
        tokio::time::sleep(reply.delay).await;
        let mut out = format!(
            "HTTP/1.1 {} X\r\ncontent-length: {}\r\nconnection: close\r\n",
            reply.status,
            reply.body.len()
        );
        for (name, value) in &reply.headers {
            out.push_str(&format!("{name}: {value}\r\n"));
        }
        out.push_str("\r\n");
        out.push_str(&reply.body);
        let _ = stream.write_all(out.as_bytes()).await;
    }
}
