// SPDX-License-Identifier: AGPL-3.0-only

//! Textes chiffrés au repos : une clé neuve à chaque écriture, liée à l'organisation et à l'objet,
//! scellée par la clé « fichiers » de l'organisation.

use crate::{models::CalendarRecordId, CalendarError, MODULE_ID};
use lyxal_crypto::{
    CryptoError, SecretContext, StreamDecryptor, StreamEncryptor, StreamKey, STREAM_HEADER_BYTES,
    STREAM_SEGMENT_BYTES, STREAM_TAG_BYTES,
};
use lyxal_secrets::{FileKeys, SealedFileKey};
use surrealdb::types::RecordIdKey;

/// Chiffrement des textes.
#[derive(Clone)]
pub struct CalendarBodies {
    keys: FileKeys,
}

/// Texte chiffré et sa clé scellée.
pub(crate) struct SealedBody {
    pub(crate) content: Vec<u8>,
    pub(crate) sealed_key: String,
}

impl CalendarBodies {
    /// Sur les clés « fichiers » du coffre-fort.
    pub fn new(keys: &FileKeys) -> Self {
        Self {
            keys: keys.for_module(MODULE_ID),
        }
    }

    pub(crate) fn keys(&self) -> &FileKeys {
        &self.keys
    }

    pub(crate) fn context(
        tenant: &CalendarRecordId,
        object: &CalendarRecordId,
    ) -> Result<SecretContext, CalendarError> {
        // Ce crate tire les identifiants d'objets : des textes
        let RecordIdKey::String(record) = &object.key else {
            return Err(
                CryptoError::InvalidContextField(lyxal_crypto::ContextField::RecordId).into(),
            );
        };
        let tenant = FileKeys::context_tenant(Some(tenant))?;
        Ok(SecretContext::with_tenant(
            &tenant, MODULE_ID, "object", record, "content",
        )?)
    }

    pub(crate) async fn seal(
        &self,
        tenant: &CalendarRecordId,
        object: &CalendarRecordId,
        text: &[u8],
    ) -> Result<SealedBody, CalendarError> {
        let context = Self::context(tenant, object)?;
        let key = StreamKey::generate()?;
        let sealed = self.keys.seal(Some(tenant), &key, &context).await?;
        let (mut encryptor, header) = StreamEncryptor::new(&key, &context)?;
        let mut content = header.to_vec();
        encryptor.update(text, &mut content)?;
        encryptor.finish(&mut content)?;
        Ok(SealedBody {
            content,
            sealed_key: sealed.as_str().to_string(),
        })
    }

    pub(crate) async fn open(
        &self,
        tenant: &CalendarRecordId,
        object: &CalendarRecordId,
        content: &[u8],
        sealed_key: &str,
    ) -> Result<Vec<u8>, CalendarError> {
        let context = Self::context(tenant, object)?;
        let sealed = SealedFileKey::parse(sealed_key)?;
        let key = self.keys.open(Some(tenant), &sealed, &context).await?;
        let (header, rest) = content
            .split_at_checked(STREAM_HEADER_BYTES)
            .ok_or(CryptoError::InvalidStreamHeader)?;
        let total = content.len() as u64;
        let decryptor = StreamDecryptor::new(&key, &context, header, total)?;
        let mut text = Vec::with_capacity(rest.len());
        let segments = rest.chunks(STREAM_SEGMENT_BYTES + STREAM_TAG_BYTES);
        for (index, segment) in (0..).zip(segments) {
            text.extend_from_slice(decryptor.decrypt_segment(index, segment)?.expose_secret());
        }
        Ok(text)
    }
}
