//! API HTTP des fournisseurs d'e-mail (Brevo, Mailgun, Postmark, Resend) par le client sortant
//! commun `lyxal_outbound` (K10, L3) : TLS de `lyxal_crypto`, délai borné (10 s), aucune
//! redirection suivie, réponse lue sur 64 Kio au plus. Les adresses des API sont fixées dans le
//! code ([`FixedUrl`]) : aucune valeur de la base ni d'une personne ne choisit l'hôte appelé (le
//! domaine Mailgun n'est qu'un segment de chemin, encodé).

use lyxal_outbound::header::{HeaderName, HeaderValue, ACCEPT};
use lyxal_outbound::{
    Auth, Body, BodyRead, Destination, Failure, FixedUrl, Method, OutboundClient, OutboundRequest,
};
use serde_json::{json, Map, Value};

use super::{
    classify_status, from_address, header_address, mailbox, missing, normalize_message_id,
    transport_error, unsubscribe_header, Credentials, EmailMessage, ProviderError, ProviderReceipt,
};
use crate::error::{NotificationError, NotificationResult};
use crate::models::IntegrationSettings;

const BREVO_URL: &str = "https://api.brevo.com/v3/smtp/email";
const MAILGUN_US_URL: &str = "https://api.mailgun.net/v3/";
const MAILGUN_EU_URL: &str = "https://api.eu.mailgun.net/v3/";
const POSTMARK_URL: &str = "https://api.postmarkapp.com/email";
const RESEND_URL: &str = "https://api.resend.com/emails";

/// Adresses des API.
#[derive(Debug, Clone)]
pub struct ApiEndpoints {
    brevo: FixedUrl,
    mailgun_us: FixedUrl,
    mailgun_eu: FixedUrl,
    postmark: FixedUrl,
    resend: FixedUrl,
}

fn parse(url: &str) -> NotificationResult<FixedUrl> {
    FixedUrl::production(url)
        .map_err(|_| NotificationError::Configuration("adresse d'API invalide".into()))
}

impl ApiEndpoints {
    /// Adresses de production des fournisseurs (constantes du code).
    pub fn production() -> NotificationResult<Self> {
        Ok(Self {
            brevo: parse(BREVO_URL)?,
            mailgun_us: parse(MAILGUN_US_URL)?,
            mailgun_eu: parse(MAILGUN_EU_URL)?,
            postmark: parse(POSTMARK_URL)?,
            resend: parse(RESEND_URL)?,
        })
    }

    /// Réservé aux tests : faux fournisseurs servis sous `base` (`http://127.0.0.1:<port>`) :
    /// `/brevo/v3/smtp/email`, `/mailgun-us/v3/<domaine>/messages`,
    /// `/mailgun-eu/v3/<domaine>/messages`, `/postmark/email`, `/resend/emails`. Toute adresse
    /// hors de la boucle locale est refusée.
    pub fn local(base: &str) -> NotificationResult<Self> {
        let at = |path: &str| {
            FixedUrl::local(&format!("{}{path}", base.trim_end_matches('/'))).map_err(|_| {
                NotificationError::Configuration(
                    "faux fournisseurs : http://127.0.0.1 seulement".into(),
                )
            })
        };
        Ok(Self {
            brevo: at("/brevo/v3/smtp/email")?,
            mailgun_us: at("/mailgun-us/v3/")?,
            mailgun_eu: at("/mailgun-eu/v3/")?,
            postmark: at("/postmark/email")?,
            resend: at("/resend/emails")?,
        })
    }
}

/// Client des API.
pub(crate) struct HttpApi {
    client: OutboundClient,
    endpoints: ApiEndpoints,
}

impl HttpApi {
    pub(crate) fn new(endpoints: ApiEndpoints, client: OutboundClient) -> Self {
        Self { client, endpoints }
    }

    pub(crate) async fn brevo(
        &self,
        settings: &IntegrationSettings,
        message: &EmailMessage,
        credentials: &Credentials,
    ) -> Result<ProviderReceipt, ProviderError> {
        let mut sender = Map::new();
        sender.insert(
            "email".into(),
            json!(header_address(from_address(settings)?)?),
        );
        if let Some(name) = clean_name(settings.from_name.as_deref()) {
            sender.insert("name".into(), json!(name));
        }
        let mut to = Map::new();
        to.insert("email".into(), json!(header_address(&message.to)?));
        if let Some(name) = clean_name(message.to_name.as_deref()) {
            to.insert("name".into(), json!(name));
        }
        let mut body = Map::new();
        body.insert("sender".into(), Value::Object(sender));
        body.insert("to".into(), json!([Value::Object(to)]));
        body.insert("subject".into(), json!(message.content.subject));
        body.insert("htmlContent".into(), json!(message.content.html));
        body.insert("textContent".into(), json!(message.content.text));
        if let Some(reply_to) = &settings.reply_to {
            body.insert(
                "replyTo".into(),
                json!({ "email": header_address(reply_to)? }),
            );
        }
        let headers = unsubscribe_headers(message)?;
        if !headers.is_empty() {
            body.insert("headers".into(), Value::Object(headers));
        }
        let request = post_json("brevo_email", &self.endpoints.brevo, &Value::Object(body))?.auth(
            Auth::ApiKeyHeader {
                name: HeaderName::from_static("api-key"),
                key: credentials.api_key()?,
            },
        );
        self.post(request, "messageId").await
    }

    pub(crate) async fn mailgun(
        &self,
        settings: &IntegrationSettings,
        message: &EmailMessage,
        credentials: &Credentials,
    ) -> Result<ProviderReceipt, ProviderError> {
        let domain = settings
            .domain
            .as_deref()
            .ok_or_else(|| missing("domain"))?;
        let base = match settings.region.as_deref() {
            Some("eu") => &self.endpoints.mailgun_eu,
            _ => &self.endpoints.mailgun_us,
        };
        // Domaine : un segment de chemin encodé, jamais l'hôte
        let url = base
            .with_segments(&[domain, "messages"])
            .map_err(|_| ProviderError::configuration("adresse Mailgun invalide"))?;
        let mut form: Vec<(&str, String)> = vec![
            (
                "from",
                mailbox(settings.from_name.as_deref(), from_address(settings)?)?,
            ),
            ("to", mailbox(message.to_name.as_deref(), &message.to)?),
            ("subject", message.content.subject.clone()),
            ("text", message.content.text.clone()),
            ("html", message.content.html.clone()),
        ];
        if let Some(reply_to) = &settings.reply_to {
            form.push(("h:Reply-To", header_address(reply_to)?.to_string()));
        }
        if let Some(link) = &message.list_unsubscribe {
            form.push((
                "h:List-Unsubscribe",
                format!("<{}>", unsubscribe_header(link)?),
            ));
            form.push((
                "h:List-Unsubscribe-Post",
                "List-Unsubscribe=One-Click".into(),
            ));
        }
        let form: Vec<(&str, &str)> = form
            .iter()
            .map(|(name, value)| (*name, value.as_str()))
            .collect();
        let request = OutboundRequest::new("mailgun_email", Method::POST, Destination::Fixed(&url))
            .auth(Auth::Basic {
                username: "api",
                password: credentials.api_key()?,
            })
            .header(ACCEPT, HeaderValue::from_static("application/json"))
            .body(Body::form(&form));
        self.post(request, "id").await
    }

    pub(crate) async fn postmark(
        &self,
        settings: &IntegrationSettings,
        message: &EmailMessage,
        credentials: &Credentials,
    ) -> Result<ProviderReceipt, ProviderError> {
        let mut body = Map::new();
        body.insert(
            "From".into(),
            json!(mailbox(
                settings.from_name.as_deref(),
                from_address(settings)?
            )?),
        );
        body.insert(
            "To".into(),
            json!(mailbox(message.to_name.as_deref(), &message.to)?),
        );
        body.insert("Subject".into(), json!(message.content.subject));
        body.insert("HtmlBody".into(), json!(message.content.html));
        body.insert("TextBody".into(), json!(message.content.text));
        body.insert("MessageStream".into(), json!("outbound"));
        if let Some(reply_to) = &settings.reply_to {
            body.insert("ReplyTo".into(), json!(header_address(reply_to)?));
        }
        let headers: Vec<Value> = unsubscribe_headers(message)?
            .into_iter()
            .map(|(name, value)| json!({ "Name": name, "Value": value }))
            .collect();
        if !headers.is_empty() {
            body.insert("Headers".into(), Value::Array(headers));
        }
        let request = post_json(
            "postmark_email",
            &self.endpoints.postmark,
            &Value::Object(body),
        )?
        .auth(Auth::ApiKeyHeader {
            name: HeaderName::from_static("x-postmark-server-token"),
            key: credentials.api_key()?,
        });
        self.post(request, "MessageID").await
    }

    pub(crate) async fn resend(
        &self,
        settings: &IntegrationSettings,
        message: &EmailMessage,
        credentials: &Credentials,
    ) -> Result<ProviderReceipt, ProviderError> {
        let mut body = Map::new();
        body.insert(
            "from".into(),
            json!(mailbox(
                settings.from_name.as_deref(),
                from_address(settings)?
            )?),
        );
        body.insert(
            "to".into(),
            json!([mailbox(message.to_name.as_deref(), &message.to)?]),
        );
        body.insert("subject".into(), json!(message.content.subject));
        body.insert("html".into(), json!(message.content.html));
        body.insert("text".into(), json!(message.content.text));
        if let Some(reply_to) = &settings.reply_to {
            body.insert("reply_to".into(), json!(header_address(reply_to)?));
        }
        let headers = unsubscribe_headers(message)?;
        if !headers.is_empty() {
            body.insert("headers".into(), Value::Object(headers));
        }
        let request = post_json("resend_email", &self.endpoints.resend, &Value::Object(body))?
            .auth(Auth::Bearer(credentials.api_key()?));
        self.post(request, "id").await
    }

    /// Envoie la requête et classe la réponse ; l'identifiant du message est lu dans le champ
    /// `id_field` d'une réponse acceptée.
    async fn post(
        &self,
        request: OutboundRequest<'_>,
        id_field: &str,
    ) -> Result<ProviderReceipt, ProviderError> {
        let response = self
            .client
            .send(request.read(BodyRead::Lenient))
            .await
            .map_err(|error| match error.failure {
                // Échange interrompu après l'envoi : classé comme une requête refusée (K10)
                Failure::Interrupted => {
                    ProviderError::configuration("requête refusée avant l'envoi")
                }
                _ => transport_error(error, "fournisseur injoignable"),
            })?;
        let status = response.status;
        if !response.is_success() {
            return Err(classify_status(status));
        }
        // Accepté : le message est parti ; une réponse illisible ou trop grande ne le renvoie pas
        let message_id = match response.body {
            Some(body) => serde_json::from_slice::<Value>(&body)
                .ok()
                .and_then(|value| {
                    value
                        .get(id_field)
                        .and_then(Value::as_str)
                        .map(str::to_string)
                })
                .and_then(|id| normalize_message_id(&id)),
            None => None,
        };
        if message_id.is_none() {
            tracing::warn!(
                status,
                "envoi accepté sans identifiant lisible : ses retours ne seront pas rattachés"
            );
        }
        Ok(ProviderReceipt {
            message_id,
            code: status,
        })
    }
}

/// Requête `POST` d'un document JSON vers l'adresse fixe `url` (`Accept: application/json`).
fn post_json<'a>(
    operation: &'static str,
    url: &'a FixedUrl,
    body: &Value,
) -> Result<OutboundRequest<'a>, ProviderError> {
    let bytes = serde_json::to_vec(body)
        .map_err(|_| ProviderError::configuration("message impossible à encoder"))?;
    Ok(
        OutboundRequest::new(operation, Method::POST, Destination::Fixed(url))
            .header(ACCEPT, HeaderValue::from_static("application/json"))
            .body(Body::json_bytes(bytes)),
    )
}

/// Nom affiché sans caractère de contrôle (vide : absent).
fn clean_name(name: Option<&str>) -> Option<String> {
    name.map(|n| n.chars().filter(|c| !c.is_control()).collect::<String>())
        .map(|n| n.trim().to_string())
        .filter(|n| !n.is_empty())
}

/// En-têtes `List-Unsubscribe` et `List-Unsubscribe-Post` (RFC 8058) d'un message non critique.
fn unsubscribe_headers(message: &EmailMessage) -> Result<Map<String, Value>, ProviderError> {
    let mut headers = Map::new();
    if let Some(link) = &message.list_unsubscribe {
        headers.insert(
            "List-Unsubscribe".into(),
            json!(format!("<{}>", unsubscribe_header(link)?)),
        );
        headers.insert(
            "List-Unsubscribe-Post".into(),
            json!("List-Unsubscribe=One-Click"),
        );
    }
    Ok(headers)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn production_endpoints_are_fixed_https_and_tests_stay_local() {
        let production = ApiEndpoints::production().expect("adresses");
        for url in [
            &production.brevo,
            &production.mailgun_us,
            &production.mailgun_eu,
            &production.postmark,
            &production.resend,
        ] {
            assert_eq!(url.scheme(), "https");
        }
        assert_eq!(production.brevo.as_str(), BREVO_URL);
        assert_eq!(production.mailgun_eu.host_str(), Some("api.eu.mailgun.net"));
        assert!(ApiEndpoints::local("http://127.0.0.1:8080").is_ok());
        assert!(ApiEndpoints::local("http://localhost:8080/").is_ok());
        for refused in [
            "https://127.0.0.1:8080",
            "http://10.0.0.1",
            "http://api.brevo.com",
            "pas une url",
        ] {
            assert!(ApiEndpoints::local(refused).is_err(), "{refused}");
        }
    }
}
