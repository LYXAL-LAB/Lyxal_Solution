//! Exécution des opérations (PR 3) contre un faux fournisseur sur la boucle locale : essai et
//! activation d'une connexion par clé, compte extérieur par « qui suis-je », pagination,
//! reprises (lecture, écriture idempotente, débit rendu par le connecteur), issue inconnue d'une
//! écriture jamais rejouée, renouvellement après un jeton refusé, description de requête
//! refusée, destination interne refusée, adresse choisie du connecteur HTTP générique,
//! encodeur du message Gmail, compte extérieur d'une autorisation Google par « qui suis-je »,
//! cas enregistrés de chaque opération des connecteurs de la V1 et des connecteurs d'essai
//! `test_shop`, `test_openapi`, `test_graphql`, `test_discovery` et `test_stone`
//! (`tests/fixtures/recorded/` ; cas générés par `scripts/connect/generate.py` pour les quatre
//! derniers).

use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use lyxal_connect::models::{
    AppCreateParams, ConnectionCreateParams, ConnectionRefParams, ConnectionState,
};
use lyxal_connect::{
    CallbackRequest, ClientParts, ConnectClient, ConnectStore, Connections, ConnectorRunner,
    DefinitionInstaller, EmbeddedPackage, Endpoints, ExecuteRequest, OAuthFlow, RunnerKey,
    StartRequest, StaticCredentials, TokenSettings, TokenSource, ABBY, ACTIVECAMPAIGN, ACUITY,
    AGORAPULSE, AIRCALL, AIRTABLE, ALGOLIA, ALMA, ANKORSTORE, ANNUAIRE_ADMINISTRATION, API_CARTO,
    API_GEO, ASANA, ATTIO, AVIS_VERIFIES, AXONAUT, BACK_MARKET, BAMBOOHR, BASEROW, BATCH, BDNB,
    BEDS24, BITBUCKET, BITLY, BOAMP, BODACC, BOX, BOXTAL, BREVO, BRIDGE, BUFFER, CALENDLY, CAL_COM,
    CHARGEBEE, CHIFT, CHORUS_PRO, CLICKUP, CLOSE, CLOUDBEDS, COLISSIMO, CONFLUENCE, CRISP,
    CUSTOMER_IO, DASHDOC, DATA_ADEME, DATA_ECONOMIE, DATA_FAIR, DATA_LAPOSTE, DENDREO, DISCORD,
    DOCUSEAL, DOCUSIGN, DOLIBARR, DROPBOX, DROPBOX_SIGN, DROPCONTACT, EBAY, EDUSIGN, EVOLIZ,
    FACTORIAL, FATHOM, FIGMA, FINTECTURE, FOLK, FRESHDESK, FRESHSERVICE, FRONT, GEOPLATEFORME,
    GITHUB, GITLAB, GOCARDLESS, GOODFLAG, GOOGLE, GRIST, GUESTY, HELLOASSO, HIBOB, HOSTAWAY, HTTP,
    HUBRISE, HUBSPOT, HUNTER, IADVIZE, INFOMANIAK, INFO_FINANCIERE, INNOVORDER, INPI_RNE, INQOM,
    INSEE_MELODI, INSEE_METADONNEES, INSEE_SERIES, INSEE_SIRENE, INTERCOM, JIRA, JOTFORM,
    JOURNAL_OFFICIEL, JOURS_FERIES, JUDILIBRE, KIZEO_FORMS, KLAVIYO, LA_BONNE_ALTERNANCE,
    LA_GROWTH_MACHINE, LEARNING360, LEGIFRANCE, LEMLIST, LENGOW, LIGHTSPEED_RESTAURANT,
    LIGHTSPEED_RETAIL, LINEAR, LIVESTORM, LUCCA, MAGENTO, MAILCHIMP, MAILERLITE, MAILGUN, MAILJET,
    MAPOTEMPO, MENTION, MEWS, MICROSOFT, MIRO, MOLLIE, MONDAY, MON_ENTREPRISE, MOODLE, MYUNISOFT,
    NOCRM, NOTION, OCTOPUSH, ODOO, OPENDATASOFT, OPEN_URSSAF, OVHCLOUD, PANDADOC, PARTOO, PAYFIT,
    PAYPAL, PAYPLUG, PDFMONKEY, PENNYLANE, PERSONIO, PINTEREST, PIPEDRIVE, POSTHOG, PRESTASHOP,
    PROCORE, QONTO, QUICKBOOKS, RECHERCHE_ENTREPRISES, RECRUITEE, RINGOVER, RNB, SAGE_ACCOUNTING,
    SAGE_ACTIVE, SALESFORCE, SAMSARA, SCALEWAY, SELLSY, SENDCLOUD, SENDGRID, SHIPPO, SHOPIFY,
    SLACK, SMARTSHEET, SMSMODE, SPENDESK, SQUARE, STANCER, STRIPE, SUMUP, SURVEYMONKEY, SWAN,
    SYNCHROTEAM, SYSTEME_IO, TALEEZ, TALLY, TEAMTAILOR, TEST_AUTH, TEST_DISCOVERY, TEST_ECHO,
    TEST_GRAPHQL, TEST_OPENAPI, TEST_REGION, TEST_SHOP, TEST_STONE, THEFORK, TODOIST, TRELLO,
    TRUSTPILOT, TWILIO, TYPEFORM, UNIVERSIGN, UPS, URSSAF_TIERS_PRESTATION, VOSFACTURES, WEBFLOW,
    WEBSTAT, WEDOF, WEEZEVENT, WELCOME_TO_THE_JUNGLE, WHATSAPP, WOOCOMMERCE, WORDPRESS, WORKABLE,
    XERO, YOUSIGN, YUMAN, ZENDESK, ZOHO_CRM, ZOOM,
};
use lyxal_crypto::{EncryptionKey, KeyId, ResolvedKey, SecretBytes, SecretString};
use lyxal_outbound::{HttpSettings, OutboundClient, RetryPolicy, StaticResolver};
use lyxal_secrets::models::SecretCreateParams;
use lyxal_secrets::{ClientWrite, MasterKeys, SecretsClient, SecretsStore};
use lyxal_surreal::ToSql;
use serde_json::{json, Value};

use crate::provider::{Provider, Reply};
use crate::support::{bench, person, run, Bench};

pub const TENANT: &str = "auth_organization:alpha";
const PUBLIC: &str = "https://console.lyxal.test";

/// Hôtes déclarés par les connecteurs, menés au faux fournisseur.
const HOSTS: &[&str] = &[
    "echo.lyxal.test",
    "a.contenu.lyxal.test",
    "essai.sharepoint.com",
    "slack.com",
    "api.stripe.com",
    "www.googleapis.com",
    "addressvalidation.googleapis.com",
    "admin.googleapis.com",
    "aiplatform.googleapis.com",
    "analyticsadmin.googleapis.com",
    "analyticsdata.googleapis.com",
    "androidpublisher.googleapis.com",
    "bigquery.googleapis.com",
    "books.googleapis.com",
    "businessprofileperformance.googleapis.com",
    "chat.googleapis.com",
    "classroom.googleapis.com",
    "cloudidentity.googleapis.com",
    "commentanalyzer.googleapis.com",
    "docs.googleapis.com",
    "forms.googleapis.com",
    "generativelanguage.googleapis.com",
    "gmail.googleapis.com",
    "googleads.googleapis.com",
    "keep.googleapis.com",
    "meet.googleapis.com",
    "merchantapi.googleapis.com",
    "mybusinessaccountmanagement.googleapis.com",
    "mybusinessbusinessinformation.googleapis.com",
    "mybusinesslodging.googleapis.com",
    "mybusinessnotifications.googleapis.com",
    "mybusinessplaceactions.googleapis.com",
    "mybusinessverifications.googleapis.com",
    "people.googleapis.com",
    "photoslibrary.googleapis.com",
    "places.googleapis.com",
    "searchconsole.googleapis.com",
    "sheets.googleapis.com",
    "slides.googleapis.com",
    "storage.googleapis.com",
    "tasks.googleapis.com",
    "translation.googleapis.com",
    "vision.googleapis.com",
    "workspaceevents.googleapis.com",
    "youtube.googleapis.com",
    "youtubeanalytics.googleapis.com",
    "graph.microsoft.com",
    "api.crm.exemple.test",
    "sso.crm.exemple.test",
    "boutique.shop.lyxal.test",
    "api.region.lyxal.test",
    "api.eu.region.lyxal.test",
    "api.region.lyxal.com.test",
    "comptes.region.lyxal.test",
    "comptes.eu.region.lyxal.test",
    "comptes.region.lyxal.com.test",
    "api.auth.lyxal.test",
    "api.atelier.lyxal.test",
    "api.vitrine.lyxal.test",
    "api.agenda.lyxal.test",
    "api.coffre.lyxal.test",
    "api.github.com",
    "api.notion.com",
    "api.dropboxapi.com",
    "content.dropboxapi.com",
    "api.brevo.com",
    "graph.facebook.com",
    "api.hubapi.com",
    "thirdparty.qonto.com",
    "oauth.qonto.com",
    "app.pennylane.com",
    "boutique-essai.myshopify.com",
    "partner-api.payfit.com",
    "atelier-essai.ilucca.net",
    "accounts.world.luccasoftware.com",
    "api.dropcontact.com",
    "api.insee.fr",
    "api-sandbox.yousign.app",
    "recherche-entreprises.api.gouv.fr",
    "geo.api.gouv.fr",
    "data.geopf.fr",
    "apicarto.ign.fr",
    "calendrier.api.gouv.fr",
    "bodacc-datadila.opendatasoft.com",
    "boamp-datadila.opendatasoft.com",
    "journal-officiel-datadila.opendatasoft.com",
    "api-lannuaire.service-public.gouv.fr",
    "open.urssaf.fr",
    "data.economie.gouv.fr",
    "www.info-financiere.gouv.fr",
    "data.ademe.fr",
    "data.laposte.fr",
    "mon-entreprise.urssaf.fr",
    "rnb-api.beta.gouv.fr",
    "api.apprentissage.beta.gouv.fr",
    "sandbox-api.piste.gouv.fr",
    "api.piste.gouv.fr",
    "oauth.piste.gouv.fr",
    "sandbox-oauth.piste.gouv.fr",
    "api.bridgeapi.io",
    "webstat.banque-france.fr",
    "api.bdnb.io",
    "axonaut.com",
    "api.sellsy.com",
    "login.sellsy.com",
    "api.abby.fr",
    "api.factorialhr.com",
    "id.factorialhr.com",
    "api.taleez.com",
    "api.urssaf.fr",
    "api.sumup.com",
    "api.helloasso.com",
    "auth.helloasso.com",
    "public-api.spendesk.com",
    "api.swan.io",
    "oauth.swan.io",
    "www.evoliz.io",
    "api.getalma.eu",
    "registre-national-entreprises.inpi.fr",
    "api.procore.com",
    "login.procore.com",
    "api.inqom.com",
    "auth.inqom.com",
    "panel.sendcloud.sc",
    "account.sendcloud.com",
    "api.boxtal.com",
    "api.weezevent.com",
    "accounts.weezevent.com",
    "api.fintecture.com",
    "public-api.ringover.com",
    "api.iadvize.com",
    "api.scaleway.com",
    "api.infomaniak.com",
    "eu.api.ovh.com",
    "www.ovh.com",
    "api.agorapulse.com",
    "api.mailjet.com",
    "api2.frontapp.com",
    "app.frontapp.com",
    "yourcompany.api.frontapp.com",
    "api.lemlist.com",
    "atelieressai.algolia.net",
    "api.livestorm.co",
    "app.livestorm.co",
    "www.ankorstore.com",
    "app.asana.com",
    "api.clickup.com",
    "api.calendly.com",
    "auth.calendly.com",
    "api.todoist.com",
    "api.trello.com",
    "discord.com",
    "us6.api.mailchimp.com",
    "login.mailchimp.com",
    "api.webflow.com",
    "api.zoom.us",
    "zoom.us",
    "api.monday.com",
    "auth.monday.com",
    "api.typeform.com",
    "api.eu.typeform.com",
    "airtable.com",
    "api.airtable.com",
    "api.jotform.com",
    "exemple.api-us1.com",
    "quickbooks.api.intuit.com",
    "accounts.platform.intuit.com",
    "oauth.platform.intuit.com",
    "exemple.zendesk.com",
    "api.twilio.com",
    "messaging.twilio.com",
    "verify.twilio.com",
    "lookups.twilio.com",
    "connect.mailerlite.com",
    "boutique.example",
    "exemple.freshdesk.com",
    "acuityscheduling.com",
    "api.linear.app",
    "api.intercom.io",
    "api.eu.intercom.io",
    "api.sendgrid.com",
    "api.eu.sendgrid.com",
    "api.box.com",
    "api.mailgun.net",
    "api.eu.mailgun.net",
    "exemple-test.chargebee.com",
    "www.zohoapis.eu",
    "exemple.pipedrive.com",
    "a.klaviyo.com",
    "api.figma.com",
    "docs.getgrist.com",
    "eu.posthog.com",
    "api.hunter.io",
    "exemple.freshservice.com",
    "api.baserow.io",
    "api.tally.so",
    "api.fathom.ai",
    "exemple.bamboohr.com",
    "api-ssl.bitly.com",
    "api.attio.com",
    "api.pandadoc.com",
    "api.pandadoc.eu",
    "api.cal.com",
    "api.eu.surveymonkey.com",
    "atelier-essai.ilucca-test.net",
    "atelier-essai.ilucca-demo.net",
    "portail.example",
    "erp.example",
    "site.example",
    "api.close.com",
    "api.folk.app",
    "api.aircall.io",
    "dashboard.aircall.io",
    "api.crisp.chat",
    "exemple.nocrm.io",
    "login.salesforce.com",
    "test.salesforce.com",
    "exemple.my.salesforce.com",
    "exemple--essai.sandbox.my.salesforce.com",
    "api.gocardless.com",
    "api.mollie.com",
    "api.stancer.com",
    "connect.squareup.com",
    "connect.squareupsandbox.com",
    "api-m.paypal.com",
    "api-m.sandbox.paypal.com",
    "api.payplug.com",
    "api.chift.eu",
    "api.xero.com",
    "api.accounting.sage.com",
    "exemple.vosfactures.fr",
    "api.myunisoft.fr",
    "app.prodcomptable.myunisoft.fr",
    "api.fr.active.sage.com",
    "api.es.active.sage.com",
    "sbcauth.sage.fr",
    "api.atlassian.com",
    "api.bitbucket.org",
    "api.miro.com",
    "forms.kizeo.com",
    "api.yuman.io",
    "ws.synchroteam.com",
    "api.dashdoc.eu",
    "app.mapotempo.com",
    "api.eu.samsara.com",
    "moodle.example",
    "api.goshippo.com",
    "www.backmarket.fr",
    "api.lengow.io",
    "onlinetools.ups.com",
    "api.ebay.com",
    "apiz.ebay.com",
    "ws.colissimo.fr",
    "rest.smsmode.com",
    "apiv2.lagrowthmachine.com",
    "api.octopush.com",
    "api.batch.com",
    "api.systeme.io",
    "api-eu.customer.io",
    "exact",
    "suffixes",
    "track-eu.customer.io",
    "manager.hubrise.com",
    "api.hubrise.com",
    "api-preprod.innovorder.fr",
    "api.innovorder.fr",
    "auth.thefork.io",
    "api.thefork.io",
    "auth.lsk-demo.app",
    "auth.lsk-prod.app",
    "api.trial.lsk.lightspeed.app",
    "api.lsk.lightspeed.app",
    "ma-boutique.retail.lightspeed.app",
    "api.beds24.com",
    "api.hostaway.com",
    "open-api.guesty.com",
    "api.cloudbeds.com",
    "api.mews-demo.com",
    "api.mews.com",
    "exemple.workable.com",
    "api.recruitee.com",
    "api.hibob.com",
    "api.personio.de",
    "api.na.teamtailor.com",
    "api.teamtailor.com",
    "www.welcomekit.co",
    "api.dendreo.com",
    "www.wedof.fr",
    "ext.edusign.fr",
    "app.360learning.com",
    "api.smartsheet.com",
    "api.smartsheet.eu",
    "api.smartsheet.au",
    "gitlab.example",
    "account-d.docusign.com",
    "account.docusign.com",
    "api.alpha.universign.com",
    "api.docuseal.com",
    "api.docuseal.eu",
    "api.hellosign.com",
    "api.pdfmonkey.io",
    "api.universign.com",
    "demo.docusign.net",
    "goodflag.example",
    "essai.api.media.atlassian.com",
    "essai.bbuseruploads.s3.amazonaws.com",
];

/// Banc d'exécution : base, connecteurs installés (release), coffre-fort, faux fournisseur,
/// client sortant des essais, exécutant, source des jetons, client d'exécution.
pub struct World {
    pub bench: Bench,
    pub provider: Provider,
    pub secrets: SecretsClient,
    pub vault: SecretsStore,
    pub http: Arc<OutboundClient>,
    pub client: Arc<ConnectClient>,
    pub endpoints: Endpoints,
}

impl World {
    pub fn connections(&self) -> Connections {
        Connections::new(
            self.bench.store.clone(),
            self.vault.clone(),
            self.secrets.clone(),
            self.http.clone(),
            self.endpoints.clone(),
        )
    }

    /// Connexion par clé (Bearer…) de `user`, active (essai sur le faux fournisseur évité :
    /// activée directement par la session système), configuration `config`.
    pub async fn static_connection(
        &self,
        user: &ConnectStore,
        connector: &str,
        auth_mode: &str,
        credentials: StaticCredentials,
        config: Value,
    ) -> String {
        let created = self
            .connections()
            .create_with_credentials(
                user,
                ConnectionCreateParams {
                    tenant: TENANT.into(),
                    connector: connector.into(),
                    auth_mode: auth_mode.into(),
                    label: format!("{connector} d'essai"),
                    config: Some(lyxal_surreal::SurrealValue::into_value(config)),
                    ..Default::default()
                },
                credentials,
            )
            .await
            .expect("connexion par clé");
        self.bench
            .store
            .connection_activate(lyxal_connect::models::ConnectionActivateParams {
                connection: created.id.to_sql(),
                ..Default::default()
            })
            .await
            .expect("activation");
        created.id.to_sql()
    }

    /// Connexion sans identifiant (moyen `none` : administrations ouvertes du lot C2) de `user`,
    /// active (activée directement par la session système), configuration `config`.
    pub async fn open_connection(
        &self,
        user: &ConnectStore,
        connector: &str,
        config: Value,
    ) -> String {
        let created = user
            .connection_create(ConnectionCreateParams {
                tenant: TENANT.into(),
                connector: connector.into(),
                auth_mode: "none".into(),
                label: format!("{connector} d'essai"),
                config: Some(lyxal_surreal::SurrealValue::into_value(config)),
                ..Default::default()
            })
            .await
            .expect("connexion sans identifiant");
        self.bench
            .store
            .connection_activate(lyxal_connect::models::ConnectionActivateParams {
                connection: created.id.to_sql(),
                ..Default::default()
            })
            .await
            .expect("activation");
        created.id.to_sql()
    }

    /// Connexion OAuth active de Marie (portées `scopes`), jeton d'accès `token` rangé en
    /// `managed_token` (échéance dans une heure).
    pub async fn oauth_connection(
        &self,
        key: &str,
        connector: &str,
        scopes: &[&str],
        token: &str,
    ) -> String {
        self.oauth_connection_at(key, connector, scopes, token, &json!({}))
            .await
    }

    /// Connexion OAuth active de Marie, valeurs des étiquettes d'adresse `address` (adresse de
    /// base à étiquettes : compte Lucca, boutique Shopify).
    pub async fn oauth_connection_at(
        &self,
        key: &str,
        connector: &str,
        scopes: &[&str],
        token: &str,
        address: &Value,
    ) -> String {
        let path = format!("connect/connections/{key}/credentials");
        run(
            &self.bench.client,
            &format!(
                "CREATE connect_connection:{key} CONTENT {{ tenant: {TENANT}, connector: '{connector}', major: 0, auth_mode: 'oauth2_code', owner: auth_identity:marie, visibility: 'organization', label: '{connector}', scopes: {scopes}, address: {address}, account_id: 'compte-{key}', account_label: 'marie@dupont.test', secret_path: '{path}', state: 'active', created_by: 'system' }};",
                scopes = serde_json::to_string(scopes).expect("portées"),
            ),
        )
        .await;
        self.secrets
            .create_managed_token(Some(TENANT.into()), path.clone(), None)
            .await
            .expect("fiche des jetons");
        let expires = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("horloge")
            .as_secs()
            + 3600;
        self.secrets
            .write_managed_token(
                Some(TENANT.into()),
                path,
                SecretBytes::new(
                    json!({ "access_token": token, "refresh_token": "renouvellement-essai", "expires_at": expires })
                        .to_string()
                        .into_bytes(),
                )
                .expect("valeur"),
            )
            .await
            .expect("jetons");
        format!("connect_connection:{key}")
    }
}

/// Banc embarqué avec les connecteurs `connectors` installés.
pub async fn world(connectors: &[EmbeddedPackage]) -> World {
    world_on(bench().await, connectors).await
}

/// Banc `bench` (base embarquée ou serveur) avec les connecteurs `connectors` installés.
pub async fn world_on(bench: Bench, connectors: &[EmbeddedPackage]) -> World {
    world_at(bench, connectors, false).await
}

/// Banc embarqué dont les points de jeton, de révocation et de connexion gardent leur hôte
/// déclaré (`Endpoints::named`) : le faux fournisseur reçoit l'hôte appelé.
pub async fn world_named(connectors: &[EmbeddedPackage]) -> World {
    world_at(bench().await, connectors, true).await
}

/// En-tête `connector.json` du connecteur `id`.
fn declared_header(id: &str) -> Value {
    let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("connectors")
        .join(id)
        .join("connector.json");
    serde_json::from_str(&std::fs::read_to_string(path).expect("connector.json")).expect("JSON")
}

/// Adresse d'une connexion écrite directement en base : valeurs `given`, et valeur par défaut des
/// choix fermés d'hôtes que le connecteur `id` déclare (ce que garde `fn::connect_address_check`).
fn default_address(id: &str, given: &Value) -> Value {
    let mut address = given.as_object().cloned().unwrap_or_default();
    let header = declared_header(id);
    for (name, label) in header["address_labels"].as_object().into_iter().flatten() {
        if label.get("hosts").is_some() && !address.contains_key(name) {
            if let Some(value) = label.get("default") {
                address.insert(name.clone(), value.clone());
            }
        }
    }
    Value::Object(address)
}

async fn world_at(bench: Bench, connectors: &[EmbeddedPackage], named: bool) -> World {
    let installer = DefinitionInstaller::new(bench.client.clone());
    for connector in connectors {
        installer
            .install_release(connector)
            .await
            .unwrap_or_else(|error| panic!("{} : {error}", connector.id));
    }
    let master = MasterKeys::from_keys(
        ResolvedKey::new(
            KeyId::parse("vault-1").expect("identifiant"),
            Arc::new(EncryptionKey::generate().expect("clé")),
        ),
        None,
    )
    .expect("trousseau maître");
    let vault = SecretsStore::new(bench.client.clone());
    let secrets = SecretsClient::new(vault.clone(), Some(master), "lyxal_connect");
    let provider = Provider::start().await;
    let mut resolver = StaticResolver::new();
    for host in HOSTS {
        resolver = resolver.with(host, provider.address);
    }
    if named {
        for connector in connectors {
            for host in declared_header(connector.id)["hosts"]["exact"]
                .as_array()
                .into_iter()
                .flatten()
            {
                resolver = resolver.with(host.as_str().expect("hôte"), provider.address);
            }
        }
    }
    // Adresse privée : refusée par le contrôle des adresses résolues
    resolver = resolver.with(
        "interne.exemple.test",
        "10.0.0.5:443".parse().expect("adresse"),
    );
    let settings = HttpSettings {
        retry: RetryPolicy {
            attempts: 3,
            base_delay: Duration::from_millis(10),
            max_delay: Duration::from_millis(40),
            max_retry_after: Duration::from_secs(1),
        },
        ..HttpSettings::default()
    };
    let http = Arc::new(
        OutboundClient::for_local_tests("lyxal-connect", settings, resolver).expect("client"),
    );
    let endpoints = if named {
        Endpoints::named()
    } else {
        Endpoints::local(provider.base.clone())
    };
    let tokens = TokenSource::new(
        bench.store.clone(),
        secrets.clone(),
        http.clone(),
        endpoints.clone(),
        "n1",
        TokenSettings {
            wait: Duration::from_secs(5),
            poll: Duration::from_millis(20),
            ..TokenSettings::default()
        },
    );
    let key = RunnerKey::generate().expect("clé");
    ConnectorRunner::install_access(&bench.client, &key)
        .await
        .expect("accès de l'exécutant");
    let runner = ConnectorRunner::connect(&bench.client, key, Duration::from_secs(2))
        .await
        .expect("exécutant");
    let client = Arc::new(ConnectClient::new(
        ClientParts {
            system: bench.store.clone(),
            system_client: bench.client.clone(),
            tokens,
            secrets: secrets.clone(),
            http: http.clone(),
            endpoints: endpoints.clone(),
        },
        Arc::new(runner),
    ));
    World {
        bench,
        provider,
        secrets,
        vault,
        http,
        client,
        endpoints,
    }
}

/// Session de Marie : crée, gère et utilise les connexions de l'organisation alpha.
pub async fn marie(world: &World) -> ConnectStore {
    ConnectStore::new(
        person(
            &world.bench.client,
            "marie",
            &[
                "connect.catalog.read",
                "connect.connection.read",
                "connect.connection.create",
                "connect.connection.use",
                "connect.connection.manage",
            ],
        )
        .await,
    )
}

pub fn secret(text: &str) -> SecretString {
    SecretString::new(text.to_string()).expect("secret")
}

pub fn request(connection: &str, operation: &str, input: Value) -> ExecuteRequest {
    ExecuteRequest {
        tenant: TENANT.into(),
        connection: connection.into(),
        operation: operation.into(),
        input,
        ..Default::default()
    }
}

#[tokio::test]
async fn a_key_connection_is_tested_activated_and_called() {
    let world = world(&[TEST_ECHO]).await;
    let user = marie(&world).await;
    let created = world
        .connections()
        .create_with_credentials(
            &user,
            ConnectionCreateParams {
                tenant: TENANT.into(),
                connector: "test_echo".into(),
                auth_mode: "bearer".into(),
                label: "Écho".into(),
                ..Default::default()
            },
            StaticCredentials::Bearer(secret("jeton-echo")),
        )
        .await
        .expect("connexion");
    assert_eq!(created.state, ConnectionState::Pending);
    let id = created.id.to_sql();

    // Essai en échec : noté, la connexion reste en attente
    world
        .provider
        .reply("/v1/ping", Reply::json(401, json!({})));
    let failed = world.client.test(&user, &id, None).await.expect("essai");
    assert!(!failed.ok);
    assert_eq!(failed.code.as_deref(), Some("CONNECT_REMOTE_AUTH_FAILED"));
    assert_eq!(failed.connection.state, ConnectionState::Pending);
    assert_eq!(failed.connection.last_test_ok, Some(false));

    // Essai réussi : connexion active ; le secret n'a été vu que par le transport
    world
        .provider
        .reply("/v1/ping", Reply::json(200, json!({ "account": "a-1" })));
    let passed = world.client.test(&user, &id, None).await.expect("essai");
    assert!(passed.ok, "{passed:?}");
    assert_eq!(passed.connection.state, ConnectionState::Active);
    let seen = world.provider.received("/v1/ping");
    assert_eq!(seen.len(), 2);
    assert_eq!(seen[1].header("authorization"), Some("Bearer jeton-echo"));
    assert_eq!(seen[1].header("user-agent"), Some("lyxal-connect"));

    // Appel : sortie, version et empreintes du code du connecteur, durées
    world
        .provider
        .reply("/v1/ping", Reply::json(200, json!({ "account": "a-1" })));
    let output = world
        .client
        .execute(&user, request(&id, "test_echo@0/ping", json!({})))
        .await
        .expect("appel");
    let fingerprint = crate::support::echo_fingerprint();
    assert_eq!(output.output, json!({ "pong": true, "account": "a-1" }));
    assert_eq!(output.status, 200);
    assert_eq!(output.operation, "test_echo@0/ping");
    assert_eq!(output.definition.id, "test_echo");
    assert_eq!(output.definition.version, "0.1.0");
    assert_eq!(
        output.definition.request_fingerprint.as_deref(),
        Some(fingerprint.as_str())
    );
    assert_eq!(
        output.definition.response_fingerprint.as_deref(),
        Some(fingerprint.as_str())
    );
    assert!(output.timings.round_trips >= 4, "{:?}", output.timings);

    // Une organisation qui n'a pas de droit d'usage : refus de la préparation, rien n'est envoyé
    let reader =
        ConnectStore::new(person(&world.bench.client, "lecteur", &["connect.catalog.read"]).await);
    let before = world.provider.all().len();
    let refused = world
        .client
        .execute(&reader, request(&id, "test_echo@0/ping", json!({})))
        .await
        .expect_err("refus");
    assert!(!refused.remote);
    assert_eq!(world.provider.all().len(), before);
}

#[tokio::test]
async fn pages_follow_next_up_to_the_ceiling() {
    let world = world(&[TEST_ECHO]).await;
    let user = marie(&world).await;
    let id = world
        .static_connection(
            &user,
            "test_echo",
            "bearer",
            StaticCredentials::Bearer(secret("j")),
            json!({}),
        )
        .await;
    for (items, cursor) in [
        (json!([1, 2]), "c2"),
        (json!([3]), "c3"),
        (json!([4]), "c4"),
    ] {
        world.provider.reply(
            "/v1/items",
            Reply::json(200, json!({ "items": items, "next_cursor": cursor })),
        );
    }
    let mut call = request(&id, "test_echo@0/items_list", json!({ "limit": 2 }));
    call.max_pages = Some(2);
    let output = world.client.execute(&user, call).await.expect("pages");
    assert_eq!(
        output.pages,
        vec![json!({ "items": [1, 2] }), json!({ "items": [3] })]
    );
    assert_eq!(
        output.output,
        json!([{ "items": [1, 2] }, { "items": [3] }])
    );
    assert_eq!(output.next, Some(json!({ "cursor": "c3" })));
    let seen = world.provider.received("/v1/items");
    let mut query = seen[1].query.clone();
    query.sort();
    assert_eq!(
        query,
        vec![
            ("cursor".to_string(), "c2".to_string()),
            ("limit".to_string(), "2".to_string())
        ]
    );

    // Reprise à la page rendue
    let mut resumed = request(&id, "test_echo@0/items_list", json!({ "limit": 2 }));
    resumed.page = output.next.clone();
    let last = world
        .client
        .execute(&user, resumed)
        .await
        .expect("page suivante");
    assert_eq!(last.output, json!({ "items": [4] }));
    assert_eq!(last.next, Some(json!({ "cursor": "c4" })));
}

/// Page suivante posée dans le corps JSON (numéro, rang rendu par le service) et curseur à deux
/// paramètres (lot F8) : suite jusqu'à la fin ou au plafond, et erreur quand elle n'avance pas.
#[tokio::test]
async fn pages_placed_in_the_body_or_tied_advance_or_fail() {
    let world = world(&[TEST_ECHO]).await;
    let user = marie(&world).await;
    let id = world
        .static_connection(
            &user,
            "test_echo",
            "bearer",
            StaticCredentials::Bearer(secret("j")),
            json!({}),
        )
        .await;
    let call = |operation: &str, input: Value| {
        let mut call = request(&id, &format!("test_echo@0/{operation}"), input);
        call.max_pages = Some(5);
        call
    };

    // Numéro de page dans le corps, jusqu'au total
    for notes in [json!([1, 2]), json!([3, 4]), json!([5])] {
        world.provider.reply(
            "/v1/notes/search",
            Reply::json(200, json!({ "notes": notes, "total": 5 })),
        );
    }
    let listed = world
        .client
        .execute(&user, call("notes_search", json!({ "text": "a" })))
        .await
        .expect("notes");
    assert_eq!(
        listed.output,
        json!([{ "notes": [1, 2] }, { "notes": [3, 4] }, { "notes": [5] }])
    );
    assert_eq!(listed.next, None);
    let seen = world.provider.received("/v1/notes/search");
    assert_eq!(seen[0].json(), json!({ "text": "a", "pageSize": 2 }));
    assert_eq!(
        seen[2].json(),
        json!({ "text": "a", "pageSize": 2, "pageNumber": 3 })
    );

    // Service qui ignore le numéro demandé : arrêt à la deuxième page, pas au plafond
    for _ in 0..5 {
        world.provider.reply(
            "/v1/notes/search",
            Reply::json(200, json!({ "notes": [1, 2], "total": 500 })),
        );
    }
    let stuck = world
        .client
        .execute(&user, call("notes_search", json!({})))
        .await
        .expect_err("la page n'avance pas");
    assert_eq!(stuck.code(), "CONNECT_RESPONSE_INVALID");
    assert!(!stuck.outcome_unknown);
    assert_eq!(world.provider.received("/v1/notes/search").len(), 5);

    // Rang rendu par le service, écrit en nombre ; puis un rang qui n'avance pas
    for (traces, next) in [(json!(["a"]), 1), (json!(["b"]), 2), (json!(["c"]), 2)] {
        world.provider.reply(
            "/v1/traces/search",
            Reply::json(
                200,
                json!({ "traces": traces, "hasMore": true, "nextOffset": next }),
            ),
        );
    }
    let stuck = world
        .client
        .execute(&user, call("traces_search", json!({})))
        .await
        .expect_err("le rang n'avance pas");
    assert_eq!(stuck.code(), "CONNECT_RESPONSE_INVALID");
    let seen = world.provider.received("/v1/traces/search");
    assert_eq!(seen.len(), 3);
    assert_eq!(seen[0].json(), json!({}));
    assert_eq!(seen[2].json(), json!({ "offset": 2 }));

    // Curseur et départage : même date, autre identifiant ; page vide : fin
    let comment = |id: &str| json!({ "id": id, "date": "1700000000000" });
    for comments in [
        json!([comment("c1"), comment("c2")]),
        json!([comment("c3")]),
        json!([]),
    ] {
        world.provider.reply(
            "/v1/comments",
            Reply::json(200, json!({ "comments": comments })),
        );
    }
    let listed = world
        .client
        .execute(&user, call("comments_list", json!({})))
        .await
        .expect("commentaires");
    assert_eq!(listed.pages.len(), 3);
    assert_eq!(listed.next, None);
    let mut query = world.provider.received("/v1/comments")[2].query.clone();
    query.sort();
    assert_eq!(
        query,
        vec![
            ("start".to_string(), "1700000000000".to_string()),
            ("start_id".to_string(), "c3".to_string())
        ]
    );
    // Même page rendue deux fois
    for _ in 0..3 {
        world.provider.reply(
            "/v1/comments",
            Reply::json(200, json!({ "comments": [comment("c1")] })),
        );
    }
    let stuck = world
        .client
        .execute(&user, call("comments_list", json!({})))
        .await
        .expect_err("la page n'avance pas");
    assert_eq!(stuck.code(), "CONNECT_RESPONSE_INVALID");
    assert_eq!(world.provider.received("/v1/comments").len(), 5);
}

#[tokio::test]
async fn relative_next_addresses_stay_on_the_base_host() {
    let world = world(&[TEST_OPENAPI]).await;
    let user = marie(&world).await;
    let id = world
        .static_connection(
            &user,
            "test_openapi",
            "bearer",
            StaticCredentials::Bearer(secret("j")),
            json!({}),
        )
        .await;
    let page = |ids: &[&str], next: Option<&str>| {
        Reply::json(
            200,
            json!({ "resources": ids.iter().map(|id| json!({ "id": id })).collect::<Vec<_>>(),
                    "pagination": { "next_uri": next } }),
        )
    };
    // Chemin absolu rendu par le fournisseur : demandé sur l'hôte de l'adresse de base, avec
    // ses paramètres, jusqu'à la page sans suite
    world.provider.reply(
        "/v1/transfers",
        page(&["tr_1"], Some("/v1/transfers?after=tr_1&limit=1")),
    );
    world.provider.reply(
        "/v1/transfers",
        page(&["tr_2"], Some("/v1/transfers?after=tr_2&limit=1")),
    );
    world.provider.reply("/v1/transfers", page(&["tr_3"], None));
    let mut call = request(&id, "test_openapi@0/transfer_list", json!({ "limit": 1 }));
    call.max_pages = Some(5);
    let listed = world.client.execute(&user, call).await.expect("pages");
    assert_eq!(
        listed.output,
        json!([
            { "transfers": [{ "id": "tr_1" }] },
            { "transfers": [{ "id": "tr_2" }] },
            { "transfers": [{ "id": "tr_3" }] }
        ])
    );
    assert_eq!(listed.next, None);
    let seen = world.provider.received("/v1/transfers");
    assert_eq!(seen.len(), 3);
    assert_eq!(seen[0].query, vec![("limit".to_string(), "1".to_string())]);
    assert_eq!(
        seen[2].query,
        vec![
            ("after".to_string(), "tr_2".to_string()),
            ("limit".to_string(), "1".to_string())
        ]
    );
    assert_eq!(seen[2].header("authorization"), Some("Bearer j"));

    // Une suite égale à l'adresse de la page lue n'est pas suivie
    world.provider.reply(
        "/v1/transfers",
        page(&["tr_1"], Some("/v1/transfers?after=tr_1")),
    );
    world.provider.reply(
        "/v1/transfers",
        page(&["tr_2"], Some("/v1/transfers?after=tr_1")),
    );
    let mut call = request(&id, "test_openapi@0/transfer_list", json!({}));
    call.max_pages = Some(5);
    let looped = world.client.execute(&user, call).await.expect("pages");
    assert_eq!(looped.next, None);
    assert_eq!(world.provider.received("/v1/transfers").len(), 5);

    // Un « chemin » qui désigne un hôte (« //… », barre oblique inversée) : refusé, rien n'est envoyé
    for vol in ["//ailleurs.test/vol", "/\\ailleurs.test/vol"] {
        world
            .provider
            .reply("/v1/transfers", page(&["tr_1"], Some(vol)));
        let before = world.provider.received("/v1/transfers").len();
        let mut call = request(&id, "test_openapi@0/transfer_list", json!({}));
        call.max_pages = Some(5);
        let refused = world
            .client
            .execute(&user, call)
            .await
            .expect_err("adresse hors de l'hôte");
        assert_eq!(refused.code(), "CONNECT_REQUEST_INVALID", "{vol}");
        assert_eq!(world.provider.received("/v1/transfers").len(), before + 1);
    }
}

#[tokio::test]
async fn declared_operations_follow_links_continuations_json_headers_forms_and_binary_bodies() {
    let world = world(&[TEST_ECHO]).await;
    let user = marie(&world).await;
    let id = world
        .static_connection(
            &user,
            "test_echo",
            "bearer",
            StaticCredentials::Bearer(secret("j")),
            json!({}),
        )
        .await;

    // Page suivante par l'en-tête Link (adresse complète, hôte déclaré contrôlé)
    world.provider.reply(
        "/v1/pages",
        Reply::json(200, json!({ "pages": [1] })).header(
            "link",
            "<https://echo.lyxal.test/v1/pages?page=2>; rel=\"next\"",
        ),
    );
    world
        .provider
        .reply("/v1/pages", Reply::json(200, json!({ "pages": [2] })));
    let mut call = request(&id, "test_echo@0/pages_list", json!({}));
    call.max_pages = Some(5);
    let pages = world.client.execute(&user, call).await.expect("pages");
    assert_eq!(pages.output, json!([{ "pages": [1] }, { "pages": [2] }]));
    let seen = world.provider.received("/v1/pages");
    assert_eq!(seen[1].query, vec![("page".to_string(), "2".to_string())]);
    assert_eq!(seen[1].header("authorization"), Some("Bearer j"));
    // Adresse suivante d'un autre hôte : refusée, rien n'est envoyé
    world.provider.reply(
        "/v1/pages",
        Reply::json(200, json!({ "pages": [3] }))
            .header("link", "<https://ailleurs.test/vol>; rel=\"next\""),
    );
    let mut call = request(&id, "test_echo@0/pages_list", json!({}));
    call.max_pages = Some(5);
    let refused = world
        .client
        .execute(&user, call)
        .await
        .expect_err("hôte non déclaré");
    assert_eq!(refused.code(), "CONNECT_DESTINATION_FORBIDDEN");

    // Suite par une autre opération (continue_operation), entrées = curseur rendu
    world.provider.reply(
        "/v1/folders/list",
        Reply::json(
            200,
            json!({ "entries": ["a"], "cursor": "k1", "has_more": true }),
        ),
    );
    world.provider.reply(
        "/v1/folders/list/continue",
        Reply::json(
            200,
            json!({ "entries": ["b"], "cursor": "k2", "has_more": false }),
        ),
    );
    let mut call = request(
        &id,
        "test_echo@0/folder_list",
        json!({ "path": "/Chantiers" }),
    );
    call.max_pages = Some(5);
    let folder = world.client.execute(&user, call).await.expect("dossier");
    assert_eq!(
        folder.output,
        json!([{ "entries": ["a"] }, { "entries": ["b"] }])
    );
    assert_eq!(folder.next, None);
    assert_eq!(
        world.provider.received("/v1/folders/list")[0].json(),
        json!({ "path": "/Chantiers" })
    );
    assert_eq!(
        world.provider.received("/v1/folders/list/continue")[0].json(),
        json!({ "cursor": "k1" })
    );

    // En-tête JSON sérialisé par Rust (ASCII) ; sortie binaire en Base64
    world.provider.reply(
        "/v1/archives/a-1",
        Reply::json(200, Value::Null)
            .header("content-type", "application/octet-stream")
            .header("x-taille", "3"),
    );
    let archive = world
        .client
        .execute(
            &user,
            request(
                &id,
                "test_echo@0/archive_get",
                json!({ "id": "a-1", "path": "/Devis été.pdf" }),
            ),
        )
        .await
        .expect("archive");
    assert_eq!(archive.output, Value::Null);
    let seen = world.provider.received("/v1/archives/a-1");
    assert_eq!(
        seen[0].header("x-echo-arg"),
        Some(r#"{"mode":"raw","path":"/Devis \u00e9t\u00e9.pdf"}"#)
    );
    world.provider.reply(
        "/v1/archives/a-2",
        Reply {
            body: "%PDF".into(),
            ..Reply::json(200, Value::Null).header("content-type", "application/pdf")
        },
    );
    let pdf = world
        .client
        .execute(
            &user,
            request(
                &id,
                "test_echo@0/archive_get",
                json!({ "id": "a-2", "path": "/x" }),
            ),
        )
        .await
        .expect("archive binaire");
    assert_eq!(
        pdf.output,
        json!({ "size": 4, "content_type": "application/pdf", "content_base64": "JVBERg==" })
    );

    // Formulaire en plusieurs parties (multipart_form_data) ; erreur lue au pointeur déclaré
    world
        .provider
        .reply("/v1/files", Reply::json(201, json!({ "id": "f-1" })));
    let uploaded = world
        .client
        .execute(
            &user,
            request(
                &id,
                "test_echo@0/file_upload",
                json!({ "purpose": "devis", "filename": "devis.pdf", "content_type": "application/pdf", "content_base64": "JVBERg==" }),
            ),
        )
        .await
        .expect("téléversement");
    assert_eq!(uploaded.output, json!({ "id": "f-1" }));
    let seen = world.provider.received("/v1/files");
    let content_type = seen[0].header("content-type").expect("type").to_string();
    assert!(content_type.starts_with("multipart/form-data; boundary=lyxal_"));
    let body = String::from_utf8_lossy(&seen[0].body).to_string();
    assert!(body.contains("name=\"purpose\"\r\n\r\ndevis\r\n"), "{body}");
    assert!(
        body.contains("filename=\"devis.pdf\"\r\nContent-Type: application/pdf\r\n\r\n%PDF\r\n")
    );
    world.provider.reply(
        "/v1/files",
        Reply::json(422, json!({ "error": { "code": "too_big" } })),
    );
    let refused = world
        .client
        .execute(
            &user,
            request(
                &id,
                "test_echo@0/file_upload",
                json!({ "purpose": "devis", "filename": "devis.pdf", "content_type": "application/pdf", "content_base64": "JVBERg==" }),
            ),
        )
        .await
        .expect_err("refus");
    assert_eq!(refused.code(), "CONNECT_REMOTE_REJECTED");
    assert_eq!(refused.details["provider_code"], "too_big");
}

/// Réponse en plusieurs parties (`output.format: "multipart"`) : document et fichiers par nom,
/// secret retiré du document, code d'un refus lu dans la même forme ; réponse tronquée d'une
/// écriture : issue inconnue, jamais rejouée.
#[tokio::test]
async fn an_answer_in_several_parts_is_read_by_part() {
    let world = world(&[TEST_ECHO]).await;
    let user = marie(&world).await;
    let id = world
        .static_connection(
            &user,
            "test_echo",
            "bearer",
            StaticCredentials::Bearer(secret("j")),
            json!({}),
        )
        .await;
    let parts = |infos: Value, file: &str, files: usize| {
        let mut body = format!(
            "--uuid:Ab-1\r\nContent-Type: application/json;charset=UTF-8\r\nContent-ID: <infos>\r\n\r\n{infos}\r\n"
        );
        for rank in 0..files {
            body.push_str(&format!("--uuid:Ab-1\r\nContent-Type: application/pdf\r\nContent-Transfer-Encoding: binary\r\nContent-ID: <file{rank}>\r\n\r\n{file}\r\n"));
        }
        body.push_str("--uuid:Ab-1--");
        body
    };
    let send = |status: u16, body: String| {
        let (world, user, id) = (&world, &user, &id);
        async move {
            world.provider.reply(
                "/v1/labels",
                Reply {
                    body,
                    ..Reply::json(status, Value::Null)
                        .header("content-type", "multipart/mixed; boundary=\"uuid:Ab-1\"")
                },
            );
            world
                .client
                .execute(
                    user,
                    request(id, "test_echo@0/label_create", json!({ "weight": 800 })),
                )
                .await
        }
    };
    let made = send(
        201,
        parts(json!({ "number": "8R1", "session_key": "x" }), "%PDF", 1),
    )
    .await
    .expect("étiquette");
    assert_eq!(
        made.output,
        json!({ "infos": { "number": "8R1" }, "file0": { "size": 4, "content_type": "application/pdf", "content_base64": "JVBERg==" } })
    );
    let refused = send(
        400,
        parts(json!({ "messages": [{ "id": "30000" }] }), "", 0),
    )
    .await
    .expect_err("refus");
    assert_eq!(refused.code(), "CONNECT_REMOTE_REJECTED");
    assert_eq!(refused.details["provider_code"], "30000");
    let cut = parts(json!({ "number": "8R2" }), "%PDF", 1);
    let cut = send(200, cut[..cut.len() - 2].to_string())
        .await
        .expect_err("réponse tronquée");
    assert_eq!(cut.code(), "CONNECT_RESPONSE_INVALID");
    assert!(cut.outcome_unknown);
    assert_eq!(world.provider.received("/v1/labels").len(), 3);
    // Trois fichiers à la limite de taille (4 Mio une fois en Base64)
    let started = std::time::Instant::now();
    let full = send(
        200,
        parts(json!({ "number": "8R3" }), &"x".repeat(1024 * 1024 - 1), 3),
    )
    .await
    .expect("trois fichiers");
    println!("trois fichiers à la limite : {:?}", started.elapsed());
    assert_eq!(full.output["file2"]["size"], 1024 * 1024 - 1);
}

#[tokio::test]
async fn declared_secrets_are_removed_before_any_function() {
    let world = world(&[TEST_ECHO]).await;
    let user = marie(&world).await;
    let id = world
        .static_connection(
            &user,
            "test_echo",
            "bearer",
            StaticCredentials::Bearer(secret("j")),
            json!({}),
        )
        .await;

    // Opération déclarée et sa suite par une autre opération : retrait à toute profondeur, à
    // chaque page
    world.provider.reply(
        "/v1/folders/list",
        Reply::json(
            200,
            json!({ "entries": [{ "id": 1, "download_token": "jeton-exemple", "sub": [{ "id": 2, "download_token": "jeton-exemple" }] }], "cursor": "k1", "has_more": true }),
        ),
    );
    world.provider.reply(
        "/v1/folders/list/continue",
        Reply::json(
            200,
            json!({ "entries": [{ "id": 3, "download_token": "jeton-exemple" }], "cursor": "k2", "has_more": false }),
        ),
    );
    let mut call = request(&id, "test_echo@0/folder_list", json!({ "path": "/" }));
    call.max_pages = Some(5);
    let folder = world.client.execute(&user, call).await.expect("dossier");
    assert_eq!(
        folder.output,
        json!([{ "entries": [{ "id": 1, "sub": [{ "id": 2 }] }] }, { "entries": [{ "id": 3 }] }])
    );

    // Fonctions propres : le retrait précède la fonction de réponse (nom et pointeur)
    world.provider.reply(
        "/v1/lists/commandes/changes",
        Reply::json(
            200,
            json!({ "changes": [{ "id": "a", "access_code": "jeton-exemple", "links": { "download": "jeton-exemple", "self": "s" } }], "cursor": "c1" }),
        ),
    );
    let changes = world
        .client
        .execute(
            &user,
            request(
                &id,
                "test_echo@0/changes_list",
                json!({ "list": "commandes" }),
            ),
        )
        .await
        .expect("changements");
    assert_eq!(
        changes.output["items"][0]["data"],
        json!({ "id": "a", "links": { "self": "s" } })
    );

    // Corps qui n'est pas du JSON : jamais remis quand l'opération retire des secrets
    let page = |status: u16, kind: &str| {
        let mut reply = Reply::json(status, Value::Null).header("content-type", kind);
        reply.body = "{\"download_token\": \"jeton-exemple\"".into();
        reply
    };
    for kind in ["text/html", "application/json", "application/octet-stream"] {
        for (status, code) in [
            (200, "CONNECT_RESPONSE_INVALID"),
            (404, "CONNECT_REMOTE_REJECTED"),
        ] {
            world.provider.reply("/v1/folders/list", page(status, kind));
            let refused = world
                .client
                .execute(
                    &user,
                    request(&id, "test_echo@0/folder_list", json!({ "path": "/" })),
                )
                .await
                .expect_err("corps illisible");
            assert_eq!(refused.code(), code, "{kind} {status}");
            assert!(!format!("{refused:?} {refused}").contains("jeton-exemple"));
        }
    }
}

#[tokio::test]
async fn idempotent_writes_are_retried_with_the_same_key_and_plain_writes_never() {
    let world = world(&[TEST_ECHO, HTTP]).await;
    let user = marie(&world).await;
    let echo = world
        .static_connection(
            &user,
            "test_echo",
            "bearer",
            StaticCredentials::Bearer(secret("j")),
            json!({}),
        )
        .await;
    // Écriture idempotente : 503 puis 201, même clé d'idempotence à chaque essai
    world
        .provider
        .reply("/v1/channels/general/messages", Reply::json(503, json!({})));
    world.provider.reply(
        "/v1/channels/general/messages",
        Reply::json(201, json!({ "id": "m-1" })),
    );
    let mut call = request(
        &echo,
        "test_echo@0/message_send",
        json!({ "channel": "general", "text": "Bonjour" }),
    );
    call.idempotency_key = Some("commande-42-envoi".into());
    let sent = world
        .client
        .execute(&user, call)
        .await
        .expect("écriture idempotente");
    assert_eq!(sent.output, json!({ "id": "m-1", "channel": "general" }));
    let seen = world.provider.received("/v1/channels/general/messages");
    assert_eq!(seen.len(), 2);
    assert!(seen
        .iter()
        .all(|s| s.header("idempotency-key") == Some("commande-42-envoi")));
    assert_eq!(
        seen[0].json(),
        json!({ "text": "Bonjour", "priority": "normal" })
    );

    // Clé tirée par Rust quand l'appelant n'en donne pas (la même à chaque essai)
    world
        .provider
        .reply("/v1/channels/general/messages", Reply::json(503, json!({})));
    world.provider.reply(
        "/v1/channels/general/messages",
        Reply::json(201, json!({ "id": "m-2" })),
    );
    world
        .client
        .execute(
            &user,
            request(
                &echo,
                "test_echo@0/message_send",
                json!({ "channel": "general", "text": "x" }),
            ),
        )
        .await
        .expect("clé tirée");
    let seen = world.provider.received("/v1/channels/general/messages");
    let drawn = seen[2].header("idempotency-key").expect("clé").to_string();
    assert!(drawn.len() >= 32 && drawn != "commande-42-envoi");
    assert_eq!(seen[3].header("idempotency-key"), Some(drawn.as_str()));

    // Écriture sans clé d'idempotence (HTTP générique) : 503 → issue inconnue, jamais rejouée
    run(
        &world.bench.client,
        "UPSERT connect_settings:installation MERGE { http_allowed_hosts: { exact: ['api.crm.exemple.test'], suffixes: [] } };",
    )
    .await;
    let crm = world
        .static_connection(
            &user,
            "http",
            "api_key_header",
            StaticCredentials::ApiKey(secret("cle-crm")),
            json!({ "base_url": "https://api.crm.exemple.test/v2" }),
        )
        .await;
    world.provider.reply(
        "/v2/commandes",
        Reply::json(503, json!({ "erreur": "panne" })),
    );
    let unknown = world
        .client
        .execute(
            &user,
            request(
                &crm,
                "http@0/request",
                json!({ "method": "POST", "path": "commandes", "body": { "quantite": 3 } }),
            ),
        )
        .await
        .expect_err("issue inconnue");
    assert_eq!(unknown.code(), "CONNECT_REMOTE_UNAVAILABLE");
    assert!(unknown.outcome_unknown && !unknown.is_retryable());
    assert_eq!(
        unknown.definition.as_ref().map(|d| d.id.as_str()),
        Some("http")
    );
    let seen = world.provider.received("/v2/commandes");
    assert_eq!(seen.len(), 1);
    assert_eq!(seen[0].header("x-api-key"), Some("cle-crm"));
    assert_eq!(seen[0].json(), json!({ "quantite": 3 }));
}

#[tokio::test]
async fn a_rate_limit_read_by_the_connector_is_retried_for_a_read_only() {
    let world = world(&[SLACK]).await;
    let user = marie(&world).await;
    let id = world
        .static_connection(
            &user,
            "slack",
            "bearer",
            StaticCredentials::Bearer(secret("jeton-robot")),
            json!({}),
        )
        .await;
    // Lecture : débit rendu en HTTP 200 par Slack, lu par le style d'erreur slack_ok, repris
    world.provider.reply(
        "/api/conversations.list",
        Reply::json(200, json!({ "ok": false, "error": "ratelimited" })).header("retry-after", "0"),
    );
    world.provider.reply(
        "/api/conversations.list",
        Reply::json(
            200,
            json!({ "ok": true, "channels": [{ "id": "C1", "name": "chantier" }] }),
        ),
    );
    let listed = world
        .client
        .execute(&user, request(&id, "slack@0/conversations_list", json!({})))
        .await
        .expect("reprise");
    assert_eq!(
        listed.output,
        json!({ "channels": [{ "id": "C1", "name": "chantier" }] })
    );
    assert_eq!(world.provider.received("/api/conversations.list").len(), 2);

    // Écriture sans clé d'idempotence : jamais reprise sur un débit rendu par le connecteur
    world.provider.reply(
        "/api/chat.postMessage",
        Reply::json(200, json!({ "ok": false, "error": "ratelimited" })).header("retry-after", "0"),
    );
    let limited = world
        .client
        .execute(
            &user,
            request(
                &id,
                "slack@0/chat_post_message",
                json!({ "channel": "C1", "text": "x" }),
            ),
        )
        .await
        .expect_err("débit");
    assert_eq!(limited.code(), "CONNECT_REMOTE_RATE_LIMITED");
    assert!(limited.is_retryable() && !limited.outcome_unknown);
    assert_eq!(limited.details["provider_code"], "ratelimited");
    assert_eq!(world.provider.received("/api/chat.postMessage").len(), 1);
}

#[tokio::test]
async fn a_refused_token_is_refreshed_once_then_the_call_replayed() {
    let world = world(&[GOOGLE]).await;
    let user = marie(&world).await;
    let app = world
        .bench
        .store
        .app_create(AppCreateParams {
            connector: "google".into(),
            label: "Lyxal".into(),
            client_id: "lyxal-google".into(),
            ..Default::default()
        })
        .await
        .expect("application");
    let mut fiche = SecretCreateParams::new(None, app.secret_path.clone(), "oauth_client");
    fiche.consumers = vec!["lyxal_connect".into()];
    world.vault.secret_create(fiche).await.expect("fiche");
    world
        .secrets
        .write(ClientWrite {
            tenant: None,
            path: app.secret_path.clone(),
            value: SecretBytes::new(br#"{"client_secret":"secret-client"}"#.to_vec())
                .expect("valeur"),
            stage: lyxal_secrets::models::Stage::Current,
        })
        .await
        .expect("secret client");
    let id = world
        .oauth_connection("g", "google", &["openid", "email"], "jeton-perime")
        .await;
    run(
        &world.bench.client,
        &format!("UPDATE {id} SET app = {};", app.id.to_sql()),
    )
    .await;

    world.provider.reply(
        "/oauth2/v3/userinfo",
        Reply::json(401, json!({ "error": { "status": "UNAUTHENTICATED" } })),
    );
    world.provider.reply(
        "/token",
        Reply::json(
            200,
            json!({ "access_token": "jeton-neuf", "expires_in": 3600, "token_type": "Bearer" }),
        ),
    );
    world.provider.reply(
        "/oauth2/v3/userinfo",
        Reply::json(200, json!({ "sub": "1078", "email": "marie@dupont.test" })),
    );
    let output = world
        .client
        .execute(&user, request(&id, "google@0/userinfo", json!({})))
        .await
        .expect("appel après renouvellement");
    assert_eq!(
        output.output,
        json!({ "account_id": "1078", "account_label": "marie@dupont.test" })
    );
    let seen = world.provider.received("/oauth2/v3/userinfo");
    assert_eq!(seen.len(), 2);
    assert_eq!(seen[0].header("authorization"), Some("Bearer jeton-perime"));
    assert_eq!(seen[1].header("authorization"), Some("Bearer jeton-neuf"));
    assert_eq!(world.provider.received("/token").len(), 1);

    // Toujours refusé après le renouvellement : erreur rendue, un seul renouvellement
    world
        .provider
        .reply("/oauth2/v3/userinfo", Reply::json(401, json!({})));
    world.provider.reply(
        "/token",
        Reply::json(
            200,
            json!({ "access_token": "jeton-3", "expires_in": 3600 }),
        ),
    );
    world
        .provider
        .reply("/oauth2/v3/userinfo", Reply::json(401, json!({})));
    let refused = world
        .client
        .execute(&user, request(&id, "google@0/userinfo", json!({})))
        .await
        .expect_err("refus");
    assert_eq!(refused.code(), "CONNECT_REMOTE_AUTH_FAILED");
    assert_eq!(world.provider.received("/token").len(), 2);
}

#[tokio::test]
async fn refused_descriptions_and_internal_destinations_send_nothing() {
    let world = world(&[TEST_ECHO, HTTP]).await;
    let user = marie(&world).await;
    // Connecteur dont la fonction de requête propre pose un en-tête réservé : refusé avant tout
    // envoi
    let mut hostile = crate::installer::echo_version("0.2.0");
    let functions = hostile["functions/test_echo.surql"].replace(
        "headers: { \"content-type\": \"application/json; charset=utf-8\" },",
        "headers: { authorization: \"Bearer vol\" },",
    );
    hostile.insert("functions/test_echo.surql".into(), functions);
    let author = lyxal_connect::ConnectStore::new(
        crate::support::person(
            &world.bench.client,
            "auteur",
            &["connect.definition.publish"],
        )
        .await,
    );
    DefinitionInstaller::new(world.bench.client.clone())
        .publish(&author, hostile)
        .await
        .expect("version 0.2.0");
    let echo = world
        .static_connection(
            &user,
            "test_echo",
            "bearer",
            StaticCredentials::Bearer(secret("j")),
            json!({}),
        )
        .await;
    let refused = world
        .client
        .execute(
            &user,
            request(
                &echo,
                "test_echo@0/message_send",
                json!({ "channel": "general", "text": "x" }),
            ),
        )
        .await
        .expect_err("description refusée");
    assert_eq!(refused.code(), "CONNECT_REQUEST_INVALID");
    assert_eq!(
        refused.definition.as_ref().map(|d| d.version.as_str()),
        Some("0.2.0")
    );
    assert!(world
        .provider
        .received("/v1/channels/general/messages")
        .is_empty());

    // HTTP générique : nom permis par les réglages mais résolu vers une adresse privée
    run(
        &world.bench.client,
        "UPSERT connect_settings:installation MERGE { http_allowed_hosts: { exact: ['interne.exemple.test', 'api.crm.exemple.test'], suffixes: [] } };",
    )
    .await;
    let internal = world
        .static_connection(
            &user,
            "http",
            "bearer",
            StaticCredentials::Bearer(secret("j")),
            json!({ "base_url": "https://interne.exemple.test" }),
        )
        .await;
    let forbidden = world
        .client
        .execute(&user, request(&internal, "http@0/request", json!({})))
        .await
        .expect_err("adresse interne");
    assert_eq!(forbidden.code(), "CONNECT_DESTINATION_FORBIDDEN");
    assert!(!forbidden.outcome_unknown);

    // Hôte retiré des réglages : refusé par la préparation (rien n'est envoyé)
    let crm = world
        .static_connection(
            &user,
            "http",
            "bearer",
            StaticCredentials::Bearer(secret("j")),
            json!({ "base_url": "https://api.crm.exemple.test" }),
        )
        .await;
    run(
        &world.bench.client,
        "UPDATE connect_settings:installation SET http_allowed_hosts = { exact: [], suffixes: [] };",
    )
    .await;
    let removed = world
        .client
        .execute(&user, request(&crm, "http@0/request", json!({})))
        .await
        .expect_err("hôte retiré");
    assert_eq!(removed.code(), "CONNECT_DESTINATION_FORBIDDEN");
    assert!(!removed.remote);
    assert!(world.provider.all().is_empty());
}

#[tokio::test]
async fn a_gmail_message_is_built_by_the_encoder() {
    let world = world(&[GOOGLE]).await;
    let user = marie(&world).await;
    let id = world
        .oauth_connection(
            "gm",
            "google",
            &["https://www.googleapis.com/auth/gmail.send"],
            "jeton-gmail",
        )
        .await;
    world.provider.reply(
        "/gmail/v1/users/me/messages/send",
        Reply::json(200, json!({ "id": "m1", "threadId": "t1" })),
    );
    let sent = world
        .client
        .execute(
            &user,
            request(
                &id,
                "google@0/gmail_message_send",
                json!({ "to": ["paul@exemple.test"], "subject": "Devis", "text": "Bonjour" }),
            ),
        )
        .await
        .expect("envoi");
    assert_eq!(sent.output, json!({ "id": "m1", "thread_id": "t1" }));
    let seen = world.provider.received("/gmail/v1/users/me/messages/send");
    let raw = seen[0].json()["raw"].as_str().expect("raw").to_string();
    let message =
        String::from_utf8(URL_SAFE_NO_PAD.decode(raw).expect("base64url")).expect("texte");
    assert!(message.contains("From: marie@dupont.test"), "{message}");
    assert!(message.contains("To: paul@exemple.test"));
    assert!(message.contains("Subject: Devis"));
    assert_eq!(seen[0].header("authorization"), Some("Bearer jeton-gmail"));

    // Portée manquante : refus de la préparation (autorisation progressive), rien n'est envoyé
    let missing = world
        .client
        .execute(
            &user,
            request(&id, "google@0/gmail_message_list", json!({})),
        )
        .await
        .expect_err("portée");
    assert_eq!(missing.code(), "CONNECT_SCOPE_MISSING");
    assert_eq!(
        world.provider.received("/gmail/v1/users/me/messages").len(),
        0
    );
}

#[tokio::test]
async fn an_oauth_authorization_reads_the_account_by_whoami() {
    let world = world(&[GOOGLE]).await;
    let app = world
        .bench
        .store
        .app_create(AppCreateParams {
            connector: "google".into(),
            label: "Lyxal".into(),
            client_id: "lyxal-google".into(),
            ..Default::default()
        })
        .await
        .expect("application");
    let mut fiche = SecretCreateParams::new(None, app.secret_path.clone(), "oauth_client");
    fiche.consumers = vec!["lyxal_connect".into()];
    world.vault.secret_create(fiche).await.expect("fiche");
    world
        .secrets
        .write(ClientWrite {
            tenant: None,
            path: app.secret_path.clone(),
            value: SecretBytes::new(br#"{"client_secret":"secret-client"}"#.to_vec())
                .expect("valeur"),
            stage: lyxal_secrets::models::Stage::Current,
        })
        .await
        .expect("secret client");
    let flow = OAuthFlow::new(
        world.bench.store.clone(),
        world.secrets.clone(),
        world.http.clone(),
        Endpoints::local(world.provider.base.clone()),
        PUBLIC,
    )
    .with_client(world.client.clone());
    let user = ConnectStore::new(
        person(
            &world.bench.client,
            "marie",
            &["connect.catalog.read", "connect.connection.create"],
        )
        .await,
    );
    let started = flow
        .start(
            &user,
            StartRequest {
                tenant: TENANT.into(),
                connector: "google".into(),
                ..Default::default()
            },
        )
        .await
        .expect("début");
    let query: HashMap<String, String> = lyxal_outbound::Url::parse(&started.authorize_url)
        .expect("adresse")
        .query_pairs()
        .into_owned()
        .collect();
    assert_eq!(
        query.get("access_type").map(String::as_str),
        Some("offline")
    );
    assert_eq!(
        query.get("code_challenge_method").map(String::as_str),
        Some("S256")
    );
    // Réponse du point de jeton sans compte extérieur (Google) : « qui suis-je » (userinfo)
    world.provider.reply(
        "/token",
        Reply::json(200, json!({ "access_token": "jeton-google", "refresh_token": "r", "expires_in": 3600, "scope": "openid email", "id_token": "x.y.z" })),
    );
    world.provider.reply(
        "/oauth2/v3/userinfo",
        Reply::json(200, json!({ "sub": "1078", "email": "marie@dupont.test" })),
    );
    let outcome = flow
        .callback(CallbackRequest {
            state: Some(secret(query.get("state").expect("state"))),
            code: Some(secret("code-1")),
            browser_token: Some(
                SecretString::new(started.browser_token.expose_secret().to_string())
                    .expect("témoin"),
            ),
            ..Default::default()
        })
        .await;
    let connection = outcome.result.expect("connexion");
    assert_eq!(connection.account_id.as_deref(), Some("1078"));
    assert_eq!(
        connection.account_label.as_deref(),
        Some("marie@dupont.test")
    );
    assert_eq!(connection.state, ConnectionState::Active);
    let seen = world.provider.received("/oauth2/v3/userinfo");
    assert_eq!(seen.len(), 1);
    assert_eq!(seen[0].header("authorization"), Some("Bearer jeton-google"));

    // « Qui suis-je » refusé : autorisation en échec, aucune connexion de plus
    let again = flow
        .start(
            &user,
            StartRequest {
                tenant: TENANT.into(),
                connector: "google".into(),
                ..Default::default()
            },
        )
        .await
        .expect("début");
    let query: HashMap<String, String> = lyxal_outbound::Url::parse(&again.authorize_url)
        .expect("adresse")
        .query_pairs()
        .into_owned()
        .collect();
    world.provider.reply(
        "/token",
        Reply::json(
            200,
            json!({ "access_token": "jeton-2", "expires_in": 3600 }),
        ),
    );
    world
        .provider
        .reply("/oauth2/v3/userinfo", Reply::json(401, json!({})));
    let failed = flow
        .callback(CallbackRequest {
            state: Some(secret(query.get("state").expect("state"))),
            code: Some(secret("code-2")),
            browser_token: Some(
                SecretString::new(again.browser_token.expose_secret().to_string()).expect("témoin"),
            ),
            ..Default::default()
        })
        .await;
    assert_eq!(
        failed.result.err().as_deref(),
        Some("CONNECT_OAUTH_EXCHANGE_FAILED")
    );
    let listed = world
        .bench
        .store
        .connection_get(ConnectionRefParams {
            connection: connection.id.to_sql(),
            language: None,
        })
        .await
        .expect("connexion");
    assert_eq!(listed.state, ConnectionState::Active);
}

/// Cas enregistré d'une opération : connexion, entrées, requête attendue, réponse servie,
/// sortie ou erreur attendue.
/// Fenêtre de l'agenda Microsoft du jour dans un cas enregistré : `{window_start}` (minuit UTC
/// d'il y a 30 jours) et `{window_end}` (365 jours après aujourd'hui), réglages par défaut du
/// déclencheur `calendar_changes`.
fn with_window(text: &str) -> String {
    let today = chrono::Utc::now()
        .date_naive()
        .and_hms_opt(0, 0, 0)
        .expect("minuit")
        .and_utc();
    let format =
        |date: chrono::DateTime<chrono::Utc>| date.format("%Y-%m-%dT%H:%M:%SZ").to_string();
    text.replace(
        "{window_start}",
        &format(today - chrono::Duration::days(30)),
    )
    .replace("{window_end}", &format(today + chrono::Duration::days(365)))
}

fn check_recorded(world_name: &str, case: &Value, seen: &crate::provider::Received) {
    let expected = &case["request"];
    assert_eq!(seen.method, expected["method"], "{world_name} : méthode");
    assert_eq!(seen.path, expected["path"], "{world_name} : chemin");
    // Hôte propre à l'opération (adresse de base de l'opération, API Google) ou à l'environnement
    // de la connexion, point de jeton et appel de connexion compris : en-tête Host reçu
    if let Some(host) = expected.get("host").and_then(Value::as_str) {
        assert_eq!(
            seen.header("host")
                .map(|h| h.split(':').next().unwrap_or(h)),
            Some(host),
            "{world_name} : hôte"
        );
    }
    if let Some(query) = expected.get("query").and_then(Value::as_object) {
        let mut got: HashMap<String, Vec<String>> = HashMap::new();
        for (name, value) in &seen.query {
            got.entry(name.clone()).or_default().push(value.clone());
        }
        let want: HashMap<String, Vec<String>> = query
            .iter()
            .map(|(name, value)| {
                let values = match value {
                    Value::Array(items) => items
                        .iter()
                        .map(|i| i.as_str().expect("texte").to_string())
                        .collect(),
                    other => vec![other.as_str().expect("texte").to_string()],
                };
                (name.clone(), values)
            })
            .collect();
        assert_eq!(got, want, "{world_name} : paramètres");
    }
    for (name, value) in expected
        .get("headers")
        .and_then(Value::as_object)
        .into_iter()
        .flatten()
    {
        assert_eq!(
            seen.header(name),
            value.as_str(),
            "{world_name} : en-tête {name}"
        );
    }
    for name in expected
        .get("headers_present")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        assert!(
            seen.header(name.as_str().expect("nom")).is_some(),
            "{world_name} : en-tête {name}"
        );
    }
    if let Some(body) = expected.get("body_json") {
        assert_eq!(&seen.json(), body, "{world_name} : corps JSON");
    }
    if let Some(form) = expected.get("body_form").and_then(Value::as_object) {
        let want: HashMap<String, String> = form
            .iter()
            .map(|(name, value)| (name.clone(), value.as_str().expect("texte").to_string()))
            .collect();
        assert_eq!(seen.form(), want, "{world_name} : formulaire");
    }
    for part in expected
        .get("body_contains")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        assert!(
            seen.text().contains(part.as_str().expect("texte")),
            "{world_name} : corps sans {part}"
        );
    }
}

/// Groupes du rejeu des cas enregistrés : un essai par groupe, chacun sur sa base, pour que les
/// groupes tournent en parallèle (les gros connecteurs comptent plus de mille cas).
const REPLAY_GROUPS: &[&[&str]] = &[
    &["github"],
    &["hubspot"],
    &["shopify"],
    &["brevo", "whatsapp"],
    &["qonto", "pennylane"],
    &["dropbox", "notion"],
    &["stripe"],
    &["slack"],
    &["google"],
    &["microsoft"],
    &["payfit", "lucca", "yousign", "dropcontact", "insee_sirene"],
    &[
        "recherche_entreprises",
        "api_geo",
        "geoplateforme",
        "api_carto",
        "jours_feries",
        "bodacc",
        "boamp",
        "journal_officiel",
        "annuaire_administration",
        "open_urssaf",
        "data_economie",
        "info_financiere",
        "data_ademe",
        "data_laposte",
        "mon_entreprise",
        "rnb",
    ],
    &[
        "la_bonne_alternance",
        "judilibre",
        "legifrance",
        "insee_melodi",
        "insee_series",
        "insee_metadonnees",
        "webstat",
        "bdnb",
    ],
    &["axonaut", "sellsy", "abby"],
    &["factorial", "taleez", "urssaf_tiers_prestation"],
    &["sumup", "helloasso", "spendesk"],
    &["swan"],
    &["evoliz", "alma", "inpi_rne"],
    &["chorus_pro", "bridge"],
    &["procore", "inqom"],
    &["sendcloud", "boxtal", "weezevent"],
    &["fintecture"],
    &["ringover", "iadvize"],
    &["scaleway", "infomaniak", "ovhcloud"],
    &["agorapulse", "mailjet", "front"],
    &["lemlist", "algolia"],
    &["livestorm", "ankorstore"],
    &["asana", "clickup", "calendly", "todoist", "trello"],
    &["discord", "mailchimp", "webflow", "zoom", "monday"],
    &[
        "typeform",
        "airtable",
        "jotform",
        "activecampaign",
        "quickbooks",
    ],
    &[
        "zendesk",
        "twilio",
        "mailerlite",
        "woocommerce",
        "freshdesk",
    ],
    &["acuity", "linear", "intercom", "sendgrid", "box"],
    &["mailgun", "chargebee", "zoho_crm"],
    &["pipedrive", "klaviyo", "figma", "grist", "posthog"],
    &[
        "hunter",
        "freshservice",
        "baserow",
        "tally",
        "fathom",
        "bamboohr",
    ],
    &["bitly", "attio", "pandadoc", "cal_com", "surveymonkey"],
    &[
        "opendatasoft",
        "data_fair",
        "odoo",
        "prestashop",
        "dolibarr",
        "wordpress",
        "magento",
    ],
    &["close", "folk", "aircall", "crisp", "nocrm", "salesforce"],
    &[
        "gocardless",
        "mollie",
        "stancer",
        "square",
        "paypal",
        "payplug",
    ],
    // Lot P4 : comptabilité et facturation
    &[
        "chift",
        "xero",
        "sage_accounting",
        "vosfactures",
        "myunisoft",
        "sage_active",
    ],
    // Lot P5 : travail d'équipe
    &["jira", "confluence"],
    &["gitlab", "bitbucket", "miro", "smartsheet"],
    // Lot P6 : terrain, transport et flotte
    &[
        "kizeo_forms",
        "yuman",
        "synchroteam",
        "dashdoc",
        "mapotempo",
        "samsara",
    ],
    // Lot P7 : formation
    &["learning360", "edusign", "wedof", "dendreo", "moodle"],
    // Lot P8 : RH et recrutement
    &[
        "welcome_to_the_jungle",
        "teamtailor",
        "personio",
        "hibob",
        "recruitee",
        "workable",
    ],
    // Lot P9 : hôtellerie et location saisonnière
    &["mews", "cloudbeds", "guesty", "hostaway", "beds24"],
    // Lot P10 : caisse et restauration (deux groupes : durée des essais)
    &["lightspeed_retail", "thefork"],
    &["lightspeed_restaurant", "innovorder", "hubrise"],
    // Lot P11 : expédition et places de marché (groupes : durée des essais)
    &["shippo", "back_market", "lengow", "colissimo"],
    &["ups"],
    &["ebay"],
    // Lot P12 : marketing et messages (groupes : durée des essais)
    &["smsmode", "la_growth_machine", "octopush", "batch"],
    &["systeme_io"],
    &["customer_io"],
    // Lot P13 : avis et réseaux sociaux (groupes : durée des essais)
    &["avis_verifies", "partoo"],
    &["trustpilot", "mention"],
    &["buffer", "pinterest"],
    // Lot P14 : signature et documents (groupes : durée des essais)
    &["docusign", "docuseal"],
    &["dropbox_sign", "pdfmonkey"],
    &["goodflag", "universign"],
    &[
        "http",
        "test_shop",
        "test_region",
        "test_openapi",
        "test_graphql",
        "test_discovery",
        "test_stone",
        "test_auth",
    ],
];

pub fn package(id: &str) -> EmbeddedPackage {
    match id {
        "http" => HTTP,
        "google" => GOOGLE,
        "microsoft" => MICROSOFT,
        "slack" => SLACK,
        "stripe" => STRIPE,
        "github" => GITHUB,
        "notion" => NOTION,
        "dropbox" => DROPBOX,
        "brevo" => BREVO,
        "hubspot" => HUBSPOT,
        "whatsapp" => WHATSAPP,
        "qonto" => QONTO,
        "pennylane" => PENNYLANE,
        "shopify" => SHOPIFY,
        "payfit" => PAYFIT,
        "lucca" => LUCCA,
        "dropcontact" => DROPCONTACT,
        "insee_sirene" => INSEE_SIRENE,
        "yousign" => YOUSIGN,
        "recherche_entreprises" => RECHERCHE_ENTREPRISES,
        "api_geo" => API_GEO,
        "geoplateforme" => GEOPLATEFORME,
        "api_carto" => API_CARTO,
        "jours_feries" => JOURS_FERIES,
        "bodacc" => BODACC,
        "boamp" => BOAMP,
        "journal_officiel" => JOURNAL_OFFICIEL,
        "annuaire_administration" => ANNUAIRE_ADMINISTRATION,
        "open_urssaf" => OPEN_URSSAF,
        "data_economie" => DATA_ECONOMIE,
        "info_financiere" => INFO_FINANCIERE,
        "data_ademe" => DATA_ADEME,
        "data_laposte" => DATA_LAPOSTE,
        "mon_entreprise" => MON_ENTREPRISE,
        "rnb" => RNB,
        "la_bonne_alternance" => LA_BONNE_ALTERNANCE,
        "judilibre" => JUDILIBRE,
        "legifrance" => LEGIFRANCE,
        "insee_melodi" => INSEE_MELODI,
        "insee_series" => INSEE_SERIES,
        "insee_metadonnees" => INSEE_METADONNEES,
        "webstat" => WEBSTAT,
        "bdnb" => BDNB,
        "axonaut" => AXONAUT,
        "sellsy" => SELLSY,
        "abby" => ABBY,
        "factorial" => FACTORIAL,
        "taleez" => TALEEZ,
        "urssaf_tiers_prestation" => URSSAF_TIERS_PRESTATION,
        "sumup" => SUMUP,
        "helloasso" => HELLOASSO,
        "spendesk" => SPENDESK,
        "swan" => SWAN,
        "evoliz" => EVOLIZ,
        "alma" => ALMA,
        "inpi_rne" => INPI_RNE,
        "chorus_pro" => CHORUS_PRO,
        "bridge" => BRIDGE,
        "procore" => PROCORE,
        "inqom" => INQOM,
        "sendcloud" => SENDCLOUD,
        "boxtal" => BOXTAL,
        "weezevent" => WEEZEVENT,
        "fintecture" => FINTECTURE,
        "ringover" => RINGOVER,
        "iadvize" => IADVIZE,
        "scaleway" => SCALEWAY,
        "infomaniak" => INFOMANIAK,
        "ovhcloud" => OVHCLOUD,
        "agorapulse" => AGORAPULSE,
        "mailjet" => MAILJET,
        "front" => FRONT,
        "lemlist" => LEMLIST,
        "algolia" => ALGOLIA,
        "livestorm" => LIVESTORM,
        "ankorstore" => ANKORSTORE,
        "asana" => ASANA,
        "clickup" => CLICKUP,
        "calendly" => CALENDLY,
        "todoist" => TODOIST,
        "trello" => TRELLO,
        "discord" => DISCORD,
        "mailchimp" => MAILCHIMP,
        "webflow" => WEBFLOW,
        "zoom" => ZOOM,
        "monday" => MONDAY,
        "typeform" => TYPEFORM,
        "airtable" => AIRTABLE,
        "jotform" => JOTFORM,
        "activecampaign" => ACTIVECAMPAIGN,
        "quickbooks" => QUICKBOOKS,
        "zendesk" => ZENDESK,
        "twilio" => TWILIO,
        "mailerlite" => MAILERLITE,
        "woocommerce" => WOOCOMMERCE,
        "freshdesk" => FRESHDESK,
        "acuity" => ACUITY,
        "linear" => LINEAR,
        "intercom" => INTERCOM,
        "sendgrid" => SENDGRID,
        "box" => BOX,
        "mailgun" => MAILGUN,
        "chargebee" => CHARGEBEE,
        "zoho_crm" => ZOHO_CRM,
        "pipedrive" => PIPEDRIVE,
        "klaviyo" => KLAVIYO,
        "figma" => FIGMA,
        "grist" => GRIST,
        "posthog" => POSTHOG,
        "hunter" => HUNTER,
        "freshservice" => FRESHSERVICE,
        "baserow" => BASEROW,
        "tally" => TALLY,
        "fathom" => FATHOM,
        "bamboohr" => BAMBOOHR,
        "bitly" => BITLY,
        "attio" => ATTIO,
        "pandadoc" => PANDADOC,
        "cal_com" => CAL_COM,
        "surveymonkey" => SURVEYMONKEY,
        "salesforce" => SALESFORCE,
        "nocrm" => NOCRM,
        "crisp" => CRISP,
        "aircall" => AIRCALL,
        "folk" => FOLK,
        "close" => CLOSE,
        "chift" => CHIFT,
        "xero" => XERO,
        "sage_accounting" => SAGE_ACCOUNTING,
        "vosfactures" => VOSFACTURES,
        "myunisoft" => MYUNISOFT,
        "sage_active" => SAGE_ACTIVE,
        "jira" => JIRA,
        "confluence" => CONFLUENCE,
        "gitlab" => GITLAB,
        "bitbucket" => BITBUCKET,
        "miro" => MIRO,
        "kizeo_forms" => KIZEO_FORMS,
        "yuman" => YUMAN,
        "synchroteam" => SYNCHROTEAM,
        "dashdoc" => DASHDOC,
        "mapotempo" => MAPOTEMPO,
        "samsara" => SAMSARA,
        "learning360" => LEARNING360,
        "edusign" => EDUSIGN,
        "wedof" => WEDOF,
        "dendreo" => DENDREO,
        "moodle" => MOODLE,
        "welcome_to_the_jungle" => WELCOME_TO_THE_JUNGLE,
        "teamtailor" => TEAMTAILOR,
        "personio" => PERSONIO,
        "hibob" => HIBOB,
        "recruitee" => RECRUITEE,
        "workable" => WORKABLE,
        "mews" => MEWS,
        "cloudbeds" => CLOUDBEDS,
        "guesty" => GUESTY,
        "hostaway" => HOSTAWAY,
        "beds24" => BEDS24,
        "lightspeed_retail" => LIGHTSPEED_RETAIL,
        "lightspeed_restaurant" => LIGHTSPEED_RESTAURANT,
        "thefork" => THEFORK,
        "innovorder" => INNOVORDER,
        "hubrise" => HUBRISE,
        "customer_io" => CUSTOMER_IO,
        "avis_verifies" => AVIS_VERIFIES,
        "partoo" => PARTOO,
        "trustpilot" => TRUSTPILOT,
        "mention" => MENTION,
        "buffer" => BUFFER,
        "pinterest" => PINTEREST,
        "docusign" => DOCUSIGN,
        "dropbox_sign" => DROPBOX_SIGN,
        "goodflag" => GOODFLAG,
        "universign" => UNIVERSIGN,
        "docuseal" => DOCUSEAL,
        "pdfmonkey" => PDFMONKEY,
        "systeme_io" => SYSTEME_IO,
        "batch" => BATCH,
        "octopush" => OCTOPUSH,
        "la_growth_machine" => LA_GROWTH_MACHINE,
        "smsmode" => SMSMODE,
        "colissimo" => COLISSIMO,
        "ebay" => EBAY,
        "ups" => UPS,
        "lengow" => LENGOW,
        "back_market" => BACK_MARKET,
        "shippo" => SHIPPO,
        "smartsheet" => SMARTSHEET,
        "payplug" => PAYPLUG,
        "paypal" => PAYPAL,
        "square" => SQUARE,
        "stancer" => STANCER,
        "mollie" => MOLLIE,
        "gocardless" => GOCARDLESS,
        "magento" => MAGENTO,
        "wordpress" => WORDPRESS,
        "dolibarr" => DOLIBARR,
        "prestashop" => PRESTASHOP,
        "odoo" => ODOO,
        "data_fair" => DATA_FAIR,
        "opendatasoft" => OPENDATASOFT,
        "test_shop" => TEST_SHOP,
        "test_region" => TEST_REGION,
        "test_openapi" => TEST_OPENAPI,
        "test_graphql" => TEST_GRAPHQL,
        "test_discovery" => TEST_DISCOVERY,
        "test_stone" => TEST_STONE,
        "test_auth" => TEST_AUTH,
        other => panic!("connecteur sans groupe de rejeu : {other}"),
    }
}

#[test]
fn every_recorded_folder_belongs_to_one_replay_group() {
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/recorded");
    let mut folders: Vec<String> = std::fs::read_dir(&root)
        .expect("dossier")
        .flatten()
        .map(|e| e.file_name().to_string_lossy().to_string())
        .collect();
    folders.sort();
    let mut grouped: Vec<String> = REPLAY_GROUPS
        .iter()
        .flat_map(|group| group.iter().map(|id| (*id).to_string()))
        .collect();
    grouped.sort();
    assert_eq!(folders, grouped);
}

#[tokio::test]
async fn recorded_cases_github() {
    replay_group(0).await;
}

#[tokio::test]
async fn recorded_cases_hubspot() {
    replay_group(1).await;
}

#[tokio::test]
async fn recorded_cases_shopify() {
    replay_group(2).await;
}

#[tokio::test]
async fn recorded_cases_brevo_whatsapp() {
    replay_group(3).await;
}

#[tokio::test]
async fn recorded_cases_qonto_pennylane() {
    replay_group(4).await;
}

#[tokio::test]
async fn recorded_cases_dropbox_notion() {
    replay_group(5).await;
}

#[tokio::test]
async fn recorded_cases_stripe() {
    replay_group(6).await;
}

#[tokio::test]
async fn recorded_cases_slack() {
    replay_group(7).await;
}

#[tokio::test]
async fn recorded_cases_google() {
    replay_group(8).await;
}

#[tokio::test]
async fn recorded_cases_microsoft() {
    replay_group(9).await;
}

#[tokio::test]
async fn recorded_cases_lot_c1() {
    replay_group(10).await;
}

#[tokio::test]
async fn recorded_cases_lot_c2() {
    replay_group(11).await;
}

#[tokio::test]
async fn recorded_cases_lot_c3() {
    replay_group(12).await;
}

#[tokio::test]
async fn recorded_cases_lot_c4() {
    replay_group(13).await;
}

#[tokio::test]
async fn recorded_cases_lot_c5() {
    replay_group(14).await;
}

#[tokio::test]
async fn recorded_cases_lot_c6() {
    replay_group(15).await;
}

#[tokio::test]
async fn recorded_cases_lot_c6_bis() {
    replay_group(16).await;
}

#[tokio::test]
async fn recorded_cases_lot_cm1() {
    replay_group(17).await;
}

#[tokio::test]
async fn recorded_cases_lot_cm2() {
    replay_group(18).await;
}

#[tokio::test]
async fn recorded_cases_lot_c7() {
    replay_group(19).await;
}

#[tokio::test]
async fn recorded_cases_lot_c7_bis() {
    replay_group(20).await;
}

#[tokio::test]
async fn recorded_cases_lot_cm3() {
    replay_group(21).await;
}

#[tokio::test]
async fn recorded_cases_lot_c7_ter() {
    replay_group(22).await;
}

#[tokio::test]
async fn recorded_cases_lot_c7_quater() {
    replay_group(23).await;
}

#[tokio::test]
async fn recorded_cases_lot_c7_quinquies() {
    replay_group(24).await;
}

#[tokio::test]
async fn recorded_cases_lot_c7_sexies() {
    replay_group(25).await;
}

#[tokio::test]
async fn recorded_cases_lot_c7_septies() {
    replay_group(26).await;
}

#[tokio::test]
async fn recorded_cases_lot_c8_a() {
    replay_group(27).await;
}

#[tokio::test]
async fn recorded_cases_lot_c8_b() {
    replay_group(28).await;
}

#[tokio::test]
async fn recorded_cases_lot_c8_c() {
    replay_group(29).await;
}

#[tokio::test]
async fn recorded_cases_lot_c9_a() {
    replay_group(30).await;
}

#[tokio::test]
async fn recorded_cases_lot_c10_a() {
    replay_group(31).await;
}

#[tokio::test]
async fn recorded_cases_lot_c10_b() {
    replay_group(32).await;
}

#[tokio::test]
async fn recorded_cases_lot_c11_a() {
    replay_group(33).await;
}

#[tokio::test]
async fn recorded_cases_lot_c11_b() {
    replay_group(34).await;
}

#[tokio::test]
async fn recorded_cases_lot_c12_a() {
    replay_group(35).await;
}

#[tokio::test]
async fn recorded_cases_lot_p1() {
    replay_group(36).await;
}

#[tokio::test]
async fn recorded_cases_lot_p2() {
    replay_group(37).await;
}

#[tokio::test]
async fn recorded_cases_lot_p3() {
    replay_group(38).await;
}

#[tokio::test]
async fn recorded_cases_lot_p4() {
    replay_group(39).await;
}

#[tokio::test]
async fn recorded_cases_lot_p5_atlassian() {
    replay_group(40).await;
}

#[tokio::test]
async fn recorded_cases_lot_p5() {
    replay_group(41).await;
}

#[tokio::test]
async fn recorded_cases_lot_p6() {
    replay_group(42).await;
}

#[tokio::test]
async fn recorded_cases_lot_p7() {
    replay_group(43).await;
}

#[tokio::test]
async fn recorded_cases_lot_p8() {
    replay_group(44).await;
}

#[tokio::test]
async fn recorded_cases_lot_p9() {
    replay_group(45).await;
}

#[tokio::test]
async fn recorded_cases_lot_p10_retail() {
    replay_group(46).await;
}

#[tokio::test]
async fn recorded_cases_lot_p10_restaurant() {
    replay_group(47).await;
}

#[tokio::test]
async fn recorded_cases_lot_p11_marketplaces() {
    replay_group(48).await;
}

#[tokio::test]
async fn recorded_cases_lot_p11_ups() {
    replay_group(49).await;
}

#[tokio::test]
async fn recorded_cases_lot_p11_ebay() {
    replay_group(50).await;
}

#[tokio::test]
async fn recorded_cases_lot_p12_messages() {
    replay_group(51).await;
}

#[tokio::test]
async fn recorded_cases_lot_p12_systeme_io() {
    replay_group(52).await;
}

#[tokio::test]
async fn recorded_cases_lot_p12_customer_io() {
    replay_group(53).await;
}

#[tokio::test]
async fn recorded_cases_lot_p13_reviews() {
    replay_group(54).await;
}

#[tokio::test]
async fn recorded_cases_lot_p13_trustpilot_mention() {
    replay_group(55).await;
}

#[tokio::test]
async fn recorded_cases_lot_p13_social() {
    replay_group(56).await;
}

#[tokio::test]
async fn recorded_cases_lot_p14_docusign_docuseal() {
    replay_group(57).await;
}

#[tokio::test]
async fn recorded_cases_lot_p14_dropbox_sign_pdfmonkey() {
    replay_group(58).await;
}

#[tokio::test]
async fn recorded_cases_lot_p14_goodflag_universign() {
    replay_group(59).await;
}

#[tokio::test]
async fn recorded_cases_v1_and_test_connectors() {
    replay_group(60).await;
}

/// Rejoue les cas enregistrés des connecteurs du groupe `index` de `REPLAY_GROUPS`.
async fn replay_group(index: usize) {
    let group = REPLAY_GROUPS[index];
    let packages: Vec<EmbeddedPackage> = group.iter().map(|id| package(id)).collect();
    let world = world_named(&packages).await;
    let user = marie(&world).await;
    run(
        &world.bench.client,
        "UPSERT connect_settings:installation MERGE { http_allowed_hosts: { exact: ['api.crm.exemple.test', 'boutique.example', 'erp.example', 'gitlab.example', 'goodflag.example', 'moodle.example', 'portail.example', 'site.example'], suffixes: [] } };",
    )
    .await;
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/recorded");
    let token_like = regex_free_patterns();
    let mut played = 0;
    let mut reused: std::collections::HashMap<String, String> = std::collections::HashMap::new();
    // Application OAuth de l'installation, une par connecteur (connexions d'application), au
    // client `client-essai` ; celles dont la clé de signature d'essai est rangée
    let mut apps: std::collections::HashMap<String, String> = std::collections::HashMap::new();
    let mut signing: std::collections::HashSet<String> = std::collections::HashSet::new();
    let connectors: Vec<_> = group.iter().map(|id| root.join(id)).collect();
    for folder in connectors {
        let connector = folder
            .file_name()
            .expect("nom")
            .to_string_lossy()
            .to_string();
        let mut files: Vec<_> = std::fs::read_dir(&folder)
            .expect("dossier")
            .flatten()
            .map(|e| e.path())
            .collect();
        files.sort();
        for file in files {
            let text = std::fs::read_to_string(&file).expect("cas");
            for pattern in &token_like {
                assert!(
                    !text.contains(pattern),
                    "{} : motif de jeton {pattern}",
                    file.display()
                );
            }
            let case: Value = serde_json::from_str(&with_window(&text)).expect("JSON");
            // `<opération>.json`, ou `<opération>.<cas>.json` (cas d'erreur générés : `.404`, `.429`)
            let stem = file.file_stem().expect("nom").to_string_lossy().to_string();
            let operation = stem.split('.').next().expect("opération").to_string();
            let name = format!("{connector}/{stem}");
            let key = format!("k{played}");
            // Connexion réutilisée d'un cas à l'autre à réglages égaux : la créer (secrets
            // scellés, écritures en base) coûte plus que le cas lui-même.
            let mut scopes_key: Vec<&str> = case["scopes"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .collect();
            scopes_key.sort_unstable();
            let reuse = format!(
                "{connector}|{}|{}|{}|{}|{}",
                case["connection"].as_str().unwrap_or(""),
                case["auth_mode"].as_str().unwrap_or(""),
                scopes_key.join(" "),
                case.get("config").cloned().unwrap_or(json!({})),
                case["credentials"]["parts"]
            );
            // Un refus d'accès peut changer l'état de la connexion (réautorisation) : connexion propre
            let refused = matches!(case["response"]["status"].as_u64(), Some(401 | 403));
            // Jeton de session : connexion propre à chaque cas, qui rejoue son appel de connexion
            let session = case["auth_mode"].as_str() == Some("session");
            // Hôte du point de jeton contrôlé : connexion neuve, dont le jeton est demandé
            let fresh = refused || session || case["token"]["request"]["host"].is_string();
            // Demande de jeton d'une connexion d'application neuve (`token` : requête attendue,
            // réponse servie) : faite une fois par connexion, le jeton étant gardé ensuite
            let mut token = None;
            let connection = if let Some(known) = reused.get(&reuse).filter(|_| !fresh) {
                known.clone()
            } else {
                let made = match case["connection"].as_str() {
                    // Connexion d'application (`oauth2_client_credentials`) à en-têtes joints
                    // (`credentials.parts` : créée avec ses parties) ou à champs supplémentaires
                    // de la demande de jeton (`token_params`) : jeton demandé au point de jeton
                    // servi par le cas ; requêtes signées (`signature`) par la clé d'essai
                    Some("application") => {
                        let app =
                            case_app(&world, &connector, &case, &mut apps, &mut signing).await;
                        let params = ConnectionCreateParams {
                            tenant: TENANT.into(),
                            connector: connector.clone(),
                            auth_mode: "oauth2_client_credentials".into(),
                            label: format!("{connector} d'essai"),
                            app: Some(app),
                            config: Some(lyxal_surreal::SurrealValue::into_value(
                                case.get("config").cloned().unwrap_or(json!({})),
                            )),
                            ..Default::default()
                        };
                        let created = if case["credentials"]["parts"].is_object() {
                            world
                                .connections()
                                .create_with_credentials(&user, params, case_parts(&case))
                                .await
                                .expect("connexion d'application à parties")
                        } else {
                            user.connection_create(params)
                                .await
                                .expect("connexion d'application")
                        };
                        world
                            .bench
                            .store
                            .connection_activate(lyxal_connect::models::ConnectionActivateParams {
                                connection: created.id.to_sql(),
                                ..Default::default()
                            })
                            .await
                            .expect("activation");
                        let path = case["token"]["request"]["path"]
                            .as_str()
                            .expect("chemin du point de jeton")
                            .to_string();
                        world.provider.reply(
                            &path,
                            Reply::json(
                                u16::try_from(
                                    case["token"]["response"]["status"]
                                        .as_u64()
                                        .expect("statut"),
                                )
                                .expect("statut"),
                                case["token"]["response"]["body"].clone(),
                            ),
                        );
                        token = Some((world.provider.received(&path).len(), path));
                        created.id.to_sql()
                    }
                    Some("oauth") => {
                        let scopes: Vec<&str> = case["scopes"]
                            .as_array()
                            .expect("portées")
                            .iter()
                            .filter_map(Value::as_str)
                            .collect();
                        // Adresse de base à étiquettes (Lucca) : valeurs du cas. Le jeton
                        // client_credentials d'une connexion d'application est rejoué comme un
                        // jeton OAuth rangé (demande au point de jeton : tests/it/addresses.rs)
                        let made = world
                            .oauth_connection_at(
                                &key,
                                &connector,
                                &scopes,
                                "jeton-essai",
                                &default_address(
                                    &connector,
                                    case.get("config").unwrap_or(&json!({})),
                                ),
                            )
                            .await;
                        // En-têtes secrets joints au jeton délégué (`credentials.parts`) :
                        // application dont le secret porte aussi les parties
                        if let Some(parts) = case["credentials"]["parts"].as_object() {
                            let mut secret = json!({ "client_secret": "secret-client" });
                            for (name, part) in parts {
                                secret[name] = part.clone();
                            }
                            let app = crate::addresses::app_with_secret(
                                &world,
                                &connector,
                                &format!("client-{key}"),
                                json!({}),
                                &secret,
                            )
                            .await;
                            run(
                                &world.bench.client,
                                &format!("UPDATE {made} SET app = {app};"),
                            )
                            .await;
                        }
                        // Requêtes signées (`signature`) : application de l'installation dont
                        // la clé de signature d'essai est rangée, donnée à la connexion
                        if case.get("signature").is_some() {
                            let app =
                                case_app(&world, &connector, &case, &mut apps, &mut signing).await;
                            run(
                                &world.bench.client,
                                &format!("UPDATE {made} SET app = {app};"),
                            )
                            .await;
                        }
                        // Adresse choisie par la personne (`destination: user_chosen`)
                        if let Some(base_url) = case["config"]["base_url"].as_str() {
                            run(
                                &world.bench.client,
                                &format!(
                                    "UPDATE {made} SET config = {};",
                                    json!({ "base_url": base_url })
                                ),
                            )
                            .await;
                        }
                        made
                    }
                    _ if case["auth_mode"].as_str() == Some("none") => {
                        world
                            .open_connection(
                                &user,
                                &connector,
                                case.get("config").cloned().unwrap_or(json!({})),
                            )
                            .await
                    }
                    _ => {
                        let credentials = match case["auth_mode"].as_str() {
                            Some("api_key_header" | "api_key_query") => {
                                StaticCredentials::ApiKey(secret("cle-essai"))
                            }
                            // Identifiant et mot de passe des cas d'un moyen `basic` (generate.py)
                            Some("basic") => StaticCredentials::Basic {
                                username: "identifiant-essai".to_string(),
                                password: secret("mot-de-passe-essai"),
                            },
                            // Parties saisies du cas (`credentials.parts`)
                            Some("session" | "composite_key" | "body_key") => case_parts(&case),
                            _ => StaticCredentials::Bearer(secret("jeton-essai")),
                        };
                        world
                            .static_connection(
                                &user,
                                &connector,
                                case["auth_mode"].as_str().unwrap_or("bearer"),
                                credentials,
                                case.get("config").cloned().unwrap_or(json!({})),
                            )
                            .await
                    }
                };
                if !fresh {
                    reused.insert(reuse, made.clone());
                }
                made
            };
            let path = case["request"]["path"]
                .as_str()
                .expect("chemin")
                .to_string();
            let response = &case["response"];
            let mut reply = Reply::json(
                u16::try_from(response["status"].as_u64().expect("statut")).expect("statut"),
                response.get("body").cloned().unwrap_or(Value::Null),
            );
            // Corps servi tel quel (`text` : réponse en plusieurs parties)
            if let Some(text) = response.get("text") {
                reply.body = text.as_str().expect("texte").to_string();
            }
            for (header, value) in response
                .get("headers")
                .and_then(Value::as_object)
                .into_iter()
                .flatten()
            {
                reply = reply.header(header, value.as_str().expect("texte"));
            }
            // Réponse servie à chaque essai attendu (`requests` : reprises du transport, 1 par défaut)
            let requests = case
                .get("requests")
                .and_then(Value::as_u64)
                .map_or(1, |n| usize::try_from(n).expect("essais"));
            // Appel de connexion d'un jeton de session (`login` : requête attendue, réponse servie)
            let login = case.get("login").map(|login| {
                let path = login["request"]["path"]
                    .as_str()
                    .expect("chemin")
                    .to_string();
                world.provider.reply(
                    &path,
                    Reply::json(
                        u16::try_from(login["response"]["status"].as_u64().expect("statut"))
                            .expect("statut"),
                        login["response"]["body"].clone(),
                    ),
                );
                (world.provider.received(&path).len(), path)
            });
            let before = world.provider.received(&path).len();
            for _ in 0..requests {
                world.provider.reply(&path, reply.clone());
            }
            // Contenu servi après la redirection du cas (`redirect` : adresse suivie, réponse)
            let redirect = case.get("redirect").map(|redirect| {
                let path = redirect["request"]["path"]
                    .as_str()
                    .expect("chemin")
                    .to_string();
                let response = &redirect["response"];
                let mut reply = Reply::json(200, response["body"].clone());
                for (header, value) in response["headers"].as_object().into_iter().flatten() {
                    reply = reply.header(header, value.as_str().expect("texte"));
                }
                world.provider.reply(&path, reply);
                (world.provider.received(&path).len(), path)
            });
            let mut call = request(
                &connection,
                &format!("{connector}@0/{operation}"),
                case["input"].clone(),
            );
            call.max_pages = Some(1);
            // Page suivante demandée (`page` : `next` du cas précédent)
            call.page = case.get("page").cloned();
            let outcome = world.client.execute(&user, call).await;
            let seen = world.provider.received(&path);
            assert_eq!(
                seen.len(),
                before + requests,
                "{name} : {requests} requête(s) attendue(s) ({:?})",
                outcome
                    .as_ref()
                    .err()
                    .map(|e| (e.code(), e.details.clone()))
            );
            check_recorded(&name, &case, &seen[before]);
            // Signature HTTP de la requête (`signature` : identifiant de la clé et composants
            // signés attendus), vérifiée par la clé publique de la clé d'essai
            if let Some(signature) = case.get("signature") {
                crate::signed::verify(
                    &seen[before],
                    signature["key_id"].as_str().expect("identifiant"),
                    signature["headers"].as_str().expect("composants"),
                );
            }
            if let Some((before, path)) = redirect {
                let seen = world.provider.received(&path);
                assert_eq!(seen.len(), before + 1, "{name} : une redirection suivie");
                check_recorded(
                    &format!("{name} (redirection)"),
                    &case["redirect"],
                    &seen[before],
                );
                assert_eq!(
                    seen[before].header("authorization"),
                    None,
                    "{name} : le jeton ne suit jamais la redirection"
                );
            }
            if let Some((before, path)) = login {
                let seen = world.provider.received(&path);
                assert_eq!(seen.len(), before + 1, "{name} : un appel de connexion");
                check_recorded(
                    &format!("{name} (connexion)"),
                    &case["login"],
                    &seen[before],
                );
            }
            if let Some((before, path)) = token {
                let seen = world.provider.received(&path);
                assert_eq!(seen.len(), before + 1, "{name} : une demande de jeton");
                check_recorded(&format!("{name} (jeton)"), &case["token"], &seen[before]);
                // La demande de jeton n'est jamais signée
                assert_eq!(seen[before].header("signature"), None, "{name} (jeton)");
                // La demande de jeton ne porte aucun en-tête joint
                for header in case["request"]["headers"]
                    .as_object()
                    .into_iter()
                    .flat_map(|headers| headers.keys())
                    .filter(|header| {
                        !matches!(header.as_str(), "accept" | "authorization" | "content-type")
                    })
                {
                    assert_eq!(
                        seen[before].header(header),
                        None,
                        "{name} (jeton) : en-tête {header}"
                    );
                }
            }
            match (case.get("output"), case.get("error")) {
                (Some(output), _) => {
                    let got = outcome
                        .unwrap_or_else(|error| panic!("{name} : {error} {:?}", error.details));
                    assert_eq!(&got.output, output, "{name} : sortie");
                    assert_eq!(
                        got.next.as_ref(),
                        case.get("next"),
                        "{name} : page suivante"
                    );
                }
                (None, Some(code)) => {
                    let error = outcome.expect_err(&name);
                    assert_eq!(
                        error.code(),
                        code.as_str().expect("code"),
                        "{name} : erreur"
                    );
                    // Code du fournisseur attendu (`provider_code` : type d'un rejet GraphQL)
                    if let Some(provider) = case.get("provider_code") {
                        assert_eq!(
                            &error.details["provider_code"], provider,
                            "{name} : code du fournisseur"
                        );
                    }
                }
                _ => panic!("{name} : sortie ou erreur attendue"),
            }
            played += 1;
        }
    }
    assert!(played >= group.len(), "cas enregistrés : {played}");
}

/// Parties saisies d'un cas (`credentials.parts`).
/// Application de l'installation du connecteur d'un cas, au client `client-essai` (identifiant
/// de la clé d'une signature, valeur d'un champ supplémentaire de la demande de jeton) : créée
/// une fois par connecteur ; sa clé de signature d'essai est rangée au premier cas signé.
async fn case_app(
    world: &World,
    connector: &str,
    case: &Value,
    apps: &mut std::collections::HashMap<String, String>,
    signing: &mut std::collections::HashSet<String>,
) -> String {
    let app = match apps.get(connector) {
        Some(app) => app.clone(),
        None => {
            let app = crate::addresses::app(world, connector, "client-essai", json!({})).await;
            apps.insert(connector.to_string(), app.clone());
            app
        }
    };
    if let Some(signature) = case.get("signature") {
        assert_eq!(signature["key_id"], "client-essai", "{connector} : clé");
        if signing.insert(connector.to_string()) {
            crate::signed::store_signing_key(world, &app).await;
        }
    }
    app
}

fn case_parts(case: &Value) -> StaticCredentials {
    StaticCredentials::Composite(
        case["credentials"]["parts"]
            .as_object()
            .expect("parties du cas")
            .iter()
            .map(|(name, value)| (name.clone(), secret(value.as_str().expect("texte"))))
            .collect(),
    )
}

/// Motifs de vrais jetons à ne jamais trouver dans un cas enregistré.
fn regex_free_patterns() -> Vec<&'static str> {
    vec![
        "sk_live_",
        "sk_test_",
        "rk_live_",
        "rk_test_",
        "xoxb-",
        "xoxp-",
        "ya29.",
        "eyJ",
        "EwB",
        "ghp_",
        "gho_",
        "ghu_",
        "ghs_",
        "ghr_",
        "github_pat_",
        "ntn_",
        "xkeysib-",
        "xsmtpsib-",
        "pat-na1-",
        "pat-eu1-",
        "\"EAA",
        "whsec_",
        "ory_at_",
        "ory_rt_",
        "shpat_",
        "shpca_",
        "shppa_",
        "shpss_",
        // identifiant de clé d'accès AWS (adresse présignée d'un exemple)
        "AKIA",
    ]
}
