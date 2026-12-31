// SPDX-License-Identifier: AGPL-3.0-only

//! Messages du sous-protocole WebSocket `jmap` (RFC 8887 §4.3). Le transport (poignée de main,
//! fragments, clôtures) appartient à l'hôte ; une notification est un
//! [`super::push::StateChange`] avec son `pushState`.

use serde::ser::SerializeMap;
use serde::{Serialize, Serializer};
use serde_json::{Map, Value};

use super::error::RequestError;
use super::fields::{Fields, FromJson};
use super::push::PushTypes;
use super::request::{CoreLimits, Request, Response};

/// Nom du sous-protocole.
pub const SUBPROTOCOL: &str = "jmap";
/// Taille d'un identifiant de requête, en octets. Il revient dans toute réponse, refus compris : sans
/// borne, un refus pèserait autant que la requête.
pub const MAX_REQUEST_ID: usize = 256;
/// Longueur d'un `pushState` rendu par un client au plus : le serveur n'en écrit pas de plus longs.
pub const MAX_PUSH_STATE: usize = 256;

/// Message d'un client.
#[derive(Clone, Debug, PartialEq)]
pub enum ClientMessage {
    /// Requête, et l'identifiant à reprendre dans sa réponse.
    Request {
        /// Identifiant donné par le client.
        id: Option<String>,
        /// Requête.
        request: Request,
    },
    /// Active les notifications.
    PushEnable {
        /// Types voulus.
        types: PushTypes,
        /// Dernier `pushState` reçu.
        push_state: Option<String>,
    },
    /// Désactive les notifications.
    PushDisable,
}

/// Refus d'un message (`RequestError`), avec l'identifiant de la requête s'il a pu être lu.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MessageError {
    /// Identifiant donné par le client.
    pub request_id: Option<String>,
    /// Refus.
    pub error: Refusal,
}

/// Raison d'un refus.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// Requête que la norme refuse.
    Request(RequestError),
    /// Le serveur n'a pas pu répondre : le statut qu'aurait eu la réponse HTTP.
    Status(u16),
}

impl From<RequestError> for Refusal {
    fn from(error: RequestError) -> Self {
        Self::Request(error)
    }
}

impl Serialize for Refusal {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Request(error) => error.serialize(serializer),
            Self::Status(status) => {
                let mut map = serializer.serialize_map(Some(2))?;
                map.serialize_entry("type", "about:blank")?;
                map.serialize_entry("status", status)?;
                map.end()
            }
        }
    }
}

impl ClientMessage {
    /// Lit un message entier. `capabilities` : capacités servies.
    ///
    /// # Errors
    ///
    /// [`MessageError`], à écrire en réponse.
    pub fn parse(
        text: &[u8],
        limits: &CoreLimits,
        capabilities: &[&str],
    ) -> Result<Self, MessageError> {
        let refused = |error: RequestError| MessageError {
            request_id: None,
            error: error.into(),
        };
        let value = limits.parse_body(text).map_err(refused)?;
        let mut members = Map::from_json(value).ok_or_else(|| refused(RequestError::NotRequest))?;
        let kind = members.remove("@type");
        match kind.as_ref().and_then(Value::as_str) {
            Some("Request") => {
                let id = Fields::new(std::mem::take(&mut members));
                let (id, members) = take_id(id).map_err(refused)?;
                match Request::from_members(members, limits, capabilities) {
                    Ok(request) => Ok(Self::Request { id, request }),
                    Err(error) => Err(MessageError {
                        request_id: id,
                        error: error.into(),
                    }),
                }
            }
            Some("WebSocketPushEnable") => {
                let mut fields = Fields::new(members);
                let types = PushTypes::from_names(fields.nullable("dataTypes"));
                // Trop long pour venir de ce serveur : illisible, donc tout est annoncé
                let push_state: Option<String> = fields.nullable("pushState");
                let push_state = push_state.map(|state| match state.len() {
                    0..=MAX_PUSH_STATE => state,
                    _ => String::new(),
                });
                // Un membre inconnu est ignoré, comme dans une requête
                fields.take_rest();
                fields
                    .object(types.map(|types| Self::PushEnable { types, push_state }))
                    .map_err(|_| refused(RequestError::NotRequest))
            }
            Some("WebSocketPushDisable") => Ok(Self::PushDisable),
            _ => Err(refused(RequestError::NotRequest)),
        }
    }
}

type Members = Map<String, Value>;

fn take_id(mut fields: Fields) -> Result<(Option<String>, Members), RequestError> {
    let id: Option<String> = fields.nullable("id");
    if id.as_ref().is_some_and(|id| id.len() > MAX_REQUEST_ID) {
        return Err(RequestError::NotRequest);
    }
    let members = fields.take_rest();
    fields
        .object(Some((id, members)))
        .map_err(|_| RequestError::NotRequest)
}

/// Réponse à une requête reçue par WebSocket.
#[derive(Clone, Copy, Debug)]
pub struct ResponseMessage<'a> {
    /// Identifiant de la requête, s'il était donné.
    pub request_id: Option<&'a str>,
    /// Réponse.
    pub response: &'a Response,
}

impl Serialize for ResponseMessage<'_> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("@type", "Response")?;
        if let Some(request_id) = self.request_id {
            map.serialize_entry("requestId", request_id)?;
        }
        self.response.write_members(&mut map)?;
        map.end()
    }
}

impl Serialize for MessageError {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        #[derive(Serialize)]
        struct Message<'a> {
            #[serde(rename = "@type")]
            kind: &'static str,
            #[serde(rename = "requestId")]
            request_id: Option<&'a str>,
            #[serde(flatten)]
            error: Refusal,
        }
        Message {
            kind: "RequestError",
            request_id: self.request_id.as_deref(),
            error: self.error,
        }
        .serialize(serializer)
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::super::request::Invocation;
    use super::*;
    use serde_json::json;

    fn parse(message: &Value) -> Result<ClientMessage, MessageError> {
        parse_text(message.to_string().as_bytes())
    }

    fn parse_text(text: &[u8]) -> Result<ClientMessage, MessageError> {
        ClientMessage::parse(text, &CoreLimits::default(), &["urn:ietf:params:jmap:core"])
    }

    #[test]
    fn rejoue_la_conversation_de_la_rfc() {
        // RFC 8887 §4.4
        let enable = parse(&json!({
            "@type": "WebSocketPushEnable", "dataTypes": ["Mailbox", "Email"], "pushState": "aaa"
        }))
        .unwrap();
        let ClientMessage::PushEnable { types, push_state } = enable else {
            unreachable!()
        };
        assert!(types.contains("Email") && !types.contains("Thread"));
        assert_eq!(push_state.as_deref(), Some("aaa"));

        let message = parse(&json!({
            "@type": "Request",
            "id": "R1",
            "using": ["urn:ietf:params:jmap:core"],
            "methodCalls": [["Core/echo", {"hello": true, "high": 5}, "b3ff"]]
        }))
        .unwrap();
        let ClientMessage::Request { id, request } = message else {
            unreachable!()
        };
        let response = Response {
            method_responses: request.method_calls,
            created_ids: None,
            session_state: "s".into(),
        };
        assert_eq!(
            serde_json::to_value(ResponseMessage {
                request_id: id.as_deref(),
                response: &response
            })
            .unwrap(),
            json!({
                "@type": "Response",
                "requestId": "R1",
                "methodResponses": [["Core/echo", {"hello": true, "high": 5}, "b3ff"]],
                "sessionState": "s"
            })
        );

        let error = parse_text(b"The quick brown fox jumps over the lazy dog.").unwrap_err();
        assert_eq!(
            serde_json::to_value(&error).unwrap(),
            json!({
                "@type": "RequestError",
                "requestId": null,
                "type": "urn:ietf:params:jmap:error:notJSON",
                "status": 400,
                "detail": "The request did not parse as I-JSON."
            })
        );
        assert_eq!(
            parse(&json!({"@type": "WebSocketPushDisable"})),
            Ok(ClientMessage::PushDisable)
        );
    }

    #[test]
    fn relie_le_refus_a_la_requete() {
        let error = parse(&json!({
            "@type": "Request", "id": "R2", "using": ["urn:autre"], "methodCalls": []
        }))
        .unwrap_err();
        assert_eq!(error.request_id.as_deref(), Some("R2"));
        assert_eq!(error.error, RequestError::UnknownCapability.into());
        let failed = MessageError {
            request_id: Some("R3".into()),
            error: Refusal::Status(503),
        };
        assert_eq!(
            serde_json::to_value(failed).unwrap(),
            json!({
                "@type": "RequestError", "requestId": "R3", "type": "about:blank", "status": 503
            })
        );
        for bad in [
            json!([]),
            json!({"using": [], "methodCalls": []}),
            json!({"@type": "Response"}),
            json!({"@type": "Request", "id": 1, "using": [], "methodCalls": []}),
            json!({"@type": "WebSocketPushEnable", "dataTypes": "Email"}),
        ] {
            assert_eq!(
                parse(&bad).unwrap_err().error,
                RequestError::NotRequest.into(),
                "{bad}"
            );
        }
    }

    #[test]
    fn ne_repete_pas_un_identifiant_trop_long() {
        // La requête serait refusée de toute façon : l'identifiant ne doit pas revenir
        let ask = |length: usize| {
            let id = "i".repeat(length);
            parse(
                &json!({ "@type": "Request", "id": id, "using": ["urn:autre"], "methodCalls": [] }),
            )
            .unwrap_err()
        };
        let kept = ask(MAX_REQUEST_ID);
        assert_eq!(kept.request_id.map(|id| id.len()), Some(MAX_REQUEST_ID));
        assert_eq!(kept.error, RequestError::UnknownCapability.into());
        let long = ask(MAX_REQUEST_ID + 1);
        assert_eq!(long.request_id, None);
        assert_eq!(long.error, RequestError::NotRequest.into());
    }

    #[test]
    fn ne_garde_ni_type_ni_etat_trop_long() {
        let ask = |name: usize, state: usize| {
            parse(&json!({
                "@type": "WebSocketPushEnable",
                "dataTypes": ["T".repeat(name)],
                "pushState": "1".repeat(state)
            }))
        };
        let kept = |answer| match answer {
            Ok(ClientMessage::PushEnable { push_state, .. }) => push_state.map(|state| state.len()),
            _ => None,
        };
        assert_eq!(kept(ask(64, MAX_PUSH_STATE)), Some(MAX_PUSH_STATE));
        assert_eq!(kept(ask(64, MAX_PUSH_STATE + 1)), Some(0));
        let long = ask(65, 1).unwrap_err();
        assert_eq!(long.error, RequestError::NotRequest.into());
    }

    #[test]
    fn active_tous_les_types_par_defaut() {
        assert_eq!(
            parse(&json!({"@type": "WebSocketPushEnable", "dataTypes": null})),
            Ok(ClientMessage::PushEnable {
                types: PushTypes::All,
                push_state: None
            })
        );
        let response = Response {
            method_responses: vec![Invocation::error(
                super::super::error::MethodErrorKind::ServerFail.into(),
                "c",
            )],
            ..Response::default()
        };
        let written = serde_json::to_value(ResponseMessage {
            request_id: None,
            response: &response,
        })
        .unwrap();
        assert_eq!(written.get("requestId"), None);
    }
}
