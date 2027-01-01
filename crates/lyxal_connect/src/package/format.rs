//! Forme des fichiers JSON d'un paquet de connecteur (décisions L33 à L35, plan §4.1, §4.2) :
//! structures fermées (`deny_unknown_fields`), lues par `serde`. Une clé inconnue, un type
//! inattendu ou une valeur hors liste fermée refuse le paquet (règle `json`). Les règles de
//! valeur de l'en-tête (hôtes déclarés, adresses OAuth, déclencheurs) et le schéma d'entrée de
//! chaque opération sont ensuite contrôlés par le moteur de `lyxal_core`, à l'installation
//! (`fn::connect_definition_register`, `fn::connect_operations_register`).
//!
//! Ces structures servent seulement au contrôle : les fichiers sont gardés et remis à la base
//! tels quels (JSON d'origine), jamais réécrits.

use std::collections::BTreeMap;

use serde::Deserialize;
use serde_json::Value;

/// Libellés traduits d'une opération ou d'un service (dans le paquet, décision L39).
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Labels {
    /// Français (verbe à l'infinitif : « Lister les clients »).
    pub fr: String,
    /// Anglais.
    pub en: String,
}

/// Libellés du connecteur ou d'un déclencheur : clés `lyxal_i18n` (surchargeables par
/// organisation).
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct KeyLabels {
    /// Clé du nom.
    pub name: String,
    /// Clé de la description.
    pub description: Option<String>,
}

/// Hôtes permis d'un connecteur.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Hosts {
    /// Noms exacts.
    #[serde(default)]
    pub exact: Vec<String>,
    /// Suffixes de domaine.
    #[serde(default)]
    pub suffixes: Vec<String>,
}

/// Champs du compte extérieur dans la réponse du point de jeton.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TokenFields {
    /// Pointeur JSON de l'identifiant.
    pub account_id: Option<String>,
    /// Pointeur JSON du libellé.
    pub account_label: Option<String>,
}

/// Moyen d'authentification déclaré.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AuthEntry {
    /// Moyen (liste fermée de [`crate::schemes::AUTH`]).
    pub kind: String,
    /// Façon d'appliquer le secret.
    pub apply: Option<String>,
    /// Adresse d'autorisation.
    pub authorize_url: Option<String>,
    /// Adresse du point de jeton.
    pub token_url: Option<String>,
    /// Adresse de révocation.
    pub revoke_url: Option<String>,
    /// Portées demandées par défaut.
    pub default_scopes: Option<Vec<String>>,
    /// Portées que l'autorisation peut demander en plus de celles des opérations et de
    /// `default_scopes` : portées d'exigences alternatives, exigées par aucune opération.
    pub offered_scopes: Option<Vec<String>>,
    /// `S256` ou `none`.
    pub pkce: Option<String>,
    /// Séparateur des portées.
    pub scope_separator: Option<String>,
    /// Compte extérieur dans la réponse du point de jeton.
    pub token_fields: Option<TokenFields>,
    /// Renouvellement de fond d'un jeton à fenêtre glissante, en jours.
    pub keep_alive_days: Option<u32>,
    /// `client_secret_basic` ou `client_secret_post`.
    pub client_auth: Option<String>,
    /// Champs de formulaire non secrets de la demande de jeton d'un moyen
    /// `oauth2_client_credentials` (lot CM3 : `app_id` de Fintecture) ou de l'échange du code
    /// d'un moyen `oauth2_code` (lot F5 : `expiring` de Shopify), en plus de ceux de la RFC 6749.
    pub token_params: Option<Vec<TokenParamEntry>>,
    /// Paramètres propres de l'adresse d'autorisation (textes).
    pub authorize_params: Option<BTreeMap<String, String>>,
    /// Émetteur attendu au retour (RFC 9207).
    pub issuer: Option<String>,
    /// En-tête de la clé (`api_key_header`).
    pub header: Option<String>,
    /// Paramètre de la clé dans l'adresse (`api_key_query`).
    pub param: Option<String>,
    /// Champ de la configuration d'une connexion qui choisit le nom de l'en-tête de la clé
    /// (`api_key_header` d'un connecteur à adresse choisie, plan §5.2).
    pub header_config: Option<String>,
    /// Gabarit de l'en-tête `authorization` d'un jeton appliqué en `bearer` (décision L47) :
    /// exactement une étiquette `{token}` ; absent : `Bearer {token}`.
    pub token_template: Option<String>,
    /// Signature de chaque requête par la clé privée de l'application, en plus du jeton (moyens
    /// `oauth2_code` et `oauth2_client_credentials` à hôtes déclarés, décision L50).
    pub request_signature: Option<RequestSignatureEntry>,
    /// Parties saisies d'une clé composée (`composite_key`, PR A7), d'un moyen `session`, ou
    /// d'un moyen à jeton qui y joint des en-têtes secrets : `oauth2_client_credentials`
    /// (rangées avec la connexion), `oauth2_code` (rangées avec le secret client de
    /// l'application) et `oauth2_jwt_bearer` (rangées avec la clé du compte de service, lot F6).
    pub parts: Option<Vec<String>>,
    /// En-têtes composés des parties : ceux d'une clé composée, ou ceux qu'un moyen à jeton
    /// ([`crate::composite::JOINING`]) pose en plus de son jeton (décision L49).
    pub headers: Option<Vec<ComposedHeader>>,
    /// Champs du corps où Rust pose les parties saisies (`body_key`).
    pub body_key: Option<BodyKeyEntry>,
    /// Service signé (`aws_sigv4`).
    pub service: Option<String>,
    /// Région signée (`aws_sigv4`) : littérale ou étiquette d'adresse `{nom}`.
    pub region: Option<String>,
    /// Appel de connexion d'un moyen `session` (décision L48).
    pub login: Option<SessionLoginEntry>,
    /// Appel de déconnexion d'un moyen `session`, fait au mieux à la suppression.
    pub logout: Option<SessionLogoutEntry>,
    /// Opération d'essai propre à ce moyen, à la place de celle de l'en-tête (une connexion
    /// d'application `client_credentials` n'a pas d'utilisateur).
    pub test: Option<OperationRef>,
    /// Opération « qui suis-je » propre à ce moyen.
    pub whoami: Option<OperationRef>,
}

/// Champs secrets de premier niveau du corps d'un appel ([`crate::body_key`]).
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BodyKeyEntry {
    /// `form` (`application/x-www-form-urlencoded`) ou `json` (objet).
    pub format: String,
    /// Nom du champ → partie saisie (`parts`).
    pub fields: BTreeMap<String, String>,
}

/// Champ supplémentaire d'une demande de jeton : nom du champ de formulaire et, au choix, source
/// de sa valeur (liste fermée de [`crate::token_params::SOURCES`] : `client_id`, l'identifiant du
/// client de l'application) ou texte fixe écrit dans le connecteur ; jamais un secret ni une
/// valeur venue d'une personne.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TokenParamEntry {
    /// Nom du champ de formulaire.
    pub name: String,
    /// Source de la valeur.
    pub source: Option<String>,
    /// Texte fixe ou adresse HTTPS fixe ([`crate::token_params::literal`]).
    pub value: Option<String>,
}

/// Signature de chaque requête d'un moyen (décision L50). Les composants signés sont fixés par
/// le schéma : `(request-target)`, `date`, `digest` quand la requête a un corps, puis l'en-tête
/// de l'identifiant de requête s'il est déclaré.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RequestSignatureEntry {
    /// Schéma (liste fermée de [`crate::schemes::SIGNATURE`]).
    pub scheme: String,
    /// Identifiant de la clé annoncé au service (liste fermée de [`crate::signing::KEY_IDS`] :
    /// `app.client_id`, l'identifiant du client de l'application).
    pub key_id: String,
    /// Empreinte du corps (liste fermée de [`crate::signing::DIGESTS`] : `sha-256`).
    pub digest: String,
    /// En-tête d'un identifiant de requête tiré à chaque appel (UUID version 4), signé.
    pub request_id_header: Option<String>,
}

/// En-tête composé des parties saisies (clé composée, en-têtes joints à un jeton, en-têtes d'un
/// appel de connexion) : nom en minuscules, gabarit (`{partie}`) et encodage facultatif.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ComposedHeader {
    /// Nom de l'en-tête.
    pub name: String,
    /// Gabarit de la valeur (`"{login}:{secret_key}"`).
    pub template: String,
    /// Encodage de la valeur composée (liste fermée de [`crate::composite::ENCODINGS`] :
    /// `base64`) ; absent : valeur telle quelle.
    pub encoding: Option<String>,
    /// Hôtes déclarés du connecteur auxquels l'en-tête est joint (en-tête joint à un jeton,
    /// lot F6 : `developer-token` de Google Ads ; en-tête d'une clé composée réservé à un
    /// environnement : `x-qonto-staging-token`) ; absent : tous. Un appel vers un autre hôte ne
    /// lit pas les parties et ne le pose pas.
    pub hosts: Option<Vec<String>>,
    /// Vrai : en-tête posé aussi sur les demandes au point de jeton (échange du code,
    /// renouvellement) et au point de révocation, vers un hôte de `hosts` (bac à sable de
    /// Qonto) ; moyen `oauth2_code` seulement.
    pub token_request: Option<bool>,
}

/// Appel de connexion d'un moyen `session` (décision L48) : `POST` à `url`, jeton lu au pointeur
/// `token` de la réponse.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SessionLoginEntry {
    /// Adresse HTTPS d'un hôte déclaré (étiquettes d'adresse permises).
    pub url: String,
    /// `POST` (défaut) ou `GET` ; en `GET`, aucun corps : valeurs saisies dans les en-têtes
    /// seulement, jamais dans l'adresse.
    pub method: Option<String>,
    /// Corps : JSON ou formulaire (exigé en `POST`, refusé en `GET`).
    pub body: Option<SessionBodyEntry>,
    /// En-têtes composés des parties saisies (`{partie}`).
    pub headers: Option<Vec<ComposedHeader>>,
    /// Pointeur JSON du jeton dans la réponse.
    pub token: String,
    /// Pointeur JSON de la durée du jeton en secondes.
    pub expires_in: Option<String>,
    /// Pointeur JSON de l'échéance du jeton (date RFC 3339 ou secondes Unix).
    pub expires_at: Option<String>,
    /// Durée supposée du jeton quand la réponse ne la donne pas, et plafond dans tous les cas.
    pub ttl_seconds: u32,
}

/// Corps d'un appel de connexion : un seul genre. Feuilles : littéral, `secret.<partie>`
/// (valeur saisie) ou `config.<champ>` (configuration de la connexion) ; `{ "$value": x }` :
/// littéral tel quel.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SessionBodyEntry {
    /// Gabarit d'un document JSON.
    pub json: Option<Value>,
    /// Champs d'un formulaire.
    pub form: Option<BTreeMap<String, Value>>,
}

/// Appel de déconnexion d'un moyen `session`.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SessionLogoutEntry {
    /// `POST` ou `DELETE`.
    pub method: String,
    /// Adresse HTTPS d'un hôte déclaré (étiquettes d'adresse permises).
    pub url: String,
}

/// Étiquette d'adresse (décision L42, plan §4.9) : valeur remplacée dans les gabarits des
/// adresses de base, d'autorisation, de jeton et de révocation (`{nom}`).
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AddressLabel {
    /// `config` (saisie à la connexion), `app` (réglage de l'application OAuth) ou `token`
    /// (réponse du point de jeton, gardée avec la connexion).
    pub source: String,
    /// Pointeur JSON de la valeur dans la réponse du point de jeton (`token` seulement).
    pub pointer: Option<String>,
    /// Règles de la valeur au format de `lyxal_core` (moteur unique), vérifiées à l'installation ;
    /// absentes d'un choix fermé d'hôtes, dont les valeurs admises sont les clés de `hosts`.
    #[serde(default)]
    pub pipeline: Vec<Value>,
    /// Choix fermé d'hôtes (lot M4) : valeur courte saisie (`eu`) → textes d'hôte complets, par
    /// nom (`{ "api": "api.eu.exemple.com" }`), pris par les gabarits `{nom.texte}`.
    pub hosts: Option<BTreeMap<String, BTreeMap<String, String>>>,
    /// Valeur courte prise quand la connexion n'en donne pas (choix fermé d'hôtes seulement).
    pub default: Option<String>,
}

/// Débit déclaré.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RateLimit {
    /// Requêtes par seconde pour toute l'installation.
    pub per_second: u32,
    /// Rafale (informative).
    pub burst: Option<u32>,
    /// `connection`, `app` ou `provider`.
    pub level: Option<String>,
    /// En-tête d'attente propre au service, lu sur un `429` sans `Retry-After` (lot F5).
    pub wait: Option<WaitEntry>,
}

/// En-tête par lequel un service dit combien attendre après un `429`.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WaitEntry {
    /// Nom de l'en-tête, en minuscules.
    pub header: String,
    /// Unité de sa valeur ([`crate::catalog::WAIT_UNITS`]) : durée (`seconds`, `milliseconds`)
    /// ou heure de reprise (`unix_seconds`, `unix_milliseconds`).
    pub unit: String,
}

/// Opération désignée (essai, « qui suis-je »).
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OperationRef {
    /// Identifiant de l'opération.
    pub operation: String,
}

/// Service d'un connecteur (décision L34).
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ServiceEntry {
    /// Identifiant (`snake_case`, nom du fichier `services/<id>.json`).
    pub id: String,
    /// Libellés traduits.
    pub labels: Labels,
}

/// Signature ou jeton d'un webhook.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Signature {
    /// En-tête de la signature ou du jeton.
    pub header: Option<String>,
    /// Préfixe retiré.
    pub prefix: Option<String>,
    /// En-tête de l'horodatage signé.
    pub timestamp_header: Option<String>,
    /// Pointeur du jeton dans chaque élément.
    pub pointer: Option<String>,
    /// Algorithme du HMAC (`sha256`, `sha1`).
    pub algorithm: Option<String>,
    /// Encodage de la signature (`hex`, `base64`).
    pub encoding: Option<String>,
    /// Contenu signé (liste fermée).
    pub content: Option<String>,
    /// En-tête en liste : `k=v,…` (Stripe) ou `v1,<signature> …` (Svix).
    pub list: Option<SignatureList>,
    /// En-tête de l'identifiant du message, signé avec lui (contenu `id.timestamp.body`, Svix).
    pub id_header: Option<String>,
    /// Encodage du secret saisi (`base64` : clé du HMAC = octets décodés, Svix) ; absent : le
    /// texte du secret tel quel.
    pub secret_encoding: Option<String>,
    /// Préfixe du secret saisi, retiré avant le décodage (`whsec_`).
    pub secret_prefix: Option<String>,
    /// Unité de l'horodatage (`seconds`, `milliseconds`), ou `iso8601` (date RFC 3339).
    pub timestamp_unit: Option<String>,
    /// Tolérance de l'horodatage, en secondes.
    pub tolerance_seconds: Option<i64>,
}

/// En-tête de signature en liste : clés de l'horodatage et des signatures.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SignatureList {
    /// Forme de la liste : `pairs` (défaut : `k=v` séparés par des virgules, Stripe) ou
    /// `versioned` (`<version>,<signature>` séparés par des espaces, Svix).
    pub form: Option<String>,
    /// Clé de l'horodatage (`t`), forme `pairs` seulement.
    pub timestamp: Option<String>,
    /// Clé (`pairs` : `v1`) ou version (`versioned` : `v1`) des signatures.
    pub signature: String,
}

/// Déclencheur (webhook ou interrogation).
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Trigger {
    /// Identifiant.
    pub id: String,
    /// `webhook_app`, `webhook_subscription`, `webhook_manual` ou `polling`.
    pub kind: String,
    /// Vérification de la signature.
    pub verification: Option<String>,
    /// Signature ou jeton.
    pub signature: Option<Signature>,
    /// Origine du secret.
    pub secret: Option<String>,
    /// Poignée de main.
    pub handshake: Option<String>,
    /// Cycle de vie d'un abonnement chez le fournisseur.
    pub subscription: Option<String>,
    /// Options du cycle de vie.
    pub subscription_options: Option<Value>,
    /// Portées exigées.
    pub scopes: Option<Vec<String>>,
    /// Schéma de la configuration (format de règles de `lyxal_core`).
    pub config: Option<Value>,
    /// Pointeur d'un lot d'éléments (vide : le corps est lui-même un tableau).
    pub items: Option<String>,
    /// Forme du corps reçu (`json` par défaut, `form` : formulaire encodé, Twilio).
    pub body_format: Option<String>,
    /// Pointeur de l'identifiant de l'événement.
    pub event_id: Option<String>,
    /// Pointeurs dont les valeurs réunies identifient l'événement, quand aucune ne suffit
    /// (HubSpot).
    pub event_id_fields: Option<Vec<String>>,
    /// En-têtes de l'identifiant de l'événement.
    pub event_id_headers: Option<Vec<String>>,
    /// Pointeur du type de l'événement.
    pub event_type: Option<String>,
    /// En-tête du type de l'événement.
    pub event_type_header: Option<String>,
    /// En-têtes gardés avec le message.
    pub keep_headers: Option<Vec<String>>,
    /// Pointeur du compte extérieur (webhook d'application).
    pub route_by: Option<String>,
    /// Libellés (clés `lyxal_i18n`).
    pub labels: Option<KeyLabels>,
    /// Opération de liste (interrogation).
    pub operation: Option<String>,
    /// Déduplication (`key` ou `timestamp`).
    pub dedup: Option<String>,
    /// Intervalle par défaut entre deux passes.
    pub interval_seconds: Option<u32>,
}

/// En-tête d'un paquet (`connector.json`).
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Header {
    /// Identifiant du connecteur (nom du répertoire).
    pub id: String,
    /// Version `MAJEURE.MINEURE.CORRECTIF`.
    pub version: String,
    /// Nom et description (clés `lyxal_i18n`).
    pub labels: KeyLabels,
    /// Catégories.
    #[serde(default)]
    pub categories: Vec<String>,
    /// `beta` ou `stable`.
    pub stability: Option<String>,
    /// Mainteneurs.
    pub maintainers: Option<Vec<String>>,
    /// Documentation du fournisseur.
    pub documentation: Option<String>,
    /// `declared`, `user_chosen` ou `none`.
    pub destination: Option<String>,
    /// Hôtes permis.
    pub hosts: Option<Hosts>,
    /// Adresse de base (gabarit : étiquettes `{nom}` permises).
    pub base_url: Option<String>,
    /// Étiquettes des gabarits d'adresses (décision L42).
    #[serde(default)]
    pub address_labels: BTreeMap<String, AddressLabel>,
    /// Moyens d'authentification.
    pub auth: Vec<AuthEntry>,
    /// Débit déclaré.
    pub rate_limit: Option<RateLimit>,
    /// Opération d'essai d'une connexion.
    pub test: Option<OperationRef>,
    /// Opération « qui suis-je ».
    pub whoami: Option<OperationRef>,
    /// Services (un fichier `services/<id>.json` chacun).
    #[serde(default)]
    pub services: Vec<ServiceEntry>,
    /// Déclencheurs.
    #[serde(default)]
    pub triggers: Vec<Trigger>,
}

/// Fichier d'un service (`services/<id>.json`).
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ServiceFile {
    /// Opérations déclarées du service.
    pub operations: Vec<Operation>,
}

/// Fonctions propres d'une opération (cas particuliers, écrites en SurrealQL dans
/// `functions/*.surql`).
#[derive(Debug, Clone, Copy, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OwnFunctions {
    /// `fn::connect_op_<id>_v<majeure>_<opération>_request` au lieu de la déclaration HTTP.
    #[serde(default)]
    pub request: bool,
    /// `fn::connect_op_<id>_v<majeure>_<opération>_response` au lieu de la lecture déclarée.
    #[serde(default)]
    pub response: bool,
}

/// Corps déclaré : un seul genre.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DeclaredBody {
    /// Gabarit d'un corps JSON (liaisons aux feuilles, `{ "$value": … }` pour un littéral).
    pub json: Option<Value>,
    /// Champs d'un formulaire (liaison ou littéral par champ).
    pub form: Option<BTreeMap<String, Value>>,
    /// Encodeur nommé de la liste fermée.
    pub encoder: Option<String>,
    /// Gabarit de la valeur remise à l'encodeur.
    pub value: Option<Value>,
    /// Requête GraphQL (décision L44).
    pub graphql: Option<GraphqlBody>,
}

/// Corps GraphQL déclaré (décision L44) : un document **littéral** (une requête ou une
/// mutation), jamais construit à l'exécution ; variables liées aux entrées.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GraphqlBody {
    /// Document GraphQL : une seule opération, `query` (lecture) ou `mutation` (écriture).
    pub query: String,
    /// Gabarit des variables (objet, liaisons aux feuilles).
    pub variables: Option<Value>,
    /// Nom de l'opération (`operationName`).
    pub operation_name: Option<String>,
}

/// Forme HTTP déclarée d'une opération.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Http {
    /// Méthode.
    pub method: String,
    /// Adresse de base propre à l'opération (HTTPS, hôte déclaré par l'en-tête, sans étiquette
    /// ni paramètre) à la place de celle du connecteur : API servie par un autre hôte du
    /// connecteur (API Google, PR V1-3). Connecteur dont l'adresse de base prend un choix fermé
    /// d'hôtes : un texte du même choix à la place de tout l'hôte (`https://{environment.compte}`,
    /// QuickBooks), jamais une adresse écrite.
    pub base_url: Option<String>,
    /// Segments du chemin (liaison ou littéral chacun).
    #[serde(default)]
    pub path: Vec<Value>,
    /// Barre oblique finale ajoutée après le dernier segment (chemin non vide) : fournisseur
    /// qui l'exige et répond par une redirection sans elle (Django REST Framework, RNB), les
    /// redirections n'étant jamais suivies. Aucun segment vide n'est admis pour autant.
    #[serde(default)]
    pub trailing_slash: bool,
    /// Paramètres de requête (liaison ou littéral ; absent : omis).
    #[serde(default)]
    pub query: BTreeMap<String, Value>,
    /// En-têtes (noms en minuscules).
    #[serde(default)]
    pub headers: BTreeMap<String, Value>,
    /// En-têtes dont la valeur est un objet sérialisé en JSON par Rust (décision L45).
    #[serde(default)]
    pub json_headers: BTreeMap<String, Value>,
    /// Corps.
    pub body: Option<DeclaredBody>,
    /// `default`, `none` ou le nom du moyen.
    pub auth: Option<String>,
    /// Redirection suivie par Rust, une seule fois (téléchargement de OneDrive, lot F6).
    pub redirect: Option<Redirect>,
}

/// Redirection d'un téléchargement (`GET`, `output.format` `binary`) : une réponse `301`, `302`,
/// `303`, `307` ou `308` est suivie **une seule fois**, en HTTPS, vers un hôte sous un de ces
/// suffixes, sans le jeton ni aucun en-tête de la requête. L'adresse, qui donne accès au fichier,
/// n'est jamais remise à SurrealQL ni rendue.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Redirect {
    /// Suffixes d'hôtes (`sharepoint.com` : le nom et ses sous-noms), 1 à 8.
    pub suffixes: Vec<String>,
}

/// Pagination déclarée (liste fermée de styles, décision L33).
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pagination {
    /// Style.
    pub style: String,
    /// Paramètre de la requête qui porte le curseur, le jeton, le décalage ou la page.
    pub param: Option<String>,
    /// Champ du corps JSON (`body_cursor`) ou variable GraphQL (`graphql_cursor`) qui porte le
    /// curseur ; à la place de `param`, champ du corps JSON ou variable GraphQL, lié à une
    /// entrée, qui porte le numéro ou le rang de la page (`page_number`, `offset_limit` ;
    /// Légifrance `pageNumber`, monday `page`, lot F8).
    pub field: Option<String>,
    /// Pointeur JSON de la valeur suivante (curseur, jeton, adresse).
    pub next: Option<String>,
    /// En-tête de la réponse qui porte le curseur suivant, à la place de `next` (`cursor_param` ;
    /// HubRise `x-cursor-next`).
    pub next_header: Option<String>,
    /// Départage de deux éléments au même curseur (`cursor_param` avec `next`, sans
    /// `increasing` ; ClickUp : `start`, une date, et `start_id`) : second paramètre de la page
    /// suivante, toujours envoyé avec le premier (lot F8).
    pub tie: Option<Tie>,
    /// Pointeur JSON d'un booléen « encore des éléments ».
    pub has_more: Option<String>,
    /// Pointeur JSON des éléments de la page (défaut : celui de la sortie).
    pub items: Option<String>,
    /// Taille d'une page : liaison ou nombre (`offset_limit`, `page_number`) ; une page plus
    /// courte est alors la dernière. Absente quand le service peut rendre moins d'éléments que
    /// demandé (maximum non documenté) : seule une page vide termine la liste.
    pub size: Option<Value>,
    /// Première page (`page_number`, 1 par défaut) ou premier décalage (`offset_limit`, 0).
    pub start: Option<i64>,
    /// Opération de la suite (`continue_operation`).
    pub operation: Option<String>,
    /// Pointeur JSON du nombre total d'éléments de la liste (`page_number`, `offset_limit`) :
    /// la suite s'arrête quand les pages lues atteignent ce total, pas sur une page incomplète.
    pub total: Option<String>,
    /// Le décalage avance de la taille demandée, jamais du nombre d'éléments rendus, et seul le
    /// total finit la liste (`offset_limit` avec `total` et taille connue) : pour un service qui
    /// compte rang et total avant de réunir des lignes (Innovorder).
    #[serde(default)]
    pub step_by_size: bool,
    /// Pas de page suivante après une page sans élément, même si la réponse porte encore un
    /// jeton (`cursor_param`, `page_token` ; HelloAsso).
    #[serde(default)]
    pub stop_on_empty: bool,
    /// Curseur entier qui doit dépasser celui de la page lue (`cursor_param` avec `next`, ou
    /// `body_cursor`, écrit alors en nombre (PostHog `nextOffset`, lot F8) ; sans
    /// `stop_on_empty`) : une page vidée par un filtre ne finit pas la liste, une borne à zéro ou
    /// qui n'avance pas ne la fait jamais repartir du début (Lightspeed Retail).
    #[serde(default)]
    pub increasing: bool,
    /// Rang au-delà duquel le service refuse de lire (`offset_limit`, `page_number` : décalage
    /// plus taille, ou numéro de page fois taille) : la page qui le dépasserait n'est jamais
    /// demandée et la liste est rendue `truncated` (lot F5).
    pub max_rank: Option<u64>,
    /// Entrée facultative (`input.<nom>`) qui porte une adresse gardée d'une lecture précédente
    /// (`next_url` : lien « delta » de Microsoft Graph) : appelée telle quelle à la place de la
    /// première page (lot F6). Son hôte est contrôlé comme celui de toute page suivante.
    pub resume: Option<String>,
}

/// Second paramètre d'une page suivante (`pagination.tie`).
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tie {
    /// Paramètre de la requête, autre que `pagination.param`.
    pub param: String,
    /// Pointeur JSON de sa valeur, prise sur le même élément que le curseur.
    pub next: String,
}

/// Lecture déclarée des erreurs (liste fermée de styles).
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Errors {
    /// Style.
    pub style: String,
    /// Pointeur JSON du code du fournisseur (`json_pointer`, `success_code`).
    pub code: Option<String>,
    /// Valeur du code d'une réponse réussie (`success_code` : texte, nombre ou booléen) ; toute
    /// autre valeur au pointeur `code` d'une réponse 2xx est un refus du fournisseur.
    pub success: Option<Value>,
    /// Pointeur JSON des erreurs d'utilisateur d'une mutation GraphQL (`graphql_errors` :
    /// `userErrors` de Shopify) ; une liste non vide est un refus.
    pub user_errors: Option<String>,
    /// Résultat en union d'une mutation GraphQL (`graphql_errors` : succès ou rejets typés de
    /// Swan) ; un membre rendu hors des succès est un refus du fournisseur.
    pub rejection: Option<Rejection>,
    /// Pointeur JSON des éléments refusés d'une écriture par lot, rendus dans une réponse 2xx
    /// (`insertErrors` de BigQuery) ; une liste non vide est un refus du fournisseur (lot F6).
    pub partial: Option<String>,
}

/// Lecture du membre rendu d'une union GraphQL (`__typename` du résultat d'une mutation).
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rejection {
    /// Pointeur JSON du résultat de la mutation (`/data/<champ>`), dont `__typename` est lu.
    pub pointer: String,
    /// Noms des types de succès de l'union ; tout autre type rendu est un rejet.
    pub success: Vec<String>,
}

/// Sortie déclarée.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Output {
    /// Pointeur JSON dans le corps (défaut : le corps entier).
    pub pointer: Option<String>,
    /// Clé sous laquelle la valeur est rendue (défaut : la valeur elle-même).
    pub key: Option<String>,
    /// Valeur rendue quand la réponse, un objet, n'a rien au pointeur : liste vide (`[]`)
    /// seulement (un service en protobuf omet les listes vides, Google ; lot F6).
    pub empty: Option<Value>,
    /// Champs gardés à côté de la liste (`key` exigée) : clé `snake_case` rendue → pointeur JSON
    /// dans le corps (jeton de synchronisation, résultat incomplet) ; un champ absent est omis.
    pub keep: Option<BTreeMap<String, String>>,
    /// En-têtes de la réponse rendus à côté de la sortie : clé `snake_case` → nom d'en-tête en
    /// minuscules (`location` d'une opération longue acceptée en `202`).
    pub headers: Option<BTreeMap<String, String>>,
    /// Propriétés secrètes retirées de la réponse avant toute fonction SurrealQL : noms (à toute
    /// profondeur) ou pointeurs `/…` avec `*` et `/**/…` ([`crate::redact`], lot F4).
    pub redact: Option<Vec<String>>,
    /// Forme du corps d'une réponse `2xx` ([`crate::response::FORMATS`]) ; absente : JSON, et
    /// toute autre réponse est refusée (lot F5).
    pub format: Option<String>,
}

/// Opération déclarée (décision L33).
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Operation {
    /// Identifiant (`snake_case`, unique dans le connecteur).
    pub id: String,
    /// `read` ou `write`.
    pub effect: String,
    /// Portées exigées : celles demandées et annoncées manquantes.
    #[serde(default)]
    pub scopes: Vec<String>,
    /// Ensembles de portées dont un seul, entier, suffit à la place de `scopes` (lot F6).
    pub scopes_any: Option<Vec<Vec<String>>>,
    /// Libellés traduits.
    pub labels: Labels,
    /// Schéma d'entrée (format de règles de `lyxal_core`).
    pub input: Option<Value>,
    /// Forme HTTP (absente avec une fonction de requête propre).
    pub http: Option<Http>,
    /// Pagination.
    pub pagination: Option<Pagination>,
    /// Sortie.
    pub output: Option<Output>,
    /// Erreurs.
    pub errors: Option<Errors>,
    /// En-tête d'idempotence d'une écriture.
    pub idempotency_header: Option<String>,
    /// Plafond de pages.
    pub max_pages: Option<u32>,
    /// Fonctions propres.
    #[serde(default)]
    pub functions: OwnFunctions,
}

/// Styles de pagination (décision L33).
pub const PAGINATION_STYLES: &[&str] = &[
    "none",
    "cursor_param",
    "page_token",
    "next_url",
    "link_header",
    "offset_limit",
    "page_number",
    "body_cursor",
    "continue_operation",
    "graphql_cursor",
];

/// Sources des étiquettes d'adresse (décision L42).
pub const ADDRESS_SOURCES: &[&str] = &["config", "app", "token"];

/// Styles d'erreur (décision L33).
pub const ERROR_STYLES: &[&str] = &[
    "http_status",
    "stripe",
    "google",
    "graph",
    "slack_ok",
    "graphql_errors",
    "json_pointer",
    "github",
    "meta",
    "hubspot",
    "success_code",
];
