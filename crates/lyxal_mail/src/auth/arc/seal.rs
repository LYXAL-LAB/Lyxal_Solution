// SPDX-License-Identifier: AGPL-3.0-only

//! Scellement ARC d'un message que nous transférons (RFC 8617 §5.1), écrit depuis la RFC.
//!
//! Appelé à la préparation d'un transfert d'alias ou d'une redirection Sieve, **après** les
//! signatures DKIM (§5.1 étape 1 : toute modification avant le scellement ; la signature du
//! message couvre nos `DKIM-Signature`). Nouvelle instance N+1 : `ARC-Authentication-Results`
//! (copie de notre `Authentication-Results` de réception), `ARC-Message-Signature` (comme notre
//! DKIM, `relaxed/relaxed`, sans `Authentication-Results` ni champ `ARC-*` dans `h=`),
//! `ARC-Seal` (`cv=none` pour la première instance, sinon le résultat `arc=` de notre
//! réception). Jamais au-delà de 50 instances ; une chaîne reçue close (`cv=fail`) n'est pas
//! prolongée ; une chaîne en échec est scellée `cv=fail`, le sceau ne couvrant que notre
//! instance (§5.1.2).

use super::{ArcFields, ArcResult, AAR, AMS, AS};
use crate::auth::dkim::tags::MAX_ARC_INSTANCE;
use crate::auth::headers::HeaderField;
use crate::auth::results::{read_authserv_id, read_results, FIELD_NAME};
use crate::dkim::{arc_signed_names, push_signature, signature_field, SigningIdentity};
use crate::error::{MailError, MailResult};
use lyxal_crypto::{DkimAlgorithm, DkimCanonicalization, DkimHeaderCanonicalizer};

/// Issue d'un scellement.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum SealOutcome {
    /// Champs à placer devant le message (`ARC-Seal`, `ARC-Message-Signature`,
    /// `ARC-Authentication-Results`, lignes CRLF) et valeur `cv=` posée.
    Sealed { headers: String, cv: ArcResult },
    /// Chaîne reçue à 50 instances : aucune instance de plus (§4.2.1).
    Limit,
    /// Dernier sceau reçu `cv=fail` : chaîne close, non prolongée (§5.1 étape 2).
    Closed,
}

/// Scelle le message dont les champs d'en-tête, tels qu'envoyés (nos `DKIM-Signature`
/// comprises), sont `fields` et dont l'empreinte du corps `relaxed` est `body_hash`, par
/// l'identité RSA `identity`, pour l'`authserv-id` de l'installation (`smtp.authserv_id`), à l'instant
/// `timestamp`.
pub(crate) fn seal(
    identity: &SigningIdentity,
    fields: &[HeaderField<'_>],
    body_hash: &[u8; 32],
    authserv_id: &str,
    timestamp: u64,
) -> MailResult<SealOutcome> {
    if identity.key.algorithm() != DkimAlgorithm::RsaSha256 {
        return Err(MailError::Unavailable(
            "scellement ARC : clé RSA exigée".into(),
        ));
    }
    let chain = ArcFields::collect(fields);
    if chain.highest >= MAX_ARC_INSTANCE {
        return Ok(SealOutcome::Limit);
    }
    if chain.last_cv().as_deref() == Some("fail") {
        return Ok(SealOutcome::Closed);
    }
    let instance = chain.highest + 1;
    // Notre résultat de réception : premier Authentication-Results à l'authserv-id de
    // l'installation (toute copie reçue à ce nom est retirée par la réception)
    let ours = fields.iter().find(|field| {
        field.is(FIELD_NAME)
            && read_authserv_id(field.value).is_some_and(|id| id.eq_ignore_ascii_case(authserv_id))
    });
    let received = ours
        .and_then(|field| read_results(field.value))
        .and_then(|(_, results)| results.into_iter().find(|entry| entry.method == "arc"))
        .map(|entry| entry.result);
    let cv = if instance == 1 {
        ArcResult::None
    } else if !chain.broken && received.as_deref() == Some("pass") {
        ArcResult::Pass
    } else {
        ArcResult::Fail
    };

    // ARC-Authentication-Results : copie de nos résultats
    let results_value = match ours {
        Some(field) => format!(
            " i={instance}; {}",
            String::from_utf8_lossy(field.value).trim_start()
        ),
        None => format!(" i={instance}; {authserv_id}; none"),
    };
    // ARC-Message-Signature
    let names = arc_signed_names(fields);
    let message = signature_field(
        AMS,
        &format!("i={instance}; "),
        identity,
        &names,
        fields,
        body_hash,
        timestamp,
    )?;
    let message_value = message
        .strip_prefix(AMS)
        .and_then(|rest| rest.strip_prefix(':'))
        .and_then(|rest| rest.strip_suffix("\r\n"))
        .ok_or_else(|| MailError::Unavailable("signature ARC mal formée".into()))?
        .to_string();
    // ARC-Seal : instances précédentes (sauf chaîne en échec), puis la nôtre, b= vide
    let mut seal_value = format!(
        " i={instance}; a=rsa-sha256; d={}; s={}; t={timestamp};\r\n\tcv={};\r\n\tb=",
        identity.domain,
        identity.selector,
        cv.as_str()
    );
    let mut canonicalizer = DkimHeaderCanonicalizer::new(DkimCanonicalization::Relaxed);
    if cv != ArcResult::Fail {
        for set in &chain.sets {
            let (Some(results), Some((_, signed)), Some(sealed)) =
                (set.results, set.message, set.seal)
            else {
                return Err(MailError::Unavailable("chaîne ARC incomplète".into()));
            };
            canonicalizer.push_header(results.name, results.value)?;
            canonicalizer.push_header(signed.name, signed.value)?;
            canonicalizer.push_header(sealed.name, sealed.value)?;
        }
    }
    canonicalizer.push_header(AAR.as_bytes(), results_value.as_bytes())?;
    canonicalizer.push_header(AMS.as_bytes(), message_value.as_bytes())?;
    let data = canonicalizer.finish(AS.as_bytes(), seal_value.as_bytes())?;
    push_signature(&mut seal_value, &identity.key.sign(&data)?);
    Ok(SealOutcome::Sealed {
        headers: format!("{AS}:{seal_value}\r\n{message}{AAR}:{results_value}\r\n"),
        cv,
    })
}
