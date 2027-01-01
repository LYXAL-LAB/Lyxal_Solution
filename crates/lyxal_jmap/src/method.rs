// SPDX-License-Identifier: AGPL-3.0-only

//! Arguments et réponses des méthodes standard (RFC 8620 §5) et de `Blob/copy` (§6.3).
//!
//! L'appelant lit d'abord `accountId` ([`account_id`]) et contrôle le compte, puis les arguments
//! standard, puis ceux propres à la méthode, et finit par [`Fields::arguments`], qui refuse tout
//! argument inconnu. `PushSubscription` n'a ni compte ni état.

use std::collections::{BTreeMap, HashSet};
use std::fmt;

use serde::{Serialize, Serializer};
use serde_json::{Map, Value};

use super::error::{MethodError, MethodErrorKind, SetError};
use super::fields::{Fields, FromJson};
use super::patch::PatchObject;
use super::request::CoreLimits;
use super::types::{Id, IdRef};

/// Propriétés demandées au plus par un `/get`.
pub const MAX_PROPERTIES: usize = 256;
/// Critères de tri au plus dans un `/query`.
pub const MAX_COMPARATORS: usize = 16;

/// Méthode du cœur.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CoreMethod {
    /// `Core/echo` : rend ses arguments.
    Echo,
    /// `Blob/copy`.
    BlobCopy,
    /// `PushSubscription/get`.
    PushSubscriptionGet,
    /// `PushSubscription/set`.
    PushSubscriptionSet,
}

impl CoreMethod {
    /// Méthode de ce nom.
    pub fn parse(name: &str) -> Option<Self> {
        Some(match name {
            "Core/echo" => Self::Echo,
            "Blob/copy" => Self::BlobCopy,
            "PushSubscription/get" => Self::PushSubscriptionGet,
            "PushSubscription/set" => Self::PushSubscriptionSet,
            _ => return None,
        })
    }
}

/// Lit `accountId`.
///
/// # Errors
///
/// `invalidArguments` s'il est absent ou mal formé.
pub fn account_id(fields: &mut Fields) -> Result<Id, MethodError> {
    fields
        .required("accountId")
        .ok_or_else(|| MethodError::invalid_arguments(["accountId"]))
}

/// Refuse un nombre d'objets au-delà de `max`.
fn bounded(count: usize, max: usize) -> Result<(), MethodError> {
    if count > max {
        return Err(MethodError::new(
            MethodErrorKind::RequestTooLarge,
            format!("At most {max} objects are allowed."),
        ));
    }
    Ok(())
}

/// Arguments de `/get` (§5.1).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GetArguments {
    /// Objets demandés, sans doublon ; `None` pour tous.
    pub ids: Option<Vec<Id>>,
    /// Propriétés demandées ; `None` pour toutes celles par défaut.
    pub properties: Option<Vec<String>>,
}

impl GetArguments {
    /// Lit les arguments.
    ///
    /// # Errors
    ///
    /// `requestTooLarge` au-delà de `maxObjectsInGet` ou de [`MAX_PROPERTIES`].
    pub fn read(fields: &mut Fields, limits: &CoreLimits) -> Result<Self, MethodError> {
        let ids = fields.nullable::<Vec<Id>>("ids").map(|mut ids| {
            let mut seen = HashSet::with_capacity(ids.len());
            ids.retain(|id| seen.insert(id.clone()));
            ids
        });
        let properties = fields.nullable::<Vec<String>>("properties");
        bounded(ids.as_ref().map_or(0, Vec::len), limits.max_objects_in_get)?;
        bounded(properties.as_ref().map_or(0, Vec::len), MAX_PROPERTIES)?;
        Ok(Self { ids, properties })
    }
}

/// Propriétés à rendre parmi `known` : toutes si aucune n'est demandée, `id` toujours.
///
/// # Errors
///
/// `invalidArguments` pour une propriété inconnue.
pub fn select_properties(
    requested: Option<&[String]>,
    known: &[&'static str],
) -> Result<Vec<&'static str>, MethodError> {
    let Some(requested) = requested else {
        return Ok(known.to_vec());
    };
    if requested
        .iter()
        .any(|property| !known.contains(&property.as_str()))
    {
        return Err(MethodError::invalid_arguments(["properties"]));
    }
    Ok(known
        .iter()
        .copied()
        .filter(|property| *property == "id" || requested.iter().any(|asked| asked == property))
        .collect())
}

/// Objet JSON réduit aux propriétés choisies.
///
/// # Errors
///
/// `serverFail` si l'objet ne s'écrit pas en objet JSON.
pub fn project(object: &impl Serialize, properties: &[&str]) -> Result<Value, MethodError> {
    match serde_json::to_value(object) {
        Ok(Value::Object(mut members)) => {
            members.retain(|name, _| properties.contains(&name.as_str()));
            Ok(Value::Object(members))
        }
        _ => Err(MethodErrorKind::ServerFail.into()),
    }
}

/// Réponse de `/get`.
#[derive(Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GetResponse {
    /// Compte ; absent pour `PushSubscription`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_id: Option<Id>,
    /// État du type dans ce compte ; absent pour `PushSubscription`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,
    /// Objets trouvés.
    pub list: Vec<Value>,
    /// Identifiants inconnus.
    pub not_found: Vec<Id>,
}

impl GetResponse {
    /// Réponse en JSON. Les objets y passent sans copie : leur place n'est comptée qu'une fois.
    ///
    /// # Errors
    ///
    /// `serverFail` si elle ne s'écrit pas en objet JSON.
    pub fn into_value(mut self) -> Result<Value, MethodError> {
        let list = std::mem::take(&mut self.list);
        filled(&self, [("list", Some(Value::Array(list)))])
    }
}

/// `response` en JSON, avec ces membres à la place des siens.
fn filled<const N: usize>(
    response: &impl Serialize,
    members: [(&str, Option<Value>); N],
) -> Result<Value, MethodError> {
    let Ok(Value::Object(mut object)) = serde_json::to_value(response) else {
        return Err(MethodErrorKind::ServerFail.into());
    };
    for (name, value) in members {
        object.extend(value.map(|value| (name.to_string(), value)));
    }
    Ok(Value::Object(object))
}

/// Objets par identifiant ; `None` s'il n'y en a pas.
fn by_id(objects: &mut BTreeMap<Id, Value>) -> Option<Value> {
    let objects = std::mem::take(objects).into_iter();
    let objects: Map<_, _> = objects.map(|(id, one)| (id.to_string(), one)).collect();
    (!objects.is_empty()).then_some(Value::Object(objects))
}

/// Arguments de `/changes` (§5.2).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChangesArguments {
    /// État connu du client.
    pub since_state: String,
    /// Nombre de changements au plus.
    pub max_changes: Option<u64>,
}

impl ChangesArguments {
    /// Lit les arguments.
    ///
    /// # Errors
    ///
    /// `invalidArguments` sans `sinceState`.
    pub fn read(fields: &mut Fields) -> Result<Self, MethodError> {
        let max_changes = positive(fields, "maxChanges");
        let since_state = fields
            .required("sinceState")
            .ok_or_else(|| MethodError::invalid_arguments(["sinceState"]))?;
        Ok(Self {
            since_state,
            max_changes,
        })
    }
}

/// Entier facultatif qui ne peut être nul.
fn positive(fields: &mut Fields, name: &str) -> Option<u64> {
    let value = fields.nullable::<u64>(name);
    if value == Some(0) {
        fields.reject(name);
    }
    value
}

/// Propriétés seules modifiées, dans les `/changes` de `Mailbox` et de `Quota`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UpdatedProperties {
    /// Ce type n'a pas cet argument : rien n'est écrit.
    NotApplicable,
    /// N'importe laquelle a pu changer : `null`.
    Any,
    /// Ces propriétés seulement.
    Only(&'static [&'static str]),
}

impl UpdatedProperties {
    fn is_not_applicable(&self) -> bool {
        matches!(self, Self::NotApplicable)
    }
}

impl Serialize for UpdatedProperties {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Only(names) => names.serialize(serializer),
            Self::NotApplicable | Self::Any => serializer.serialize_none(),
        }
    }
}

/// Réponse de `/changes`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ChangesResponse {
    /// Compte.
    pub account_id: Id,
    /// État demandé.
    pub old_state: String,
    /// État atteint par cette réponse.
    pub new_state: String,
    /// D'autres changements suivent.
    pub has_more_changes: bool,
    /// Objets créés.
    pub created: Vec<Id>,
    /// Objets modifiés.
    pub updated: Vec<Id>,
    /// Objets détruits.
    pub destroyed: Vec<Id>,
    /// Propriétés seules modifiées.
    #[serde(skip_serializing_if = "UpdatedProperties::is_not_applicable")]
    pub updated_properties: UpdatedProperties,
}

/// Arguments de `/set` (§5.3), hors ceux propres à un type.
#[derive(Debug)]
pub struct SetArguments {
    /// État exigé.
    pub if_in_state: Option<String>,
    /// Objets à créer, par identifiant de création.
    pub create: Vec<(Id, Fields)>,
    /// Objets à modifier, sans ceux que le même appel détruit.
    pub update: Vec<(IdRef, Result<PatchObject, SetError>)>,
    /// Objets à détruire, sans doublon.
    pub destroy: Vec<IdRef>,
    /// Modifications écartées parce que l'objet est détruit : à rendre en `willDestroy`.
    pub will_destroy: Vec<IdRef>,
}

impl SetArguments {
    /// Lit les arguments.
    ///
    /// # Errors
    ///
    /// * `requestTooLarge` au-delà de `maxObjectsInSet`, créations, modifications et destructions
    ///   réunies ;
    /// * `invalidArguments` pour un identifiant ou un objet mal formé.
    pub fn read(fields: &mut Fields, limits: &CoreLimits) -> Result<Self, MethodError> {
        let if_in_state = fields.nullable("ifInState");
        let create = fields.nullable::<Map<_, _>>("create").unwrap_or_default();
        let update = fields.nullable::<Map<_, _>>("update").unwrap_or_default();
        let mut destroy = fields.nullable::<Vec<IdRef>>("destroy").unwrap_or_default();
        bounded(
            create.len() + update.len() + destroy.len(),
            limits.max_objects_in_set,
        )?;
        let create = objects(create, Id::new, "create")?;
        let update: Vec<(_, Map<_, _>)> = objects(update, |id| IdRef::new(&id), "update")?;
        let mut destroyed = HashSet::with_capacity(destroy.len());
        destroy.retain(|id| destroyed.insert(id.clone()));
        let (doomed, update) = update
            .into_iter()
            .partition::<Vec<_>, _>(|(id, _)| destroyed.contains(id));
        Ok(Self {
            if_in_state,
            create,
            update: update
                .into_iter()
                .map(|(id, patch)| (id, PatchObject::parse(patch)))
                .collect(),
            destroy,
            will_destroy: doomed.into_iter().map(|(id, _)| id).collect(),
        })
    }
}

/// Membres d'un objet dont chaque nom est un identifiant et chaque valeur un objet.
fn objects<K, V: FromJson>(
    members: Map<String, Value>,
    key: impl Fn(String) -> Option<K>,
    argument: &str,
) -> Result<Vec<(K, V)>, MethodError> {
    members
        .into_iter()
        .map(|(id, value)| Some((key(id)?, V::from_json(value)?)))
        .collect::<Option<_>>()
        .ok_or_else(|| MethodError::invalid_arguments([argument]))
}

/// Écrit `null` à la place d'un ensemble vide.
fn null_if_empty<K: Serialize, V: Serialize, S: Serializer>(
    map: &BTreeMap<K, V>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    if map.is_empty() {
        return serializer.serialize_none();
    }
    map.serialize(serializer)
}

/// Écrit `null` à la place d'une liste vide.
fn null_if_no_id<S: Serializer>(ids: &[Id], serializer: S) -> Result<S::Ok, S::Error> {
    if ids.is_empty() {
        return serializer.serialize_none();
    }
    ids.serialize(serializer)
}

/// Réponse de `/set`.
#[derive(Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SetResponse {
    /// Compte ; absent pour `PushSubscription`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_id: Option<Id>,
    /// État avant l'appel : `Some(None)` (écrit `null`) s'il est inconnu ; absent pour
    /// `PushSubscription`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub old_state: Option<Option<String>>,
    /// État après l'appel ; absent pour `PushSubscription`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub new_state: Option<String>,
    /// Propriétés posées par le serveur, par identifiant de création.
    #[serde(serialize_with = "null_if_empty")]
    pub created: BTreeMap<Id, Value>,
    /// Objets modifiés : `null`, ou propriétés changées autrement que demandé.
    #[serde(serialize_with = "null_if_empty")]
    pub updated: BTreeMap<Id, Value>,
    /// Objets détruits.
    #[serde(serialize_with = "null_if_no_id")]
    pub destroyed: Vec<Id>,
    /// Créations refusées.
    #[serde(serialize_with = "null_if_empty")]
    pub not_created: BTreeMap<Id, SetError>,
    /// Modifications refusées, par identifiant tel que demandé.
    #[serde(serialize_with = "null_if_empty")]
    pub not_updated: BTreeMap<String, SetError>,
    /// Destructions refusées, par identifiant tel que demandé.
    #[serde(serialize_with = "null_if_empty")]
    pub not_destroyed: BTreeMap<String, SetError>,
}

impl SetResponse {
    /// Comme [`GetResponse::into_value`].
    ///
    /// # Errors
    ///
    /// `serverFail` si elle ne s'écrit pas en objet JSON.
    pub fn into_value(mut self) -> Result<Value, MethodError> {
        let (created, updated) = (by_id(&mut self.created), by_id(&mut self.updated));
        filled(&self, [("created", created), ("updated", updated)])
    }
}

/// Arguments de `/copy` (§5.4).
#[derive(Debug)]
pub struct CopyArguments {
    /// Compte d'origine, distinct du compte d'arrivée.
    pub from_account_id: Id,
    /// État exigé du compte d'origine.
    pub if_from_in_state: Option<String>,
    /// État exigé du compte d'arrivée.
    pub if_in_state: Option<String>,
    /// Copies à faire, par identifiant de création ; chaque objet porte l'`id` d'origine.
    pub create: Vec<(Id, Fields)>,
    /// Détruire les originaux copiés.
    pub on_success_destroy_original: bool,
    /// État exigé du compte d'origine pour cette destruction.
    pub destroy_from_if_in_state: Option<String>,
}

impl CopyArguments {
    /// Lit les arguments. `account_id` : compte d'arrivée.
    ///
    /// # Errors
    ///
    /// `invalidArguments` si les deux comptes sont le même, `requestTooLarge` au-delà de
    /// `maxObjectsInSet`.
    pub fn read(
        fields: &mut Fields,
        account_id: &Id,
        limits: &CoreLimits,
    ) -> Result<Self, MethodError> {
        let from_account_id = from_account(fields, account_id)?;
        let create: Map<_, _> = fields
            .required("create")
            .ok_or_else(|| MethodError::invalid_arguments(["create"]))?;
        bounded(create.len(), limits.max_objects_in_set)?;
        Ok(Self {
            from_account_id,
            if_from_in_state: fields.nullable("ifFromInState"),
            if_in_state: fields.nullable("ifInState"),
            create: objects(create, Id::new, "create")?,
            on_success_destroy_original: fields.value("onSuccessDestroyOriginal").unwrap_or(false),
            destroy_from_if_in_state: fields.nullable("destroyFromIfInState"),
        })
    }
}

fn from_account(fields: &mut Fields, account_id: &Id) -> Result<Id, MethodError> {
    fields
        .required("fromAccountId")
        .filter(|from| from != account_id)
        .ok_or_else(|| MethodError::invalid_arguments(["fromAccountId"]))
}

/// Réponse de `/copy`, et d'`Email/import` sans compte d'origine.
#[derive(Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CopyResponse {
    /// Compte d'origine ; absent d'un import.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from_account_id: Option<Id>,
    /// Compte d'arrivée.
    pub account_id: Id,
    /// État du compte d'arrivée avant l'appel.
    pub old_state: Option<String>,
    /// État du compte d'arrivée après l'appel.
    pub new_state: String,
    /// Propriétés posées par le serveur, par identifiant de création.
    #[serde(serialize_with = "null_if_empty")]
    pub created: BTreeMap<Id, Value>,
    /// Créations refusées.
    #[serde(serialize_with = "null_if_empty")]
    pub not_created: BTreeMap<Id, SetError>,
}

impl CopyResponse {
    /// Comme [`GetResponse::into_value`].
    ///
    /// # Errors
    ///
    /// `serverFail` si elle ne s'écrit pas en objet JSON.
    pub fn into_value(mut self) -> Result<Value, MethodError> {
        let created = by_id(&mut self.created);
        filled(&self, [("created", created)])
    }
}

/// Arguments de `Blob/copy` (§6.3).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BlobCopyArguments {
    /// Compte d'origine, distinct du compte d'arrivée.
    pub from_account_id: Id,
    /// Contenus à copier, sans doublon.
    pub blob_ids: Vec<Id>,
}

impl BlobCopyArguments {
    /// Lit les arguments. `account_id` : compte d'arrivée.
    ///
    /// # Errors
    ///
    /// `invalidArguments` si les deux comptes sont le même, `requestTooLarge` au-delà de
    /// `maxObjectsInSet`.
    pub fn read(
        fields: &mut Fields,
        account_id: &Id,
        limits: &CoreLimits,
    ) -> Result<Self, MethodError> {
        let from_account_id = from_account(fields, account_id)?;
        let mut blob_ids: Vec<Id> = fields
            .required("blobIds")
            .ok_or_else(|| MethodError::invalid_arguments(["blobIds"]))?;
        bounded(blob_ids.len(), limits.max_objects_in_set)?;
        let mut seen = HashSet::with_capacity(blob_ids.len());
        blob_ids.retain(|id| seen.insert(id.clone()));
        Ok(Self {
            from_account_id,
            blob_ids,
        })
    }
}

/// Réponse de `Blob/copy`.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BlobCopyResponse {
    /// Compte d'origine.
    pub from_account_id: Id,
    /// Compte d'arrivée.
    pub account_id: Id,
    /// Nouvel identifiant de chaque contenu copié.
    #[serde(serialize_with = "null_if_empty")]
    pub copied: BTreeMap<Id, Id>,
    /// Copies refusées.
    #[serde(serialize_with = "null_if_empty")]
    pub not_copied: BTreeMap<Id, SetError>,
}

/// Réponse HTTP d'un téléversement (§6.1).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UploadResponse {
    /// Compte.
    pub account_id: Id,
    /// Contenu téléversé.
    pub blob_id: Id,
    /// Type donné par le client.
    #[serde(rename = "type")]
    pub media_type: String,
    /// Taille, en octets.
    pub size: u64,
}

/// Critère de tri (`Comparator`, §5.5).
#[derive(Debug)]
pub struct Comparator {
    /// Propriété triée.
    pub property: String,
    /// Ordre croissant.
    pub is_ascending: bool,
    /// Ordre des textes demandé.
    pub collation: Option<String>,
    /// Membres propres au type (`keyword` d'`Email/query`).
    pub other: Fields,
}

impl FromJson for Comparator {
    fn from_json(value: Value) -> Option<Self> {
        let mut fields = Fields::from_json(value)?;
        let property = fields.required("property");
        let is_ascending = fields.value("isAscending").unwrap_or(true);
        let collation = fields.nullable("collation");
        let mut rest = fields.take_rest();
        // `jmapc` répète dans chaque critère les arguments de la requête, à leur valeur par défaut
        rest.retain(|name, value| match name.as_str() {
            "position" | "anchorOffset" => *value != 0,
            "calculateTotal" => *value != false,
            _ => true,
        });
        let other = Fields::new(rest);
        fields
            .object(property.map(|property| Self {
                property,
                is_ascending,
                collation,
                other,
            }))
            .ok()
    }
}

/// Critère de tri lu : clé propre au type, et sens.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sort<K> {
    /// Clé de tri.
    pub key: K,
    /// Ordre croissant.
    pub is_ascending: bool,
}

/// Ordre des textes servi (RFC 4790) : sans casse, en ASCII.
pub const COLLATION: &str = "i;ascii-casemap";

/// Traduit les critères de tri. `key` lit la propriété et ses membres propres.
///
/// # Errors
///
/// * `unsupportedSort` pour une propriété ou un ordre des textes non servi, ou plus de
///   [`MAX_COMPARATORS`] critères ;
/// * `invalidArguments` pour un membre inconnu.
pub fn read_sort<K>(
    comparators: Vec<Comparator>,
    key: impl Fn(&str, &mut Fields) -> Option<K>,
) -> Result<Vec<Sort<K>>, MethodError> {
    let unsupported = || MethodError::from(MethodErrorKind::UnsupportedSort);
    if comparators.len() > MAX_COMPARATORS {
        return Err(unsupported());
    }
    comparators
        .into_iter()
        .map(|mut comparator| {
            if comparator
                .collation
                .is_some_and(|collation| collation != COLLATION)
            {
                return Err(unsupported());
            }
            let key = key(&comparator.property, &mut comparator.other);
            if key.is_none() && !comparator.other.has_invalid() {
                return Err(unsupported());
            }
            let key = comparator
                .other
                .arguments(key)
                .map_err(|_| MethodError::invalid_arguments(["sort"]))?;
            Ok(Sort {
                key,
                is_ascending: comparator.is_ascending,
            })
        })
        .collect()
}

/// Arguments de `/query` (§5.5).
#[derive(Default)]
pub struct QueryArguments {
    /// Filtre, à lire par [`super::filter::Filter::parse`].
    pub filter: Option<Value>,
    /// Critères de tri, à lire par [`read_sort`].
    pub sort: Vec<Comparator>,
    /// Rang du premier résultat ; négatif, compté depuis la fin. Ignoré avec une ancre.
    pub position: i64,
    /// Objet dont le rang remplace `position`.
    pub anchor: Option<Id>,
    /// Décalage depuis l'ancre.
    pub anchor_offset: i64,
    /// Nombre de résultats au plus.
    pub limit: Option<u64>,
    /// Compter tous les résultats.
    pub calculate_total: bool,
}

impl fmt::Debug for QueryArguments {
    /// Le filtre porte le texte cherché : jamais écrit.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("QueryArguments")
            .field("position", &self.position)
            .field("limit", &self.limit)
            .finish_non_exhaustive()
    }
}

/// Page de résultats.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Page {
    /// Rang du premier résultat rendu.
    pub position: u64,
    /// Résultats.
    pub ids: Vec<Id>,
    /// Borne du serveur, si elle a remplacé celle du client.
    pub limit: Option<u64>,
}

impl QueryArguments {
    /// Lit les arguments.
    ///
    /// # Errors
    ///
    /// Aucune ici : les arguments faux sont notés dans `fields`, que l'appelant finit par
    /// [`Fields::arguments`].
    pub fn read(fields: &mut Fields) -> Self {
        Self {
            filter: fields.nullable("filter"),
            sort: fields.nullable("sort").unwrap_or_default(),
            position: fields.value("position").unwrap_or(0),
            anchor: fields.nullable("anchor"),
            anchor_offset: fields.value("anchorOffset").unwrap_or(0),
            limit: fields.nullable("limit"),
            calculate_total: fields.value("calculateTotal").unwrap_or(false),
        }
    }

    /// Rang du premier résultat à rendre parmi `total`. `anchor` : rang de l'ancre demandée.
    ///
    /// # Errors
    ///
    /// `anchorNotFound` si l'ancre demandée n'a pas de rang.
    pub fn start(&self, total: u64, anchor: Option<u64>) -> Result<u64, MethodError> {
        if self.anchor.is_some() {
            let anchor = anchor.ok_or(MethodErrorKind::AnchorNotFound)?;
            return Ok(anchor.saturating_add_signed(self.anchor_offset));
        }
        Ok(match u64::try_from(self.position) {
            Ok(position) => position,
            Err(_) => total.saturating_sub(self.position.unsigned_abs()),
        })
    }

    /// Page demandée dans la liste entière des résultats triés ; au plus `max` par page.
    ///
    /// # Errors
    ///
    /// `anchorNotFound` si l'ancre n'est pas parmi les résultats.
    pub fn page(&self, results: &[Id], max: u64) -> Result<Page, MethodError> {
        let anchor = self.anchor.as_ref().and_then(|anchor| {
            let index = results.iter().position(|id| id == anchor)?;
            u64::try_from(index).ok()
        });
        let position = self.start(results.len() as u64, anchor)?;
        let limit = self.limit.unwrap_or(max).min(max);
        let ids = results
            .iter()
            .skip(usize::try_from(position).unwrap_or(usize::MAX))
            .take(usize::try_from(limit).unwrap_or(usize::MAX))
            .cloned()
            .collect();
        Ok(Page {
            position,
            ids,
            limit: self.limit.is_none_or(|asked| asked > max).then_some(max),
        })
    }
}

/// Réponse de `/query`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct QueryResponse {
    /// Compte.
    pub account_id: Id,
    /// État des résultats de cette requête.
    pub query_state: String,
    /// `/queryChanges` sait répondre pour cette requête.
    pub can_calculate_changes: bool,
    /// Rang du premier résultat.
    pub position: u64,
    /// Résultats.
    pub ids: Vec<Id>,
    /// Nombre total, seulement s'il est demandé.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total: Option<u64>,
    /// Borne du serveur, si elle a remplacé celle du client.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u64>,
}

/// Arguments de `/queryChanges` (§5.6).
pub struct QueryChangesArguments {
    /// Filtre de la requête d'origine.
    pub filter: Option<Value>,
    /// Tri de la requête d'origine.
    pub sort: Vec<Comparator>,
    /// État connu du client.
    pub since_query_state: String,
    /// Nombre de changements au plus.
    pub max_changes: Option<u64>,
    /// Dernier résultat que le client garde.
    pub up_to_id: Option<Id>,
    /// Compter tous les résultats.
    pub calculate_total: bool,
}

impl fmt::Debug for QueryChangesArguments {
    /// Le filtre porte le texte cherché : jamais écrit.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("QueryChangesArguments")
            .field("since_query_state", &self.since_query_state)
            .field("max_changes", &self.max_changes)
            .finish_non_exhaustive()
    }
}

impl QueryChangesArguments {
    /// Lit les arguments.
    ///
    /// # Errors
    ///
    /// `invalidArguments` sans `sinceQueryState`.
    pub fn read(fields: &mut Fields) -> Result<Self, MethodError> {
        Ok(Self {
            filter: fields.nullable("filter"),
            sort: fields.nullable("sort").unwrap_or_default(),
            since_query_state: fields
                .required("sinceQueryState")
                .ok_or_else(|| MethodError::invalid_arguments(["sinceQueryState"]))?,
            max_changes: positive(fields, "maxChanges"),
            up_to_id: fields.nullable("upToId"),
            calculate_total: fields.value("calculateTotal").unwrap_or(false),
        })
    }
}

/// Résultat apparu, avec son rang.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct AddedItem {
    /// Objet.
    pub id: Id,
    /// Rang dans les nouveaux résultats.
    pub index: u64,
}

/// Réponse de `/queryChanges`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct QueryChangesResponse {
    /// Compte.
    pub account_id: Id,
    /// État demandé.
    pub old_query_state: String,
    /// État atteint.
    pub new_query_state: String,
    /// Nombre total, seulement s'il est demandé.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total: Option<u64>,
    /// Résultats partis, ou qui ont pu changer de rang.
    pub removed: Vec<Id>,
    /// Résultats apparus, par rang croissant.
    pub added: Vec<AddedItem>,
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use serde_json::json;

    fn fields(value: Value) -> Fields {
        Fields::from_json(value).unwrap()
    }

    fn id(text: &str) -> Id {
        Id::new(text).unwrap()
    }

    const LIMITS: CoreLimits = CoreLimits {
        max_size_upload: 1,
        max_concurrent_upload: 1,
        max_size_request: 1,
        max_concurrent_requests: 1,
        max_calls_in_request: 1,
        max_objects_in_get: 2,
        max_objects_in_set: 3,
    };

    #[test]
    fn lit_get() {
        let mut f = fields(json!({"accountId": "a", "ids": ["x", "y", "x"], "properties": null}));
        assert_eq!(account_id(&mut f).unwrap(), id("a"));
        let get = GetArguments::read(&mut f, &LIMITS).unwrap();
        assert_eq!(get.ids, Some(vec![id("x"), id("y")]));
        assert_eq!(get.properties, None);
        f.arguments(Some(())).unwrap();

        let too_many = GetArguments::read(&mut fields(json!({"ids": ["x", "y", "z"]})), &LIMITS);
        assert_eq!(too_many.unwrap_err().kind, MethodErrorKind::RequestTooLarge);
        assert!(account_id(&mut fields(json!({}))).is_err());
    }

    #[test]
    fn choisit_les_proprietes() {
        let known = ["id", "name", "role"];
        assert_eq!(select_properties(None, &known).unwrap(), known);
        let asked = ["role".to_owned(), "role".to_owned()];
        let chosen = select_properties(Some(&asked), &known).unwrap();
        assert_eq!(chosen, ["id", "role"]);
        assert_eq!(
            project(&json!({"id": "a", "name": "b", "role": null}), &chosen).unwrap(),
            json!({"id": "a", "role": null})
        );
        assert!(select_properties(Some(&["autre".to_owned()]), &known).is_err());
    }

    #[test]
    fn lit_set_et_ecarte_ce_qui_sera_detruit() {
        let set = SetArguments::read(
            &mut fields(json!({
                "create": {"k1": {"name": "a"}}, "update": {"x": {"name": "b"}}, "destroy": ["x"]
            })),
            &LIMITS,
        )
        .unwrap();
        assert_eq!(set.create.len(), 1);
        assert!(set.update.is_empty());
        assert_eq!(set.will_destroy, [IdRef::Id(id("x"))]);

        for bad in [
            json!({"create": {"é": {}}}),
            json!({"create": {"a": 1}}),
            json!({"update": {"a": []}}),
        ] {
            let error = SetArguments::read(&mut fields(bad), &LIMITS).unwrap_err();
            assert_eq!(error.kind, MethodErrorKind::InvalidArguments);
        }
        let error = SetArguments::read(
            &mut fields(json!({"destroy": ["a", "b"], "update": {"c": {}, "d": {}}})),
            &LIMITS,
        )
        .unwrap_err();
        assert_eq!(error.kind, MethodErrorKind::RequestTooLarge);
    }

    #[test]
    fn a_response_moves_its_objects_into_the_same_json() {
        let id = || Id::new("a").unwrap();
        let objects = || BTreeMap::from([(id(), json!({ "id": "a" }))]);
        let get = GetResponse {
            account_id: None,
            state: Some("1".to_string()),
            list: vec![json!({ "id": "a" })],
            not_found: vec![id()],
        };
        let same = serde_json::to_value(&get).unwrap();
        assert_eq!(get.into_value().unwrap(), same);
        for (created, updated) in [(objects(), objects()), (BTreeMap::new(), BTreeMap::new())] {
            let set = SetResponse {
                created: created.clone(),
                updated,
                ..SetResponse::default()
            };
            let same = serde_json::to_value(&set).unwrap();
            assert_eq!(set.into_value().unwrap(), same);
            let copy = CopyResponse {
                from_account_id: None,
                account_id: id(),
                old_state: None,
                new_state: "2".to_string(),
                created,
                not_created: BTreeMap::new(),
            };
            let same = serde_json::to_value(&copy).unwrap();
            assert_eq!(copy.into_value().unwrap(), same);
        }
    }

    #[test]
    fn ecrit_set_avec_des_nuls() {
        // RFC 8620 §5.7
        let response = SetResponse {
            account_id: Some(id("x")),
            old_state: Some(Some("10324".into())),
            new_state: Some("10329".into()),
            created: BTreeMap::from([(id("k15"), json!({"id": "a"}))]),
            updated: BTreeMap::from([(id("b"), Value::Null)]),
            ..SetResponse::default()
        };
        assert_eq!(
            serde_json::to_value(&response).unwrap(),
            json!({
                "accountId": "x", "oldState": "10324", "newState": "10329",
                "created": {"k15": {"id": "a"}}, "updated": {"b": null}, "destroyed": null,
                "notCreated": null, "notUpdated": null, "notDestroyed": null
            })
        );
        let unknown = SetResponse {
            old_state: Some(None),
            ..SetResponse::default()
        };
        let written = serde_json::to_value(&unknown).unwrap();
        assert_eq!(written.get("oldState"), Some(&Value::Null));
        assert_eq!(written.get("newState"), None);
    }

    #[test]
    fn ecrit_updated_properties_seulement_s_il_existe() {
        let mut response = ChangesResponse {
            account_id: id("a"),
            old_state: "1".into(),
            new_state: "2".into(),
            has_more_changes: false,
            created: vec![],
            updated: vec![],
            destroyed: vec![],
            updated_properties: UpdatedProperties::NotApplicable,
        };
        let written = |response: &ChangesResponse| serde_json::to_value(response).unwrap();
        assert_eq!(written(&response).get("updatedProperties"), None);
        response.updated_properties = UpdatedProperties::Any;
        assert_eq!(written(&response)["updatedProperties"], Value::Null);
        response.updated_properties = UpdatedProperties::Only(&["used"]);
        assert_eq!(written(&response)["updatedProperties"], json!(["used"]));
    }

    #[test]
    fn refuse_une_copie_dans_le_meme_compte() {
        let copy = |from: &str| {
            CopyArguments::read(
                &mut fields(json!({"fromAccountId": from, "create": {"k": {"id": "x"}}})),
                &id("a"),
                &LIMITS,
            )
        };
        assert!(copy("a").is_err());
        assert!(!copy("b").unwrap().on_success_destroy_original);
        let blobs = |from: &str| {
            BlobCopyArguments::read(
                &mut fields(json!({"fromAccountId": from, "blobIds": ["x", "x"]})),
                &id("a"),
                &LIMITS,
            )
        };
        assert!(blobs("a").is_err());
        assert_eq!(blobs("b").unwrap().blob_ids, [id("x")]);
    }

    #[test]
    fn calcule_la_page() {
        let results: Vec<Id> = ["a", "b", "c", "d", "e"].map(id).to_vec();
        let page = |arguments: Value| {
            let mut f = fields(arguments);
            let query = QueryArguments::read(&mut f);
            f.arguments(Some(())).unwrap();
            query
                .page(&results, 3)
                .map(|page| {
                    let ids: String = page.ids.iter().map(Id::as_str).collect();
                    (page.position, ids, page.limit)
                })
                .map_err(|error| error.kind)
        };
        assert_eq!(page(json!({})), Ok((0, "abc".into(), Some(3))));
        assert_eq!(page(json!({"limit": 2})), Ok((0, "ab".into(), None)));
        assert_eq!(page(json!({"limit": 0})), Ok((0, String::new(), None)));
        assert_eq!(page(json!({"limit": 9})), Ok((0, "abc".into(), Some(3))));
        assert_eq!(
            page(json!({"position": -2, "limit": 3})),
            Ok((3, "de".into(), None))
        );
        assert_eq!(
            page(json!({"position": -9, "limit": 1})),
            Ok((0, "a".into(), None))
        );
        assert_eq!(
            page(json!({"position": 9, "limit": 1})),
            Ok((9, String::new(), None))
        );
        assert_eq!(
            page(json!({"anchor": "d", "anchorOffset": -1, "limit": 2, "position": 99})),
            Ok((2, "cd".into(), None))
        );
        assert_eq!(
            page(json!({"anchor": "b", "anchorOffset": -5, "limit": 1})),
            Ok((0, "a".into(), None))
        );
        assert_eq!(
            page(json!({"anchor": "z"})),
            Err(MethodErrorKind::AnchorNotFound)
        );
    }

    #[test]
    fn refuse_une_limite_negative() {
        let mut f = fields(json!({"limit": -1}));
        QueryArguments::read(&mut f);
        assert!(f.arguments(Some(())).is_err());
        assert!(ChangesArguments::read(&mut fields(json!({}))).is_err());
        let mut f = fields(json!({"sinceState": "1", "maxChanges": 0}));
        ChangesArguments::read(&mut f).unwrap();
        assert!(f.arguments(Some(())).is_err());
    }

    #[test]
    fn lit_le_tri() {
        let sort = |value: Value| {
            let comparators = Vec::<Comparator>::from_json(value).unwrap();
            read_sort(comparators, |property, _| {
                (property == "name").then_some(())
            })
            .map_err(|error| error.kind)
        };
        let sorted = sort(json!([
            {"property": "name", "isAscending": false, "collation": "i;ascii-casemap"}
        ]))
        .unwrap();
        assert!(!sorted[0].is_ascending);
        assert_eq!(
            sort(json!([{"property": "autre"}])),
            Err(MethodErrorKind::UnsupportedSort)
        );
        assert_eq!(
            sort(json!([{"property": "name", "collation": "i;octet"}])),
            Err(MethodErrorKind::UnsupportedSort)
        );
        assert_eq!(
            sort(json!([{"property": "name", "keyword": "x"}])),
            Err(MethodErrorKind::InvalidArguments)
        );
        let strayed =
            json!({"property": "name", "position": 0, "anchorOffset": 0, "calculateTotal": false});
        assert!(sort(json!([strayed])).is_ok());
        assert_eq!(
            sort(json!([{"property": "name", "position": 5}])),
            Err(MethodErrorKind::InvalidArguments)
        );
        assert_eq!(
            sort(Value::Array(vec![json!({"property": "name"}); 17])),
            Err(MethodErrorKind::UnsupportedSort)
        );
        assert!(Comparator::from_json(json!({"isAscending": true})).is_none());
    }
}
