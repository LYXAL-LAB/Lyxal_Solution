// SPDX-License-Identifier: AGPL-3.0-only

//! Requête et réponse (RFC 8620 §3.2 à §3.4), bornes annoncées par la session (§2) et
//! identifiants de création (§5.3).

use std::collections::HashMap;
use std::fmt;

use serde::ser::{SerializeMap, SerializeTuple};
use serde::{Serialize, Serializer};
use serde_json::{Map, Value};

use super::error::{MethodError, RequestError};
use super::fields::FromJson;
use super::json::{parse_json, JsonError, JsonLimits};
use super::types::{Id, IdRef};

/// Bornes du cœur, annoncées dans `urn:ietf:params:jmap:core` sous les mêmes noms.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CoreLimits {
    /// Taille d'un téléversement, en octets.
    pub max_size_upload: u64,
    /// Téléversements simultanés par compte.
    pub max_concurrent_upload: u64,
    /// Taille du corps d'une requête, en octets.
    pub max_size_request: usize,
    /// Requêtes simultanées par compte.
    pub max_concurrent_requests: u64,
    /// Appels par requête.
    pub max_calls_in_request: usize,
    /// Objets demandés par un `/get`.
    pub max_objects_in_get: usize,
    /// Objets créés, modifiés et détruits par un `/set`.
    pub max_objects_in_set: usize,
}

impl Default for CoreLimits {
    /// Valeurs du plan du lot 12 (§7.4).
    fn default() -> Self {
        Self {
            max_size_upload: 50_000_000,
            max_concurrent_upload: 4,
            max_size_request: 10_000_000,
            max_concurrent_requests: 4,
            max_calls_in_request: 16,
            max_objects_in_get: 500,
            max_objects_in_set: 500,
        }
    }
}

impl CoreLimits {
    /// Lit le corps d'une requête, ou d'une trame WebSocket, sous ces bornes.
    pub(super) fn parse_body(&self, body: &[u8]) -> Result<Value, RequestError> {
        let limits = JsonLimits {
            max_bytes: self.max_size_request,
            ..JsonLimits::default()
        };
        parse_json(body, &limits).map_err(|error| match error {
            JsonError::Syntax | JsonError::DuplicateMember => RequestError::NotJson,
            JsonError::TooLarge => RequestError::Limit("maxSizeRequest"),
            JsonError::TooDeep => RequestError::Limit("maxDepthOfJSON"),
            JsonError::TooManyValues => RequestError::Limit("maxValuesInJSON"),
        })
    }
}

/// Appel d'une méthode, ou sa réponse : `[nom, arguments, identifiant d'appel]`.
#[derive(Clone, PartialEq)]
pub struct Invocation {
    /// Nom de la méthode, ou `error`.
    pub name: String,
    /// Arguments.
    pub arguments: Map<String, Value>,
    /// Identifiant donné par le client, repris dans la réponse.
    pub call_id: String,
}

impl Invocation {
    /// Réponse d'erreur à l'appel `call_id`.
    pub fn error(error: MethodError, call_id: impl Into<String>) -> Self {
        Self {
            name: "error".into(),
            arguments: error.into(),
            call_id: call_id.into(),
        }
    }

    /// Réponse à l'appel `call_id`. `arguments` doit s'écrire en objet JSON : c'est le cas de
    /// toutes les réponses de [`super::method`].
    ///
    /// # Errors
    ///
    /// `serverFail` si la réponse ne s'écrit pas en objet.
    pub fn response(
        name: impl Into<String>,
        arguments: &impl Serialize,
        call_id: impl Into<String>,
    ) -> Result<Self, MethodError> {
        match serde_json::to_value(arguments) {
            Ok(Value::Object(arguments)) => Ok(Self {
                name: name.into(),
                arguments,
                call_id: call_id.into(),
            }),
            _ => Err(super::error::MethodErrorKind::ServerFail.into()),
        }
    }

    fn from_value(value: Value) -> Option<Self> {
        let Value::Array(parts) = value else {
            return None;
        };
        let [name, arguments, call_id] = <[Value; 3]>::try_from(parts).ok()?;
        Some(Self {
            name: String::from_json(name)?,
            arguments: Map::from_json(arguments)?,
            call_id: String::from_json(call_id)?,
        })
    }
}

impl fmt::Debug for Invocation {
    /// Les arguments portent du courrier : jamais écrits.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Invocation")
            .field("name", &self.name)
            .field("arguments", &self.arguments.len())
            .finish_non_exhaustive()
    }
}

impl Serialize for Invocation {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut tuple = serializer.serialize_tuple(3)?;
        tuple.serialize_element(&self.name)?;
        tuple.serialize_element(&self.arguments)?;
        tuple.serialize_element(&self.call_id)?;
        tuple.end()
    }
}

/// Identifiants de création de la requête : un seul espace pour tous les types, la création la
/// plus récente l'emporte (RFC 8620 §5.3).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CreatedIds {
    ids: HashMap<Id, Id>,
}

impl CreatedIds {
    /// Note l'objet produit par une création.
    pub fn insert(&mut self, creation: Id, id: Id) {
        self.ids.insert(creation, id);
    }

    /// Objet visé ; `None` si l'identifiant de création est inconnu.
    pub fn resolve(&self, reference: &IdRef) -> Option<Id> {
        match reference {
            IdRef::Id(id) => Some(id.clone()),
            IdRef::Created(creation) => self.ids.get(creation).cloned(),
        }
    }
}

impl FromJson for CreatedIds {
    fn from_json(value: Value) -> Option<Self> {
        let ids = Map::from_json(value)?
            .into_iter()
            .map(|(creation, id)| Some((Id::new(creation)?, Id::from_json(id)?)))
            .collect::<Option<_>>()?;
        Some(Self { ids })
    }
}

impl Serialize for CreatedIds {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_map(&self.ids)
    }
}

/// Requête (`Request`).
#[derive(Clone, Debug, PartialEq)]
pub struct Request {
    /// Capacités demandées, toutes servies.
    pub using: Vec<String>,
    /// Appels, à exécuter dans l'ordre.
    pub method_calls: Vec<Invocation>,
    /// Identifiants de création d'une requête précédente. Présents, ils sont rendus complétés
    /// dans la réponse.
    pub created_ids: Option<CreatedIds>,
}

impl Request {
    /// Lit le corps d'une requête. `capabilities` : capacités servies.
    ///
    /// # Errors
    ///
    /// [`RequestError`] pour une borne franchie, un corps illisible ou une capacité inconnue.
    pub fn parse(
        body: &[u8],
        limits: &CoreLimits,
        capabilities: &[&str],
    ) -> Result<Self, RequestError> {
        let value = limits.parse_body(body)?;
        let members = Map::from_json(value).ok_or(RequestError::NotRequest)?;
        Self::from_members(members, limits, capabilities)
    }

    /// Requête d'un objet JSON déjà lu. Un membre inconnu est ignoré (RFC 8620 §3.3).
    pub(super) fn from_members(
        mut members: Map<String, Value>,
        limits: &CoreLimits,
        capabilities: &[&str],
    ) -> Result<Self, RequestError> {
        let using = members
            .remove("using")
            .and_then(Vec::<String>::from_json)
            .ok_or(RequestError::NotRequest)?;
        let calls = match members.remove("methodCalls") {
            Some(Value::Array(calls)) => calls,
            _ => return Err(RequestError::NotRequest),
        };
        let created_ids = members
            .remove("createdIds")
            .map(|ids| CreatedIds::from_json(ids).ok_or(RequestError::NotRequest))
            .transpose()?;
        if calls.len() > limits.max_calls_in_request {
            return Err(RequestError::Limit("maxCallsInRequest"));
        }
        let method_calls = calls
            .into_iter()
            .map(Invocation::from_value)
            .collect::<Option<_>>()
            .ok_or(RequestError::NotRequest)?;
        if !using
            .iter()
            .all(|asked| capabilities.contains(&asked.as_str()))
        {
            return Err(RequestError::UnknownCapability);
        }
        Ok(Self {
            using,
            method_calls,
            created_ids,
        })
    }
}

/// Réponse (`Response`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Response {
    /// Réponses dans l'ordre des appels ; un appel peut en donner plusieurs.
    pub method_responses: Vec<Invocation>,
    /// Identifiants de création, seulement si la requête en donnait.
    pub created_ids: Option<CreatedIds>,
    /// État de l'objet session.
    pub session_state: String,
}

impl Response {
    pub(super) fn write_members<M: SerializeMap>(&self, map: &mut M) -> Result<(), M::Error> {
        map.serialize_entry("methodResponses", &self.method_responses)?;
        if let Some(created_ids) = &self.created_ids {
            map.serialize_entry("createdIds", created_ids)?;
        }
        map.serialize_entry("sessionState", &self.session_state)
    }
}

impl Serialize for Response {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut map = serializer.serialize_map(None)?;
        self.write_members(&mut map)?;
        map.end()
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use serde_json::json;

    const CAPABILITIES: [&str; 2] = ["urn:ietf:params:jmap:core", "urn:ietf:params:jmap:mail"];

    fn parse(body: &Value) -> Result<Request, RequestError> {
        Request::parse(
            body.to_string().as_bytes(),
            &CoreLimits::default(),
            &CAPABILITIES,
        )
    }

    #[test]
    fn lit_la_requete_de_la_rfc_et_ecrit_sa_reponse() {
        // RFC 8620 §3.3.1
        let request = parse(&json!({
            "using": ["urn:ietf:params:jmap:core", "urn:ietf:params:jmap:mail"],
            "methodCalls": [
                ["method1", {"arg1": "arg1data", "arg2": "arg2data"}, "c1"],
                ["method2", {"arg1": "arg1data"}, "c2"],
                ["method3", {}, "c3"]
            ]
        }))
        .unwrap();
        assert_eq!(request.method_calls.len(), 3);
        assert_eq!(request.method_calls[1].name, "method2");
        assert_eq!(request.method_calls[1].call_id, "c2");
        assert_eq!(request.created_ids, None);

        // RFC 8620 §3.4.1
        let answer = |name: &str, arguments: Value, call_id: &str| {
            Invocation::response(name, &arguments, call_id).unwrap()
        };
        let response = Response {
            method_responses: vec![
                answer("method1", json!({"arg1": 3, "arg2": "foo"}), "c1"),
                answer("method2", json!({"isBlah": true}), "c2"),
                answer(
                    "anotherResponseFromMethod2",
                    json!({"data": 10, "yetmoredata": "Hello"}),
                    "c2",
                ),
                Invocation::error(
                    super::super::error::MethodErrorKind::UnknownMethod.into(),
                    "c3",
                ),
            ],
            created_ids: None,
            session_state: "75128aab4b1b".into(),
        };
        assert_eq!(
            serde_json::to_value(&response).unwrap(),
            json!({
                "methodResponses": [
                    ["method1", {"arg1": 3, "arg2": "foo"}, "c1"],
                    ["method2", {"isBlah": true}, "c2"],
                    ["anotherResponseFromMethod2", {"data": 10, "yetmoredata": "Hello"}, "c2"],
                    ["error", {"type": "unknownMethod"}, "c3"]
                ],
                "sessionState": "75128aab4b1b"
            })
        );
    }

    #[test]
    fn refuse_avec_l_erreur_de_la_rfc() {
        let limits = CoreLimits {
            max_size_request: 100,
            ..CoreLimits::default()
        };
        let raw = |body: &[u8]| Request::parse(body, &limits, &CAPABILITIES).unwrap_err();
        assert_eq!(raw(b"The quick brown fox"), RequestError::NotJson);
        assert_eq!(raw(&[b' '; 101]), RequestError::Limit("maxSizeRequest"));
        assert_eq!(
            raw("[".repeat(90).as_bytes()),
            RequestError::Limit("maxDepthOfJSON")
        );

        for bad in [
            json!([]),
            json!({"using": []}),
            json!({"methodCalls": []}),
            json!({"using": [1], "methodCalls": []}),
            json!({"using": [], "methodCalls": [["a", {}]]}),
            json!({"using": [], "methodCalls": [["a", [], "c"]]}),
            json!({"using": [], "methodCalls": [["a", {}, "c", 1]]}),
            json!({"using": [], "methodCalls": [], "createdIds": {"a": 1}}),
        ] {
            assert_eq!(parse(&bad), Err(RequestError::NotRequest), "{bad}");
        }
        assert_eq!(
            parse(&json!({"using": ["https://example.com/apis/foobar"], "methodCalls": []})),
            Err(RequestError::UnknownCapability)
        );
        let calls = vec![json!(["a", {}, "c"]); 17];
        assert_eq!(
            parse(&json!({"using": [], "methodCalls": calls})),
            Err(RequestError::Limit("maxCallsInRequest"))
        );
    }

    #[test]
    fn garde_la_derniere_creation_et_ignore_l_inconnu() {
        let request = parse(&json!({
            "using": [], "methodCalls": [], "createdIds": {"k1": "old"}, "autre": 1
        }))
        .unwrap();
        let mut created = request.created_ids.unwrap();
        let id = |text: &str| Id::new(text).unwrap();
        assert_eq!(
            created.resolve(&IdRef::new("#k1").unwrap()),
            Some(id("old"))
        );
        created.insert(id("k1"), id("new"));
        assert_eq!(
            created.resolve(&IdRef::new("#k1").unwrap()),
            Some(id("new"))
        );
        assert_eq!(created.resolve(&IdRef::new("x").unwrap()), Some(id("x")));
        assert_eq!(created.resolve(&IdRef::new("#k2").unwrap()), None);
        assert_eq!(
            serde_json::to_value(&created).unwrap(),
            json!({"k1": "new"})
        );
    }

    #[test]
    fn ne_trace_pas_les_arguments() {
        let request = parse(&json!({
            "using": [], "methodCalls": [["a", {"subject": "confidentiel"}, "c"]]
        }))
        .unwrap();
        assert!(!format!("{request:?}").contains("confidentiel"));
    }
}
