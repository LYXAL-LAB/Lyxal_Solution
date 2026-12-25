// SPDX-License-Identifier: AGPL-3.0-only

//! En-têtes de résultat de l'anti-spam (plan du lot 11, §4.11 ; décision J9) : tout `X-Spam-*`
//! reçu est retiré de la copie d'un compte (comme les `Authentication-Results` falsifiés), puis
//! `X-Spam-Status: Yes|No, score=<s>, required=<seuil>` et `X-Spam-Score: <s>` sont ajoutés
//! quand le message a un verdict. La liste des étiquettes n'est jamais écrite dans un message.

use bytes::Bytes;

use super::Judgement;

/// Fin du champ d'en-tête qui commence `content` (lignes de continuation comprises).
fn field_end(content: &[u8]) -> usize {
    let mut end = 0;
    while let Some(offset) = content[end..].iter().position(|byte| *byte == b'\n') {
        end += offset + 1;
        if !matches!(content.get(end), Some(b' ' | b'\t')) {
            return end;
        }
    }
    content.len()
}

fn named(field: &[u8], prefix: &[u8]) -> bool {
    field.len() >= prefix.len() && field[..prefix.len()].eq_ignore_ascii_case(prefix)
}

/// Copie de `stored` pour un compte : sans les `X-Spam-*` reçus, avec les nôtres après notre
/// `Return-Path` de tête s'il y a un verdict.
pub(crate) fn stamp(stored: &Bytes, judgement: Option<&Judgement>) -> Bytes {
    let mut out = Vec::with_capacity(stored.len() + 96);
    let ours = judgement.map(|judgement| {
        format!(
            "X-Spam-Status: {}, score={:.2}, required={:.2}\r\nX-Spam-Score: {:.2}\r\n",
            if judgement.junk() { "Yes" } else { "No" },
            judgement.score,
            judgement.required,
            judgement.score,
        )
    });
    let mut start = 0;
    let mut placed = ours.is_none();
    let mut removed = false;
    while start < stored.len() {
        if matches!(stored[start], b'\r' | b'\n') {
            break;
        }
        let end = start + field_end(&stored[start..]);
        let field = &stored[start..end];
        if !placed && !(start == 0 && named(field, b"return-path:")) {
            out.extend_from_slice(ours.as_deref().unwrap_or_default().as_bytes());
            placed = true;
        }
        if named(field, b"x-spam-") {
            removed = true;
        } else {
            out.extend_from_slice(field);
        }
        start = end;
    }
    if !placed {
        out.extend_from_slice(ours.as_deref().unwrap_or_default().as_bytes());
    }
    if ours.is_none() && !removed {
        return stored.clone();
    }
    out.extend_from_slice(&stored[start..]);
    Bytes::from(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use lyxal_mail_proto::spam::Verdict;

    fn judgement(verdict: Verdict, score: f32) -> Judgement {
        Judgement {
            verdict,
            score,
            percent: 50,
            required: 5.0,
            learn: false,
            holds: false,
            attachment: false,
        }
    }

    #[test]
    fn ours_follow_the_return_path_and_received_ones_are_removed() {
        let stored = Bytes::from_static(
            b"Return-Path: <a@b.test>\r\nReceived: by mx\r\nX-Spam-Status: No\r\nx-spam-flag: NO\r\n\tfolded\r\nSubject: s\r\n\r\nX-Spam-Status: corps\r\n",
        );
        let stamped = stamp(&stored, Some(&judgement(Verdict::Junk, 7.256)));
        assert_eq!(
            stamped,
            Bytes::from_static(
                b"Return-Path: <a@b.test>\r\nX-Spam-Status: Yes, score=7.26, required=5.00\r\nX-Spam-Score: 7.26\r\nReceived: by mx\r\nSubject: s\r\n\r\nX-Spam-Status: corps\r\n"
            )
        );
        let ham = stamp(
            &Bytes::from_static(b"Subject: s\r\n\r\nCorps\r\n"),
            Some(&judgement(Verdict::Ham, -0.5)),
        );
        assert!(ham.starts_with(b"X-Spam-Status: No, score=-0.50, required=5.00\r\nX-Spam-Score: -0.50\r\nSubject: s\r\n"));
    }

    #[test]
    fn without_a_verdict_received_ones_are_removed_and_nothing_is_added() {
        let stored = Bytes::from_static(
            b"Return-Path: <>\r\nX-Spam-Score: 0\r\nSubject: s\r\n\r\nCorps\r\n",
        );
        assert_eq!(
            stamp(&stored, None),
            Bytes::from_static(b"Return-Path: <>\r\nSubject: s\r\n\r\nCorps\r\n")
        );
        let plain = Bytes::from_static(b"Subject: s\r\n\r\nCorps\r\n");
        assert_eq!(stamp(&plain, None), plain);
        // Message sans corps ni ligne vide : en-têtes seuls
        let bare = Bytes::from_static(b"Return-Path: <>\r\n");
        assert_eq!(
            stamp(&bare, Some(&judgement(Verdict::Ham, 1.0))),
            Bytes::from_static(
                b"Return-Path: <>\r\nX-Spam-Status: No, score=1.00, required=5.00\r\nX-Spam-Score: 1.00\r\n"
            )
        );
    }
}
