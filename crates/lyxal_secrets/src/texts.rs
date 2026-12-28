//! Petits textes d'un module, chiffrés au repos et rangés en base (`SealedTexts`) : événements des
//! agendas, fiches des contacts.
//!
//! Une clé neuve à chaque écriture, liée à l'organisation et à la fiche, scellée par la clé
//! « fichiers » de l'organisation. Après une rotation, [`SealedTexts::reseal_retired`] rescelle les
//! textes par deux fonctions du module : `fn::<préfixe>_key_reseal_list({ tenant, key_id,
//! retired_at, after, limit })` → `{ items : { record, sealed_key }, waiting }`, et
//! `fn::<préfixe>_key_reseal({ record, expected, sealed_key })` → `{ resealed }`.

use lyxal_crypto::{
    ContextField, CryptoError, SecretContext, StreamDecryptor, StreamEncryptor, StreamKey,
    STREAM_HEADER_BYTES, STREAM_SEGMENT_BYTES, STREAM_TAG_BYTES,
};
use lyxal_runtime::worker::CancellationToken;
use lyxal_surreal::{ConflictReplay, Datetime, LyxalSurrealCall, RecordId, SurrealValue, ToSql};
use surrealdb::types::RecordIdKey;

use crate::error::SecretsResult;
use crate::files::{FileKeys, SealedFileKey};
use crate::models::RetiredKey;

const REPLAY: ConflictReplay = ConflictReplay::new(8);

/// Texte chiffré et l'enveloppe de sa clé, à ranger ensemble. `Debug` absent : enveloppe.
pub struct SealedText {
    /// Texte chiffré (flux v1).
    pub content: Vec<u8>,
    /// Enveloppe `enc:v2` de sa clé.
    pub sealed_key: String,
}

/// Bilan d'un rescellement.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ResealReport {
    /// Textes rescellés.
    pub resealed: u64,
    /// Clés « fichiers » retirées, libérées.
    pub released: u64,
    /// Clés ou textes en échec, repris au passage suivant.
    pub failed: u64,
}

/// Textes chiffrés d'un module.
#[derive(Clone)]
pub struct SealedTexts {
    keys: FileKeys,
    module: &'static str,
    resource: &'static str,
}

#[derive(Clone, SurrealValue)]
struct ListParams {
    tenant: String,
    key_id: String,
    retired_at: Datetime,
    after: Option<String>,
    limit: i64,
}

#[derive(Clone, SurrealValue)]
struct SealedRow {
    record: RecordId,
    sealed_key: String,
}

#[derive(Clone, SurrealValue)]
struct SealedRows {
    items: Vec<SealedRow>,
    waiting: bool,
}

#[derive(Clone, SurrealValue)]
struct ResealParams {
    record: String,
    expected: String,
    sealed_key: String,
}

#[derive(Clone, SurrealValue)]
struct Resealed {
    resealed: bool,
}

impl SealedTexts {
    /// Textes de `module`, déclaré par son seed (`fn::secrets_key_user_declare`). `resource` nomme
    /// leur sorte dans le contexte de scellement : il ne change plus une fois un texte rangé.
    pub fn new(keys: &FileKeys, module: &'static str, resource: &'static str) -> Self {
        Self {
            keys: keys.for_module(module),
            module,
            resource,
        }
    }

    /// Vrai si la clé maîtresse du coffre-fort est présente.
    pub fn is_available(&self) -> bool {
        self.keys.is_available()
    }

    fn context(&self, tenant: &RecordId, record: &RecordId) -> SecretsResult<SecretContext> {
        // Les modules tirent des identifiants texte
        let RecordIdKey::String(record) = &record.key else {
            return Err(CryptoError::InvalidContextField(ContextField::RecordId).into());
        };
        let tenant = FileKeys::context_tenant(Some(tenant))?;
        let context =
            SecretContext::with_tenant(&tenant, self.module, self.resource, record, "content")?;
        Ok(context)
    }

    /// Chiffre `text` pour la fiche `record` de l'organisation `tenant`, sous une clé neuve.
    pub async fn seal(
        &self,
        tenant: &RecordId,
        record: &RecordId,
        text: &[u8],
    ) -> SecretsResult<SealedText> {
        let context = self.context(tenant, record)?;
        let key = StreamKey::generate()?;
        let sealed = self.keys.seal(Some(tenant), &key, &context).await?;
        let (mut encryptor, header) = StreamEncryptor::new(&key, &context)?;
        let mut content = header.to_vec();
        encryptor.update(text, &mut content)?;
        encryptor.finish(&mut content)?;
        Ok(SealedText {
            content,
            sealed_key: sealed.as_str().to_string(),
        })
    }

    /// Texte en clair d'une fiche ; altéré ou recopié d'une autre : une erreur, jamais une partie.
    pub async fn open(
        &self,
        tenant: &RecordId,
        record: &RecordId,
        content: &[u8],
        sealed_key: &str,
    ) -> SecretsResult<Vec<u8>> {
        let context = self.context(tenant, record)?;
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

    /// Rescelle les textes des clés retirées, puis libère ces clés. `store` : session système ;
    /// `prefix` : préfixe des fonctions du module ; `batch` : lignes par appel (1 à 1 000).
    pub async fn reseal_retired<S: LyxalSurrealCall + Sync>(
        &self,
        store: &S,
        prefix: &str,
        batch: u32,
        cancellation: &CancellationToken,
    ) -> SecretsResult<ResealReport> {
        let mut report = ResealReport::default();
        let batch = batch.clamp(1, 1_000);
        // Une clé libérée quitte la liste, les autres sont passées
        let mut start = 0;
        while !cancellation.is_cancelled() {
            let retired = self.keys.retired(batch, start).await?;
            for key in &retired {
                let released = self.release(store, prefix, batch, key, cancellation, &mut report);
                match released.await {
                    Ok(true) => {
                        report.released += 1;
                        continue;
                    }
                    Ok(false) => {}
                    Err(error) => {
                        report.failed += 1;
                        tracing::warn!(module = self.module, key_id = %key.key_id, code = %error.code(), error = %error, "clé « fichiers » retirée non traitée");
                    }
                }
                start += 1;
            }
            if retired.len() < batch as usize {
                break;
            }
        }
        Ok(report)
    }

    /// Vrai une fois la clé libérée.
    async fn release<S: LyxalSurrealCall + Sync>(
        &self,
        store: &S,
        prefix: &str,
        batch: u32,
        key: &RetiredKey,
        cancellation: &CancellationToken,
        report: &mut ResealReport,
    ) -> SecretsResult<bool> {
        // Aucun texte n'est scellé par la clé de l'installation
        if let Some(tenant) = &key.tenant {
            let function = format!("{prefix}_key_reseal_list");
            let page = |after, limit| {
                let params = ListParams {
                    tenant: tenant.to_sql(),
                    key_id: key.key_id.clone(),
                    retired_at: key.retired_at,
                    after,
                    limit: i64::from(limit),
                };
                store.call_fn::<SealedRows, _>(&function, params)
            };
            let mut after = None;
            loop {
                let found = page(after, batch).await?;
                for row in &found.items {
                    if cancellation.is_cancelled() {
                        return Ok(false);
                    }
                    match self.reseal(store, prefix, tenant, row).await {
                        Ok(resealed) => report.resealed += u64::from(resealed),
                        Err(error) => {
                            report.failed += 1;
                            tracing::warn!(record = %row.record.to_sql(), code = %error.code(), error = %error, "texte non rescellé");
                        }
                    }
                }
                if found.items.len() < batch as usize {
                    break;
                }
                after = found.items.last().map(|last| last.record.to_sql());
            }
            let left = page(None, 1).await?;
            if left.waiting || !left.items.is_empty() {
                return Ok(false);
            }
        }
        self.keys.release(&key.key_id).await?;
        Ok(true)
    }

    async fn reseal<S: LyxalSurrealCall + Sync>(
        &self,
        store: &S,
        prefix: &str,
        tenant: &RecordId,
        row: &SealedRow,
    ) -> SecretsResult<bool> {
        let context = self.context(tenant, &row.record)?;
        let sealed = SealedFileKey::parse(&row.sealed_key)?;
        let resealed = self.keys.reseal(Some(tenant), &sealed, &context).await?;
        let Some(resealed) = resealed else {
            return Ok(false);
        };
        let params = ResealParams {
            record: row.record.to_sql(),
            expected: row.sealed_key.clone(),
            sealed_key: resealed.as_str().to_string(),
        };
        let function = format!("{prefix}_key_reseal");
        let done: Resealed = store.call_fn_replayed(REPLAY, &function, params).await?;
        Ok(done.resealed)
    }
}
