//! Module `lyxal_connect` pour `lyxal_runtime`.
//!
//! Ses ressources SurrealQL sont installées par le runtime depuis le manifeste. Les paquets de
//! connecteurs n'y figurent pas : ils sont embarqués ici en liasses compressées (`build.rs`,
//! décision L46), **annoncés** par le hook `install` (`fn::connect_catalog_announce`),
//! **enregistrés** au catalogue un par un par la tâche `connect.catalog_install`
//! ([`crate::PackageRegistry`], sans rien installer, décision L36) et installés à l'activation
//! par [`crate::DefinitionInstaller`] (même chemin que la publication à chaud). Le hook crée aussi
//! les planifications des tâches de fond ([`crate::tasks::ensure_schedules`]) ; sa durée ne dépend
//! pas de la taille du catalogue. Un nœud qui démarre pendant l'enregistrement relance la tâche
//! (reprise après un arrêt). Hébergé par `lyxal-server`.

use async_trait::async_trait;
use lyxal_runtime::descriptor::{ModuleDescriptor, ModuleDescriptorBuilder};
use lyxal_runtime::types::ModuleId;
use lyxal_runtime::{LyxalModule, ModuleContext, RuntimeError};
use surrealdb::engine::any::Any;
use surrealdb::Surreal;

use lyxal_scheduler::{SchedulerClient, SchedulerStore};

use crate::error::ConnectError;
use crate::models::{CatalogAnnounceParams, CatalogPackage, CatalogStatusParams};
use crate::store::ConnectStore;
use crate::MODULE_ID;

/// Paquet de connecteur embarqué dans le binaire : liasse compressée de `connectors/<id>/`.
#[derive(Debug, Clone, Copy)]
pub struct EmbeddedPackage {
    /// Identifiant (nom du répertoire `connectors/<id>/`).
    pub id: &'static str,
    /// Liasse : objet JSON `{ <chemin>: <texte> }` compressé (deflate).
    pub bundle: &'static [u8],
}

impl EmbeddedPackage {
    /// Empreinte SHA-256 de la liasse compressée (hexadécimal), sans la décompresser : compare
    /// ce binaire à l'annonce de la release.
    pub fn digest(&self) -> String {
        lyxal_crypto::hash::sha256_hex(self.bundle)
    }
}

macro_rules! embedded {
    ($id:literal) => {
        EmbeddedPackage {
            id: $id,
            bundle: include_bytes!(concat!(env!("OUT_DIR"), "/connectors/", $id, ".bundle")),
        }
    };
}

/// Connecteur d'essai (jamais appelé chez un vrai service) : installé par les essais seulement.
pub const TEST_ECHO: EmbeddedPackage = embedded!("test_echo");
/// Connecteur d'essai des adresses paramétrées et de GraphQL (boutique fictive
/// `{shop}.shop.lyxal.test`, jamais appelée chez un vrai service) : installé par les essais seulement.
pub const TEST_SHOP: EmbeddedPackage = embedded!("test_shop");
/// Connecteur d'essai du choix fermé d'hôtes par connexion (lot M4 : régions `us`, `eu`, `au`, un
/// hôte d'appel et un hôte de comptes chacune, jamais appelés chez un vrai service) : installé par
/// les essais seulement.
pub const TEST_REGION: EmbeddedPackage = embedded!("test_region");
/// Connecteur d'essai des authentifications du catalogue (PR A7 : installation d'application
/// GitHub, clé composée, signature AWS SigV4 ; hôte `api.auth.lyxal.test`, jamais appelé chez un
/// vrai service) : installé par les essais seulement.
pub const TEST_AUTH: EmbeddedPackage = embedded!("test_auth");
/// Connecteur d'essai de la chaîne de génération (PR G1 : paquet écrit par
/// `scripts/connect/generate.py` depuis la description OpenAPI d'essai
/// `tests/fixtures/openapi/test_openapi.json` ; hôte `api.atelier.lyxal.test`, jamais appelé chez
/// un vrai service) : installé par les essais seulement.
pub const TEST_OPENAPI: EmbeddedPackage = embedded!("test_openapi");
/// Connecteur d'essai de l'entrée GraphQL du générateur (PR G2 : paquet écrit par
/// `scripts/connect/generate.py` depuis le schéma d'essai
/// `tests/fixtures/graphql/test_graphql.graphql` ; hôte `api.vitrine.lyxal.test`, jamais appelé
/// chez un vrai service) : installé par les essais seulement.
pub const TEST_GRAPHQL: EmbeddedPackage = embedded!("test_graphql");
/// Connecteur d'essai de l'entrée Google Discovery du générateur (PR G2 : paquet écrit depuis le
/// document d'essai `tests/fixtures/discovery/test_discovery.json` ; hôte
/// `api.agenda.lyxal.test`, jamais appelé chez un vrai service) : installé par les essais
/// seulement.
pub const TEST_DISCOVERY: EmbeddedPackage = embedded!("test_discovery");
/// Connecteur d'essai de l'entrée Dropbox Stone du générateur (PR G2 : paquet écrit depuis les
/// fichiers d'essai `tests/fixtures/stone/test_stone/` ; hôte `api.coffre.lyxal.test`, jamais
/// appelé chez un vrai service) : installé par les essais seulement.
pub const TEST_STONE: EmbeddedPackage = embedded!("test_stone");
/// Connecteur HTTP générique (adresse choisie par une personne, contrôle SSRF complet).
pub const HTTP: EmbeddedPackage = embedded!("http");
/// Connecteur Google (Agenda, Drive, Gmail).
pub const GOOGLE: EmbeddedPackage = embedded!("google");
/// Connecteur Microsoft Graph (Outlook, agenda, OneDrive).
pub const MICROSOFT: EmbeddedPackage = embedded!("microsoft");
/// Connecteur Slack.
pub const SLACK: EmbeddedPackage = embedded!("slack");
/// Connecteur Stripe.
pub const STRIPE: EmbeddedPackage = embedded!("stripe");
/// Connecteur GitHub (API REST, application GitHub, webhooks).
pub const GITHUB: EmbeddedPackage = embedded!("github");
/// Connecteur Notion.
pub const NOTION: EmbeddedPackage = embedded!("notion");
/// Connecteur Dropbox.
pub const DROPBOX: EmbeddedPackage = embedded!("dropbox");
/// Connecteur Brevo (courriels et SMS transactionnels, marketing, CRM).
pub const BREVO: EmbeddedPackage = embedded!("brevo");
/// Connecteur HubSpot (CRM, marketing, CMS, commerce).
pub const HUBSPOT: EmbeddedPackage = embedded!("hubspot");
/// Connecteur WhatsApp Business (API Cloud de Meta).
pub const WHATSAPP: EmbeddedPackage = embedded!("whatsapp");
/// Connecteur Qonto (banque : comptes, transactions, virements, cartes, facturation).
pub const QONTO: EmbeddedPackage = embedded!("qonto");
/// Connecteur Pennylane (comptabilité, facturation, journaux de changements).
pub const PENNYLANE: EmbeddedPackage = embedded!("pennylane");
/// Connecteur Shopify (API GraphQL d'administration, par boutique).
pub const SHOPIFY: EmbeddedPackage = embedded!("shopify");
/// Connecteur PayFit (paie et ressources humaines : entreprise, collaborateurs, contrats,
/// absences, bulletins).
pub const PAYFIT: EmbeddedPackage = embedded!("payfit");
/// Connecteur Lucca (ressources humaines : organisation, collaborateurs, contrats, référentiels,
/// webhooks), par compte Lucca.
pub const LUCCA: EmbeddedPackage = embedded!("lucca");
/// Connecteur Yousign (signature électronique, cachet électronique, vérifications), production ou
/// bac à sable.
pub const YOUSIGN: EmbeddedPackage = embedded!("yousign");
/// Connecteur Dropcontact (enrichissement et nettoyage de contacts B2B).
pub const DROPCONTACT: EmbeddedPackage = embedded!("dropcontact");
/// Connecteur INSEE Sirene (répertoire des entreprises et des établissements, API Sirene 3.11).
pub const INSEE_SIRENE: EmbeddedPackage = embedded!("insee_sirene");
/// Connecteur Recherche d'entreprises (DINUM : entreprises et établissements, sans compte).
pub const RECHERCHE_ENTREPRISES: EmbeddedPackage = embedded!("recherche_entreprises");
/// Connecteur API Géo (DINUM : communes, intercommunalités, départements, régions, sans
/// compte).
pub const API_GEO: EmbeddedPackage = embedded!("api_geo");
/// Connecteur de la Géoplateforme de l'IGN (géocodage de la Base adresse nationale,
/// autocomplétion, recherche, sans compte).
pub const GEOPLATEFORME: EmbeddedPackage = embedded!("geoplateforme");
/// Connecteur API Carto de l'IGN (cadastre, codes postaux, urbanisme, limites administratives,
/// espaces naturels, registre parcellaire graphique, sans compte).
pub const API_CARTO: EmbeddedPackage = embedded!("api_carto");
/// Connecteur des jours fériés en France, par zone et par année (sans compte).
pub const JOURS_FERIES: EmbeddedPackage = embedded!("jours_feries");
/// Connecteur du portail Opendatasoft du BODACC (DILA, sans compte).
pub const BODACC: EmbeddedPackage = embedded!("bodacc");
/// Connecteur du portail Opendatasoft du BOAMP (DILA, sans compte).
pub const BOAMP: EmbeddedPackage = embedded!("boamp");
/// Connecteur du portail Opendatasoft des données du Journal officiel (associations, BALO ;
/// DILA, sans compte).
pub const JOURNAL_OFFICIEL: EmbeddedPackage = embedded!("journal_officiel");
/// Connecteur du portail Opendatasoft de l'Annuaire de l'administration (DILA, sans compte).
pub const ANNUAIRE_ADMINISTRATION: EmbeddedPackage = embedded!("annuaire_administration");
/// Connecteur du portail Opendatasoft des données ouvertes de l'Urssaf (sans compte).
pub const OPEN_URSSAF: EmbeddedPackage = embedded!("open_urssaf");
/// Connecteur du portail Opendatasoft du ministère de l'Économie (sans compte).
pub const DATA_ECONOMIE: EmbeddedPackage = embedded!("data_economie");
/// Connecteur du portail Opendatasoft de l'information financière réglementée (sans compte).
pub const INFO_FINANCIERE: EmbeddedPackage = embedded!("info_financiere");
/// Connecteur de l'instance Data Fair de l'ADEME (RGE, DPE ; sans compte).
pub const DATA_ADEME: EmbeddedPackage = embedded!("data_ademe");
/// Connecteur de l'instance Data Fair de La Poste (codes postaux ; sans compte).
pub const DATA_LAPOSTE: EmbeddedPackage = embedded!("data_laposte");
/// Connecteur Mon entreprise de l'Urssaf (règles et simulations publicodes, sans compte).
pub const MON_ENTREPRISE: EmbeddedPackage = embedded!("mon_entreprise");
/// Connecteur du Référentiel national des bâtiments (bâtiments par identifiant RNB, adresse,
/// parcelle, point ou forme, OGC API Features ; lectures sans compte).
pub const RNB: EmbeddedPackage = embedded!("rnb");
/// Connecteur de l'API Apprentissage (La bonne alternance : offres et formations en alternance,
/// certifications, organismes ; clé d'API en Bearer).
pub const LA_BONNE_ALTERNANCE: EmbeddedPackage = embedded!("la_bonne_alternance");
/// Connecteur Judilibre de la Cour de cassation (décisions de justice en accès ouvert ; PISTE,
/// clé d'API dans l'en-tête KeyId, environnement en étiquette d'adresse).
pub const JUDILIBRE: EmbeddedPackage = embedded!("judilibre");
/// Connecteur Légifrance de la DILA (codes, lois, Journal officiel, conventions collectives,
/// jurisprudence ; PISTE, connexion d'application OAuth 2.0).
pub const LEGIFRANCE: EmbeddedPackage = embedded!("legifrance");
/// Connecteur Melodi de l'Insee (catalogue et données des jeux de données, séries par idBank ;
/// sans compte).
pub const INSEE_MELODI: EmbeddedPackage = embedded!("insee_melodi");
/// Connecteur des séries chronologiques de l'Insee (BDM : indices et séries par idBank ou par
/// regroupement, réponses SDMX-ML en texte ; sans compte).
pub const INSEE_SERIES: EmbeddedPackage = embedded!("insee_series");
/// Connecteur des métadonnées de l'Insee (code officiel géographique, nomenclatures, concepts,
/// structures ; sans compte).
pub const INSEE_METADONNEES: EmbeddedPackage = embedded!("insee_metadonnees");
/// Connecteur Webstat de la Banque de France (séries statistiques, portail Opendatasoft ; clé
/// d'API dans le paramètre apikey).
pub const WEBSTAT: EmbeddedPackage = embedded!("webstat");
/// Connecteur de la Base de données nationale des bâtiments du CSTB (API BDNB Open : tables par
/// groupe de bâtiments, référentiels, métadonnées ; sans compte).
pub const BDNB: EmbeddedPackage = embedded!("bdnb");
/// Connecteur Axonaut (API v2 : sociétés, devis, commandes, factures, dépenses, projets,
/// tickets ; clé d'API dans l'en-tête userApiKey).
pub const AXONAUT: EmbeddedPackage = embedded!("axonaut");
/// Connecteur Sellsy (API v2 : sociétés, devis, commandes, factures, avoirs, paiements,
/// abonnements, comptabilité ; OAuth 2.0 avec PKCE ou connexion d'application).
pub const SELLSY: EmbeddedPackage = embedded!("sellsy");
/// Connecteur Abby (API publique : devis, factures, acomptes, avoirs, catalogue, contacts, livres
/// des recettes et des achats, factures électroniques reçues ; clé d'API en Bearer).
pub const ABBY: EmbeddedPackage = embedded!("abby");
/// Connecteur Factorial (API 2026-10-01 : salariés, contrats, absences, temps de travail, paie,
/// recrutement, dépenses, finance, projets ; OAuth 2.0 avec PKCE ou clé d'API dans l'en-tête
/// x-api-key).
pub const FACTORIAL: EmbeddedPackage = embedded!("factorial");
/// Connecteur Taleez (recrutement : offres d'emploi, candidats, candidatures, viviers ; clé
/// secrète dans l'en-tête X-taleez-api-secret).
pub const TALEEZ: EmbeddedPackage = embedded!("taleez");
/// Connecteur de l'API Tiers de prestation de l'Urssaf (avance immédiate de crédit d'impôt des
/// services à la personne : particuliers, demandes de paiement ; connexion d'application).
pub const URSSAF_TIERS_PRESTATION: EmbeddedPackage = embedded!("urssaf_tiers_prestation");
/// Connecteur SumUp (encaissement : paiements en ligne, transactions et remboursements,
/// versements, reçus, lecteurs de carte, clients, membres et rôles ; clé d'API ou OAuth 2.0).
pub const SUMUP: EmbeddedPackage = embedded!("sumup");
/// Connecteur HelloAsso (API v5 : formulaires, commandes, articles vendus, paiements, paiement
/// Checkout, annuaire des associations ; connexion d'application ou OAuth 2.0 avec PKCE).
pub const HELLOASSO: EmbeddedPackage = embedded!("helloasso");
/// Connecteur Spendesk (gestion des dépenses : pièces de dépense, règlements, fournisseurs,
/// factures, bons de commande, cartes, plan comptable ; clé d'API en connexion d'application ou
/// OAuth 2.0 avec PKCE).
pub const SPENDESK: EmbeddedPackage = embedded!("spendesk");
/// Connecteur Swan (banque, API GraphQL « Partner » : comptes, titulaires, membres, cartes,
/// virements, prélèvements, encaissements, consentements ; jeton de projet en connexion
/// d'application ou jeton d'utilisateur OAuth 2.0 ; environnement en étiquette d'adresse).
pub const SWAN: EmbeddedPackage = embedded!("swan");
/// Connecteur Evoliz (facturation : clients, devis, commandes, factures, avoirs, acomptes,
/// paiements, achats, banque, caisses, journaux comptables, facturation électronique par la
/// plateforme agréée ; jeton de session rendu par un appel de connexion avec la clé publique et
/// la clé secrète).
pub const EVOLIZ: EmbeddedPackage = embedded!("evoliz");
/// Connecteur Alma (paiement en plusieurs fois et différé : paiements, remboursements,
/// éligibilité, commandes ; clé d'API envoyée sous le préfixe `Alma-Auth`).
pub const ALMA: EmbeddedPackage = embedded!("alma");
/// Connecteur du Registre national des entreprises de l'INPI (lectures : entreprises, actes,
/// comptes annuels ; jeton de session rendu par un appel de connexion avec l'identifiant et le
/// mot de passe du compte).
pub const INPI_RNE: EmbeddedPackage = embedded!("inpi_rne");
/// Connecteur Chorus Pro (factures adressées au secteur public, AIFE, par le portail PISTE :
/// dépôt, recherche, consultation et traitement des factures ; jeton OAuth 2.0 de l'application
/// PISTE et en-tête secret `cpro-account` du compte technique).
pub const CHORUS_PRO: EmbeddedPackage = embedded!("chorus_pro");
/// Connecteur Bridge (agrégation bancaire et paiements : utilisateurs, connexions bancaires,
/// comptes, transactions, liens et demandes de paiement ; identifiants de l'application en
/// en-têtes, joints au jeton d'un utilisateur rendu par un appel de connexion).
pub const BRIDGE: EmbeddedPackage = embedded!("bridge");
/// Connecteur Procore (gestion de chantier : projets, annuaire, documents, demandes
/// d'information (RFI), plans, observations, liste de réserves, journal de chantier, photos,
/// tâches, budget ; OAuth 2.0 ou compte de service en connexion d'application).
pub const PROCORE: EmbeddedPackage = embedded!("procore");
/// Connecteur Inqom (comptabilité : comptes, journaux, exercices, écritures, lignes d'écriture,
/// balances, lettrages, cabinets et dossiers comptables ; OAuth 2.0).
pub const INQOM: EmbeddedPackage = embedded!("inqom");
/// Connecteur Sendcloud (expédition : expéditions et étiquettes, retours, enlèvements, points
/// relais, commandes, options et tarifs, règles d'expédition, assistance ; connexion d'application
/// OAuth 2.0 ou clés de l'intégration en Basic).
pub const SENDCLOUD: EmbeddedPackage = embedded!("sendcloud");
/// Connecteur Boxtal (expédition : points de proximité, commandes d'expédition, suivi et
/// documents ; clés de l'application en Basic).
pub const BOXTAL: EmbeddedPackage = embedded!("boxtal");
/// Connecteur Weezevent (billetterie WeezTicket, contrôle d'accès WeezAccess et paiement sans
/// espèces WeezPay ; connexion d'application OAuth 2.0).
pub const WEEZEVENT: EmbeddedPackage = embedded!("weezevent");
/// Connecteur Fintecture (paiement par virement : sessions de paiement, demandes de paiement,
/// remboursements, reversements et transactions ; jeton d'application OAuth 2.0 et signature
/// HTTP de chaque requête par la clé privée de l'application).
pub const FINTECTURE: EmbeddedPackage = embedded!("fintecture");
/// Connecteur Ringover (téléphonie d'entreprise : équipe, utilisateurs et numéros, journal et
/// suivi des appels, campagnes, contacts, conversations et SMS, WhatsApp, analyses Empower,
/// réunions ; clé d'API posée telle quelle dans l'en-tête `Authorization`, région en étiquette
/// d'adresse).
pub const RINGOVER: EmbeddedPackage = embedded!("ringover");
/// Connecteur iAdvize (messagerie conversationnelle, API GraphQL : projets, conversations closes,
/// visiteurs, utilisateurs et compétences, distribution, bases de connaissances, messages
/// sortants ; moyen `session` par adresse électronique et mot de passe d'un utilisateur).
pub const IADVIZE: EmbeddedPackage = embedded!("iadvize");
/// Connecteur Scaleway (hébergeur : stockage bloc, DNS, IAM, IPAM, Kubernetes, répartiteurs de
/// charge, bases de données, catalogue d'images, passerelles publiques, registre de conteneurs,
/// courriels transactionnels, VPC et facturation ; clé d'API dans l'en-tête `X-Auth-Token`).
pub const SCALEWAY: EmbeddedPackage = embedded!("scaleway");
/// Connecteur Infomaniak (hébergeur : compte et équipes, noms de domaine, zones DNS, service de
/// courrier, hébergement web, Public Cloud et Swiss Backup ; jeton d'API en `Bearer`).
pub const INFOMANIAK: EmbeddedPackage = embedded!("infomaniak");
/// Connecteur OVHcloud (hébergeur, API v1 du point d'accès Europe : noms de domaine, zones DNS
/// et VPS ; compte de service OAuth 2.0 `client_credentials`, sans la signature propre de l'API).
pub const OVHCLOUD: EmbeddedPackage = embedded!("ovhcloud");
/// Connecteur Agorapulse (réseaux sociaux : organisations, espaces et profils, rapports,
/// publications, boîte de réception et veille ; clé d'API dans l'en-tête `x-api-key`).
pub const AGORAPULSE: EmbeddedPackage = embedded!("agorapulse");
/// Connecteur Mailjet (courriel : envoi, messages et événements, statistiques, contacts, listes
/// et segments, gabarits, campagnes, expéditeurs ; clé d'API et clé secrète en `Basic`).
pub const MAILJET: EmbeddedPackage = embedded!("mailjet");
/// Connecteur Front (boîte de réception partagée : conversations, messages, contacts, boîtes
/// et canaux, base de connaissances, gabarits, équipe ; jeton d'API en `Bearer` ou OAuth 2.0).
pub const FRONT: EmbeddedPackage = embedded!("front");
/// Connecteur lemlist (prospection multicanale : campagnes, séquences, prospects, contacts,
/// entreprises, boîte de réception, désabonnements, enrichissement, agents de signaux et
/// délivrabilité ; clé d'API en `Basic`, nom d'utilisateur vide).
pub const LEMLIST: EmbeddedPackage = embedded!("lemlist");
/// Connecteur Algolia (recherche hébergée : API Search et Recommend de l'application — recherche,
/// enregistrements, index, réglages, synonymes, règles, dictionnaires, recommandations ;
/// identifiant de l'application et clé d'API en deux en-têtes).
pub const ALGOLIA: EmbeddedPackage = embedded!("algolia");
/// Connecteur Livestorm (webinaires : événements, sessions, participants, questions, messages et
/// enregistrements, équipe ; documents JSON:API ; jeton d'API posé tel quel ou OAuth 2.0).
pub const LIVESTORM: EmbeddedPackage = embedded!("livestorm");
/// Connecteur Ankorstore (place de marché de gros, côté marque : catalogue, prix, stocks,
/// imports, commandes, expéditions, codes promotionnels et versements ; documents JSON:API ;
/// connexion d'application OAuth 2.0).
pub const ANKORSTORE: EmbeddedPackage = embedded!("ankorstore");
/// Connecteur Asana (travail en équipe : tâches, projets, portefeuilles, objectifs, champs
/// personnalisés, équipes et espaces de travail ; jeton d'accès ou OAuth 2.0).
pub const ASANA: EmbeddedPackage = embedded!("asana");
/// Connecteur ClickUp (travail en équipe : espaces, dossiers, listes, tâches, commentaires,
/// objectifs, temps passé et vues ; jeton d'API posé tel quel ou OAuth 2.0).
pub const CLICKUP: EmbeddedPackage = embedded!("clickup");
/// Connecteur Calendly (prise de rendez-vous : types, disponibilités, rendez-vous, invités,
/// contacts et organisation ; jeton d'accès personnel ou OAuth 2.0).
pub const CALENDLY: EmbeddedPackage = embedded!("calendly");
/// Connecteur Todoist (tâches, projets, sections, commentaires, étiquettes, rappels et espaces de
/// travail, API v1 ; jeton d'API ou OAuth 2.0).
pub const TODOIST: EmbeddedPackage = embedded!("todoist");
/// Connecteur Trello (tableaux, listes, cartes, checklists, membres et espaces de travail ; clé
/// d'API et jeton de la personne réunis dans un en-tête).
pub const TRELLO: EmbeddedPackage = embedded!("trello");
/// Connecteur Discord (serveurs d'un robot : salons, messages, membres, rôles, modération et
/// commandes ; jeton de robot, ou OAuth 2.0 pour l'identité d'une personne).
pub const DISCORD: EmbeddedPackage = embedded!("discord");
/// Connecteur Mailchimp Marketing (audiences, campagnes, automatisations, modèles, boutiques et
/// rapports ; clé d'API ou OAuth 2.0, centre de données en étiquette d'adresse).
pub const MAILCHIMP: EmbeddedPackage = embedded!("mailchimp");
/// Connecteur Webflow (sites, CMS, pages, formulaires, fichiers, boutique et mesures ; jeton de
/// site ou OAuth 2.0).
pub const WEBFLOW: EmbeddedPackage = embedded!("webflow");
/// Connecteur Zoom (réunions, webinaires, enregistrements, rapports, utilisateurs, groupes et
/// téléphonie ; OAuth 2.0).
pub const ZOOM: EmbeddedPackage = embedded!("zoom");
/// Connecteur monday.com (espaces de travail, tableaux, colonnes, éléments, mises à jour et
/// documents, API GraphQL ; jeton d'API posé tel quel ou OAuth 2.1).
pub const MONDAY: EmbeddedPackage = embedded!("monday");
/// Connecteur Typeform (formulaires, traductions, thèmes, images, espaces de travail et réponses ;
/// jeton personnel ou OAuth 2.0).
pub const TYPEFORM: EmbeddedPackage = embedded!("typeform");
/// Connecteur Airtable (enregistrements, commentaires, tables, champs, vues, accès et webhooks ;
/// jeton personnel ou OAuth 2.0).
pub const AIRTABLE: EmbeddedPackage = embedded!("airtable");
/// Connecteur Jotform (formulaires, questions, réponses, étiquettes et rapports ; clé d'API dans
/// l'en-tête APIKEY, région en étiquette d'adresse).
pub const JOTFORM: EmbeddedPackage = embedded!("jotform");
/// Connecteur ActiveCampaign (contacts, listes, campagnes, automatisations, affaires, comptes et
/// boutiques ; clé d'API, compte en étiquette d'adresse).
pub const ACTIVECAMPAIGN: EmbeddedPackage = embedded!("activecampaign");
/// Connecteur QuickBooks Online (clients, fournisseurs, ventes, achats, articles et comptes, écrit à
/// la main ; OAuth 2.0, entreprise en étiquette d'adresse).
pub const QUICKBOOKS: EmbeddedPackage = embedded!("quickbooks");
/// Connecteur Zendesk (tickets, personnes, organisations, groupes, champs, règles et recherche ;
/// clé d'API, jeton ou OAuth 2.0, sous-domaine en étiquette d'adresse).
pub const ZENDESK: EmbeddedPackage = embedded!("zendesk");
/// Connecteur Twilio (messages, appels, conférences, enregistrements, numéros, vérification et
/// recherche d'un numéro ; clé d'API en Basic, compte en étiquette d'adresse).
pub const TWILIO: EmbeddedPackage = embedded!("twilio");
/// Connecteur MailerLite (abonnés, groupes, segments, formulaires, campagnes et automatisations ;
/// jeton d'API).
pub const MAILERLITE: EmbeddedPackage = embedded!("mailerlite");
/// Connecteur WooCommerce (commandes, clients, produits, taxes, expédition et rapports ; clé d'API
/// en Basic, adresse de la boutique choisie à la connexion).
pub const WOOCOMMERCE: EmbeddedPackage = embedded!("woocommerce");
/// Connecteur Freshdesk (tickets, contacts, entreprises, agents, temps passés et base de
/// connaissances ; clé d'API en Basic, domaine en étiquette d'adresse).
pub const FRESHDESK: EmbeddedPackage = embedded!("freshdesk");
/// Connecteur Acuity Scheduling (rendez-vous, disponibilités, clients, calendriers et forfaits ;
/// identifiant et clé d'API en Basic, ou OAuth 2.0).
pub const ACUITY: EmbeddedPackage = embedded!("acuity");
/// Connecteur Linear (tickets, projets, cycles, initiatives, documents et demandes de clients ; API
/// GraphQL, clé d'API ou OAuth 2.0).
pub const LINEAR: EmbeddedPackage = embedded!("linear");
/// Connecteur Intercom (conversations, tickets, contacts, entreprises et centre d'aide ; jeton
/// d'accès ou OAuth 2.0).
pub const INTERCOM: EmbeddedPackage = embedded!("intercom");
/// Connecteur Twilio SendGrid (envoi, modèles, contacts, campagnes, adresses écartées et domaines ;
/// clé d'API).
pub const SENDGRID: EmbeddedPackage = embedded!("sendgrid");
/// Connecteur Box (fichiers et dossiers sans leur contenu, collaborations, métadonnées, recherche,
/// utilisateurs, signatures et Box AI ; OAuth 2.0).
pub const BOX: EmbeddedPackage = embedded!("box");
/// Connecteur Mailgun (envoi, modèles, listes de diffusion, adresses écartées, domaines,
/// événements et statistiques ; clé d'API en Basic, région choisie à la connexion).
pub const MAILGUN: EmbeddedPackage = embedded!("mailgun");
/// Connecteur Chargebee (abonnements, clients, factures, avoirs, devis, catalogue et droits ; clé
/// d'API en Basic, site en étiquette d'adresse).
pub const CHARGEBEE: EmbeddedPackage = embedded!("chargebee");
/// Connecteur Zoho CRM (enregistrements, notes, ventes, étiquettes, utilisateurs et description des
/// modules ; OAuth 2.0, centre de données choisi à la connexion).
pub const ZOHO_CRM: EmbeddedPackage = embedded!("zoho_crm");
/// Connecteur Pipedrive (affaires, pistes, personnes, organisations, produits, projets ; jeton d'API
/// ou OAuth 2.0, entreprise en étiquette d'adresse).
pub const PIPEDRIVE: EmbeddedPackage = embedded!("pipedrive");
/// Connecteur Klaviyo (profils, listes, campagnes, scénarios, catalogue, rapports ; clé privée ou
/// OAuth 2.0).
pub const KLAVIYO: EmbeddedPackage = embedded!("klaviyo");
/// Connecteur Figma (fichiers, commentaires, bibliothèques, variables, webhooks ; jeton personnel ou
/// OAuth 2.0).
pub const FIGMA: EmbeddedPackage = embedded!("figma");
/// Connecteur Grist (documents, tables, lignes, pièces jointes, SQL en lecture ; clé d'API ou
/// OAuth 2.0, équipe en étiquette d'adresse).
pub const GRIST: EmbeddedPackage = embedded!("grist");
/// Connecteur PostHog (analyses, personnes, drapeaux de fonctionnalité, expériences, enquêtes ; clé
/// d'API personnelle, région choisie à la connexion).
pub const POSTHOG: EmbeddedPackage = embedded!("posthog");
/// Connecteur Hunter (recherche et vérification d'adresses, contacts, listes, séquences ; clé
/// d'API).
pub const HUNTER: EmbeddedPackage = embedded!("hunter");
/// Connecteur Freshservice (tickets, demandes de service, problèmes, changements, équipements ; clé
/// d'API en Basic, compte en étiquette d'adresse).
pub const FRESHSERVICE: EmbeddedPackage = embedded!("freshservice");
/// Connecteur Baserow (tables, champs et lignes ; jeton de base de données).
pub const BASEROW: EmbeddedPackage = embedded!("baserow");
/// Connecteur Tally (formulaires, réponses, statistiques, webhook signé ; clé d'API).
pub const TALLY: EmbeddedPackage = embedded!("tally");
/// Connecteur Fathom (réunions, résumés, transcriptions, webhook signé ; clé d'API).
pub const FATHOM: EmbeddedPackage = embedded!("fathom");
/// Connecteur BambooHR (fiches professionnelles, absences, temps passé, recrutement ; clé d'API en
/// Basic, entreprise en étiquette d'adresse).
pub const BAMBOOHR: EmbeddedPackage = embedded!("bamboohr");
/// Connecteur Bitly (liens courts, campagnes, codes QR, pages et statistiques ; jeton d'accès ou
/// OAuth 2.0).
pub const BITLY: EmbeddedPackage = embedded!("bitly");
/// Connecteur Attio (objets, listes, notes, tâches, réunions, séquences, webhook signé ; jeton
/// d'accès ou OAuth 2.0).
pub const ATTIO: EmbeddedPackage = embedded!("attio");
/// Connecteur PandaDoc (documents à signer, modèles, destinataires, contacts, catalogue ; clé d'API
/// ou OAuth 2.0).
pub const PANDADOC: EmbeddedPackage = embedded!("pandadoc");
/// Connecteur Cal.com (réservations, types de rendez-vous, disponibilités, équipes, webhook signé ;
/// clé d'API ou OAuth 2.0).
pub const CAL_COM: EmbeddedPackage = embedded!("cal_com");
/// Connecteur SurveyMonkey (enquêtes, questions, collecteurs, invitations, contacts, réponses ;
/// jeton d'accès ou OAuth 2.0, centre de données choisi à la connexion).
pub const SURVEYMONKEY: EmbeddedPackage = embedded!("surveymonkey");
/// Connecteur Opendatasoft (tout portail de données, à l'adresse saisie : jeux de données,
/// enregistrements, facettes ; sans clé ou par clé d'API).
pub const OPENDATASOFT: EmbeddedPackage = embedded!("opendatasoft");
/// Connecteur Data Fair (toute instance de données, à l'adresse saisie : catalogue, lignes,
/// agrégations ; sans clé ou par clé d'API).
pub const DATA_FAIR: EmbeddedPackage = embedded!("data_fair");
/// Connecteur Odoo (serveur Odoo 19 et suivants à l'adresse saisie, API JSON-2).
pub const ODOO: EmbeddedPackage = embedded!("odoo");
/// Connecteur PrestaShop (boutique PrestaShop 9 à l'adresse saisie, Admin API et webservice en
/// lecture).
pub const PRESTASHOP: EmbeddedPackage = embedded!("prestashop");
/// Connecteur Dolibarr (instance Dolibarr à l'adresse saisie, API REST).
pub const DOLIBARR: EmbeddedPackage = embedded!("dolibarr");
/// Connecteur WordPress (site WordPress à l'adresse saisie, API REST wp/v2).
pub const WORDPRESS: EmbeddedPackage = embedded!("wordpress");
/// Connecteur Magento (boutique Magento 2 à l'adresse saisie, API REST).
pub const MAGENTO: EmbeddedPackage = embedded!("magento");
/// Connecteur Close (CRM commercial, lot P2).
pub const CLOSE: EmbeddedPackage = embedded!("close");
/// Connecteur folk (CRM, API REST 2025-06-09 : personnes, entreprises, groupes, affaires, notes,
/// interactions, tâches, campagnes, vues et tableaux de bord).
pub const FOLK: EmbeddedPackage = embedded!("folk");
/// Connecteur Aircall (téléphonie, API publique : personnes, équipes, appels, conversations,
/// transcriptions, campagnes, messages, numéros, contacts et étiquettes).
pub const AIRCALL: EmbeddedPackage = embedded!("aircall");
/// Connecteur Crisp (messagerie de site et support, API REST : conversations, messages, profils,
/// visiteurs, opérateurs, centre d'aide, modèles de campagne et réglages d'un espace de travail).
pub const CRISP: EmbeddedPackage = embedded!("crisp");
/// Connecteur noCRM.io (API publique, clé d'API du compte).
pub const NOCRM: EmbeddedPackage = embedded!("nocrm");
/// Connecteur Salesforce (API REST v67.0, adresse de l'organisation rendue par le point de jeton).
pub const SALESFORCE: EmbeddedPackage = embedded!("salesforce");
/// Connecteur GoCardless (prélèvements et mandats, lot P3).
pub const GOCARDLESS: EmbeddedPackage = embedded!("gocardless");
/// Connecteur Mollie (paiements en ligne, lot P3).
pub const MOLLIE: EmbeddedPackage = embedded!("mollie");
/// Connecteur Stancer (paiement par carte et prélèvement SEPA, lot P3).
pub const STANCER: EmbeddedPackage = embedded!("stancer");
/// Connecteur Square (encaissement en magasin et en ligne, lot P3).
pub const SQUARE: EmbeddedPackage = embedded!("square");
/// Connecteur PayPal (encaissement en ligne, lot P3).
pub const PAYPAL: EmbeddedPackage = embedded!("paypal");
/// Connecteur PayPlug (encaissement par carte, lot P3).
pub const PAYPLUG: EmbeddedPackage = embedded!("payplug");
/// Webhook entrant générique (réception seule).
pub const WEBHOOK: EmbeddedPackage = embedded!("webhook");
/// Connecteur Chift (API unifiée des logiciels de comptabilité, de facturation, de caisse et de dépenses, lot P4).
pub const CHIFT: EmbeddedPackage = embedded!("chift");
/// Connecteur Xero (comptabilité, facturation, fichiers, immobilisations et projets, lot P4).
pub const XERO: EmbeddedPackage = embedded!("xero");
/// Connecteur Sage Accounting (ventes, achats, paiements, banque et écritures ; Canada, Royaume-Uni, Irlande, lot P4).
pub const SAGE_ACCOUNTING: EmbeddedPackage = embedded!("sage_accounting");
/// Connecteur VosFactures (factures, devis, contacts, produits, stock et paiements, lot P4).
pub const VOSFACTURES: EmbeddedPackage = embedded!("vosfactures");
/// Connecteur MyUnisoft (production comptable : écritures, plan comptable, dossiers et exports, lot P4).
pub const MYUNISOFT: EmbeddedPackage = embedded!("myunisoft");
/// Connecteur Sage Active (comptabilité, ventes, achats et banque ; France, Espagne et Allemagne, lot P4).
pub const SAGE_ACTIVE: EmbeddedPackage = embedded!("sage_active");
/// Connecteur Jira (tickets, projets, tableaux de bord et recherche JQL, lot P5).
pub const JIRA: EmbeddedPackage = embedded!("jira");
/// Connecteur Confluence (pages, espaces, commentaires et pièces jointes, lot P5).
pub const CONFLUENCE: EmbeddedPackage = embedded!("confluence");
/// Connecteur GitLab (projets, tickets, demandes de fusion, dépôt et pipelines, adresse saisie, lot P5).
pub const GITLAB: EmbeddedPackage = embedded!("gitlab");
/// Connecteur Bitbucket (dépôts, demandes de fusion et pipelines, lot P5).
pub const BITBUCKET: EmbeddedPackage = embedded!("bitbucket");
/// Connecteur Miro (tableaux blancs et leurs éléments, lot P5).
pub const MIRO: EmbeddedPackage = embedded!("miro");
/// Connecteur Smartsheet (feuilles, lignes, rapports et espaces de travail, lot P5).
pub const SMARTSHEET: EmbeddedPackage = embedded!("smartsheet");
/// Connecteur Kizeo Forms (formulaires de terrain, saisies et exports, lot P6).
pub const KIZEO_FORMS: EmbeddedPackage = embedded!("kizeo_forms");
/// Connecteur Yuman (gestion d'interventions, lot P6).
pub const YUMAN: EmbeddedPackage = embedded!("yuman");
/// Connecteur Synchroteam (gestion d'interventions, lot P6).
pub const SYNCHROTEAM: EmbeddedPackage = embedded!("synchroteam");
/// Connecteur Dashdoc (gestion du transport routier, lot P6).
pub const DASHDOC: EmbeddedPackage = embedded!("dashdoc");
/// Connecteur Mapotempo (optimisation de tournées, lot P6).
pub const MAPOTEMPO: EmbeddedPackage = embedded!("mapotempo");
/// Connecteur Samsara (suivi de flotte, conducteurs et capteurs, lot P6).
pub const SAMSARA: EmbeddedPackage = embedded!("samsara");
/// Connecteur 360Learning (formation en ligne en entreprise, lot P7).
pub const LEARNING360: EmbeddedPackage = embedded!("learning360");
/// Connecteur Edusign (émargement et signature en formation, lot P7).
pub const EDUSIGN: EmbeddedPackage = embedded!("edusign");
/// Connecteur Wedof (dossiers de formation CPF et certifications, lot P7).
pub const WEDOF: EmbeddedPackage = embedded!("wedof");
/// Connecteur Dendreo (gestion d'un organisme de formation, lot P7).
pub const DENDREO: EmbeddedPackage = embedded!("dendreo");
/// Connecteur Moodle (plateforme d'enseignement, adresse saisie, lot P7).
pub const MOODLE: EmbeddedPackage = embedded!("moodle");
/// Connecteur Welcome to the Jungle (recrutement, Welcome Kit, lot P8).
pub const WELCOME_TO_THE_JUNGLE: EmbeddedPackage = embedded!("welcome_to_the_jungle");
/// Connecteur Teamtailor (recrutement et marque employeur, lot P8).
pub const TEAMTAILOR: EmbeddedPackage = embedded!("teamtailor");
/// Connecteur Personio (dossiers du personnel, absences et recrutement, lot P8).
pub const PERSONIO: EmbeddedPackage = embedded!("personio");
/// Connecteur Hibob (dossiers du personnel et absences, lot P8).
pub const HIBOB: EmbeddedPackage = embedded!("hibob");
/// Connecteur Recruitee (recrutement, lot P8).
pub const RECRUITEE: EmbeddedPackage = embedded!("recruitee");
/// Connecteur Workable (recrutement et dossiers du personnel, lot P8).
pub const WORKABLE: EmbeddedPackage = embedded!("workable");
/// Connecteur Mews (gestion hôtelière, lot P9).
pub const MEWS: EmbeddedPackage = embedded!("mews");
/// Connecteur Cloudbeds (gestion hôtelière, lot P9).
pub const CLOUDBEDS: EmbeddedPackage = embedded!("cloudbeds");
/// Connecteur Guesty (location saisonnière, lot P9).
pub const GUESTY: EmbeddedPackage = embedded!("guesty");
/// Connecteur Hostaway (location saisonnière, lot P9).
pub const HOSTAWAY: EmbeddedPackage = embedded!("hostaway");
/// Connecteur Beds24 (location saisonnière et hôtels, lot P9).
pub const BEDS24: EmbeddedPackage = embedded!("beds24");
/// Connecteur Lightspeed Retail (X-Series) (caisse de magasin, lot P10).
pub const LIGHTSPEED_RETAIL: EmbeddedPackage = embedded!("lightspeed_retail");
/// Connecteur Lightspeed Restaurant (K-Series) (caisse de restaurant, lot P10).
pub const LIGHTSPEED_RESTAURANT: EmbeddedPackage = embedded!("lightspeed_restaurant");
/// Connecteur TheFork (réservation de restaurant, lot P10).
pub const THEFORK: EmbeddedPackage = embedded!("thefork");
/// Connecteur Innovorder (caisse et commande en ligne de restaurant, lot P10).
pub const INNOVORDER: EmbeddedPackage = embedded!("innovorder");
/// Connecteur HubRise (liaison entre caisse, site et livraison, lot P10).
pub const HUBRISE: EmbeddedPackage = embedded!("hubrise");
/// Connecteur Shippo (expédition par plusieurs transporteurs, lot P11).
pub const SHIPPO: EmbeddedPackage = embedded!("shippo");
/// Connecteur Back Market (place de marché du reconditionné, lot P11).
pub const BACK_MARKET: EmbeddedPackage = embedded!("back_market");
/// Connecteur Lengow (commandes et catalogues des places de marché, lot P11).
pub const LENGOW: EmbeddedPackage = embedded!("lengow");
/// Connecteur UPS (envois, étiquettes, tarifs et suivi, lot P11).
pub const UPS: EmbeddedPackage = embedded!("ups");
/// Connecteur eBay (commandes et expéditions, stock et offres, règles de vente, litiges, messages, évaluations, catégories et recherche d'annonces, lot P11).
pub const EBAY: EmbeddedPackage = embedded!("ebay");
/// Connecteur Colissimo (étiquettes, documents douaniers et bordereaux de La Poste, lot P11).
pub const COLISSIMO: EmbeddedPackage = embedded!("colissimo");
/// Connecteur smsmode (SMS, RCS et réponses reçues, lot P12).
pub const SMSMODE: EmbeddedPackage = embedded!("smsmode");
/// Connecteur La Growth Machine (prospection sur plusieurs canaux, lot P12).
pub const LA_GROWTH_MACHINE: EmbeddedPackage = embedded!("la_growth_machine");
/// Connecteur Octopush (SMS et messages vocaux, lot P12).
pub const OCTOPUSH: EmbeddedPackage = embedded!("octopush");
/// Connecteur Batch (campagnes et profils de l’engagement client, lot P12).
pub const BATCH: EmbeddedPackage = embedded!("batch");
/// Connecteur systeme.io (contacts, formations et tunnels de vente, lot P12).
pub const SYSTEME_IO: EmbeddedPackage = embedded!("systeme_io");
/// Connecteur Customer.io (messages automatisés et données des personnes, lot P12).
pub const CUSTOMER_IO: EmbeddedPackage = embedded!("customer_io");
/// Connecteur Avis Vérifiés (avis clients de Skeepers, lot P13).
pub const AVIS_VERIFIES: EmbeddedPackage = embedded!("avis_verifies");
/// Connecteur Partoo (présence locale et avis, lot P13).
pub const PARTOO: EmbeddedPackage = embedded!("partoo");
/// Connecteur Trustpilot (avis clients, lot P13).
pub const TRUSTPILOT: EmbeddedPackage = embedded!("trustpilot");
/// Connecteur Mention (veille sur le web et les réseaux sociaux, lot P13).
pub const MENTION: EmbeddedPackage = embedded!("mention");
/// Connecteur Buffer (publications sur les réseaux sociaux, lot P13).
pub const BUFFER: EmbeddedPackage = embedded!("buffer");
/// Connecteur Pinterest (épingles, tableaux et catalogues, lot P13).
pub const PINTEREST: EmbeddedPackage = embedded!("pinterest");
/// Connecteur Docusign (signature électronique, lot P14).
pub const DOCUSIGN: EmbeddedPackage = embedded!("docusign");
/// Connecteur Dropbox Sign (signature électronique et fax, lot P14).
pub const DROPBOX_SIGN: EmbeddedPackage = embedded!("dropbox_sign");
/// Connecteur Goodflag (signature électronique, lot P14).
pub const GOODFLAG: EmbeddedPackage = embedded!("goodflag");
/// Connecteur Universign (signature électronique, lot P14).
pub const UNIVERSIGN: EmbeddedPackage = embedded!("universign");
/// Connecteur DocuSeal (signature électronique, lot P14).
pub const DOCUSEAL: EmbeddedPackage = embedded!("docuseal");
/// Connecteur PDFMonkey (création de PDF, lot P14).
pub const PDFMONKEY: EmbeddedPackage = embedded!("pdfmonkey");

/// Paquets enregistrés par la release. Les connecteurs d'essai [`TEST_ECHO`], [`TEST_SHOP`],
/// [`TEST_REGION`], [`TEST_AUTH`], [`TEST_OPENAPI`], [`TEST_GRAPHQL`], [`TEST_DISCOVERY`] et [`TEST_STONE`] n'en
/// font pas partie.
pub const RELEASE_CONNECTORS: &[EmbeddedPackage] = &[
    HTTP,
    WEBHOOK,
    GOOGLE,
    MICROSOFT,
    SLACK,
    STRIPE,
    GITHUB,
    NOTION,
    DROPBOX,
    BREVO,
    HUBSPOT,
    WHATSAPP,
    QONTO,
    PENNYLANE,
    SHOPIFY,
    PAYFIT,
    LUCCA,
    YOUSIGN,
    DROPCONTACT,
    INSEE_SIRENE,
    RECHERCHE_ENTREPRISES,
    API_GEO,
    GEOPLATEFORME,
    API_CARTO,
    JOURS_FERIES,
    BODACC,
    BOAMP,
    JOURNAL_OFFICIEL,
    ANNUAIRE_ADMINISTRATION,
    OPEN_URSSAF,
    DATA_ECONOMIE,
    INFO_FINANCIERE,
    DATA_ADEME,
    DATA_LAPOSTE,
    MON_ENTREPRISE,
    RNB,
    LA_BONNE_ALTERNANCE,
    JUDILIBRE,
    LEGIFRANCE,
    INSEE_MELODI,
    INSEE_SERIES,
    INSEE_METADONNEES,
    WEBSTAT,
    BDNB,
    AXONAUT,
    SELLSY,
    ABBY,
    FACTORIAL,
    TALEEZ,
    URSSAF_TIERS_PRESTATION,
    SUMUP,
    HELLOASSO,
    SPENDESK,
    SWAN,
    EVOLIZ,
    ALMA,
    INPI_RNE,
    CHORUS_PRO,
    BRIDGE,
    PROCORE,
    INQOM,
    SENDCLOUD,
    BOXTAL,
    WEEZEVENT,
    RINGOVER,
    IADVIZE,
    FINTECTURE,
    SCALEWAY,
    INFOMANIAK,
    OVHCLOUD,
    AGORAPULSE,
    MAILJET,
    FRONT,
    LEMLIST,
    ALGOLIA,
    LIVESTORM,
    ANKORSTORE,
    ASANA,
    CLICKUP,
    CALENDLY,
    TODOIST,
    TRELLO,
    DISCORD,
    MAILCHIMP,
    WEBFLOW,
    ZOOM,
    MONDAY,
    TYPEFORM,
    AIRTABLE,
    JOTFORM,
    ACTIVECAMPAIGN,
    QUICKBOOKS,
    ZENDESK,
    TWILIO,
    MAILERLITE,
    WOOCOMMERCE,
    FRESHDESK,
    ACUITY,
    LINEAR,
    INTERCOM,
    SENDGRID,
    BOX,
    MAILGUN,
    CHARGEBEE,
    ZOHO_CRM,
    PIPEDRIVE,
    KLAVIYO,
    FIGMA,
    GRIST,
    POSTHOG,
    HUNTER,
    FRESHSERVICE,
    BASEROW,
    TALLY,
    FATHOM,
    BAMBOOHR,
    BITLY,
    ATTIO,
    PANDADOC,
    CAL_COM,
    SURVEYMONKEY,
    OPENDATASOFT,
    DATA_FAIR,
    ODOO,
    PRESTASHOP,
    DOLIBARR,
    WORDPRESS,
    MAGENTO,
    CLOSE,
    FOLK,
    AIRCALL,
    CRISP,
    NOCRM,
    SALESFORCE,
    GOCARDLESS,
    MOLLIE,
    STANCER,
    SQUARE,
    PAYPAL,
    PAYPLUG,
    CHIFT,
    XERO,
    SAGE_ACCOUNTING,
    VOSFACTURES,
    MYUNISOFT,
    SAGE_ACTIVE,
    JIRA,
    CONFLUENCE,
    GITLAB,
    BITBUCKET,
    MIRO,
    SMARTSHEET,
    KIZEO_FORMS,
    YUMAN,
    SYNCHROTEAM,
    DASHDOC,
    MAPOTEMPO,
    SAMSARA,
    LEARNING360,
    EDUSIGN,
    WEDOF,
    DENDREO,
    MOODLE,
    WELCOME_TO_THE_JUNGLE,
    TEAMTAILOR,
    PERSONIO,
    HIBOB,
    RECRUITEE,
    WORKABLE,
    MEWS,
    CLOUDBEDS,
    GUESTY,
    HOSTAWAY,
    BEDS24,
    LIGHTSPEED_RETAIL,
    LIGHTSPEED_RESTAURANT,
    THEFORK,
    INNOVORDER,
    HUBRISE,
    SHIPPO,
    BACK_MARKET,
    LENGOW,
    UPS,
    EBAY,
    COLISSIMO,
    SMSMODE,
    LA_GROWTH_MACHINE,
    OCTOPUSH,
    BATCH,
    SYSTEME_IO,
    CUSTOMER_IO,
    AVIS_VERIFIES,
    PARTOO,
    TRUSTPILOT,
    MENTION,
    BUFFER,
    PINTEREST,
    DOCUSIGN,
    DROPBOX_SIGN,
    GOODFLAG,
    UNIVERSIGN,
    DOCUSEAL,
    PDFMONKEY,
];

/// Paquets de la release désignés par `ids` (réglage `connect.packages` de l'hôte, réservé aux
/// essais), dans l'ordre de [`RELEASE_CONNECTORS`] ; `None` : tous. Un identifiant inconnu est
/// rendu en erreur.
pub fn release_packages(ids: Option<&[String]>) -> Result<Vec<EmbeddedPackage>, String> {
    let Some(ids) = ids else {
        return Ok(RELEASE_CONNECTORS.to_vec());
    };
    if let Some(unknown) = ids
        .iter()
        .find(|id| !RELEASE_CONNECTORS.iter().any(|p| p.id == id.as_str()))
    {
        return Err(unknown.clone());
    }
    Ok(RELEASE_CONNECTORS
        .iter()
        .filter(|p| ids.iter().any(|id| id == p.id))
        .copied()
        .collect())
}

/// Module `lyxal_connect`.
pub struct ConnectModule {
    descriptor: ModuleDescriptor,
    client: Surreal<Any>,
    packages: Vec<EmbeddedPackage>,
    reduced: bool,
}

impl ConnectModule {
    /// Descripteur conforme au manifeste ; `client` : session système de l'hôte (connexion
    /// fixe), qui annonce les paquets embarqués ([`RELEASE_CONNECTORS`]).
    pub fn new(client: Surreal<Any>) -> Self {
        let descriptor = ModuleDescriptorBuilder::new(ModuleId::new(MODULE_ID), "0.1.0")
            .name("Lyxal Connect")
            .description(
                "Connecteurs vers les services extérieurs : catalogue, connexions par organisation, autorisation, webhooks entrants, déclencheurs par interrogation",
            )
            .capability("database")
            .capability("events")
            .dependency(ModuleId::new("lyxal_core"))
            .dependency(ModuleId::new("lyxal_error"))
            .dependency(ModuleId::new("lyxal_event"))
            .dependency(ModuleId::new("lyxal_auth"))
            .dependency(ModuleId::new("lyxal_i18n"))
            .dependency(ModuleId::new("lyxal_secrets"))
            .dependency(ModuleId::new("lyxal_scheduler"))
            .build();
        Self {
            descriptor,
            client,
            packages: RELEASE_CONNECTORS.to_vec(),
            reduced: false,
        }
    }

    /// Remplace les paquets annoncés par le hook : catalogue **réduit**, réservé aux essais, dit
    /// par la sonde.
    pub fn with_packages(mut self, packages: &[EmbeddedPackage]) -> Self {
        self.packages = packages.to_vec();
        self.reduced = true;
        self
    }
}

fn install_failure(message: String) -> RuntimeError {
    RuntimeError::InstallFailure {
        module: ModuleId::new(MODULE_ID),
        message,
    }
}

fn start_failure(code: String) -> RuntimeError {
    RuntimeError::StartFailure {
        module: ModuleId::new(MODULE_ID),
        message: format!("catalogue des connecteurs : {code}"),
    }
}

#[async_trait]
impl LyxalModule for ConnectModule {
    fn descriptor(&self) -> &ModuleDescriptor {
        &self.descriptor
    }

    /// Planifications des tâches de fond créées si elles manquent, puis paquets embarqués
    /// annoncés avec l'empreinte de leur liasse (rejouable : un paquet déjà enregistré avec la
    /// même liasse n'est pas repris). La tâche `connect.catalog_install`, lancée dans la même
    /// transaction que l'annonce, les enregistre ensuite un par un ; aucun paquet n'est
    /// décompressé ni contrôlé ici.
    async fn install(&self, _ctx: &ModuleContext) -> Result<(), RuntimeError> {
        let scheduler = SchedulerClient::new(SchedulerStore::new(self.client.clone()));
        crate::tasks::ensure_schedules(&scheduler)
            .await
            .map_err(|error| install_failure(format!("planifications : {}", error.code())))?;
        ConnectStore::new(self.client.clone())
            .catalog_announce(CatalogAnnounceParams {
                packages: self
                    .packages
                    .iter()
                    .map(|package| CatalogPackage {
                        connector: package.id.to_string(),
                        digest: package.digest(),
                    })
                    .collect(),
                reduced: self.reduced,
                language: None,
            })
            .await
            .map_err(|error| {
                install_failure(format!(
                    "annonce du catalogue : {}",
                    ConnectError::from(error).code()
                ))
            })?;
        Ok(())
    }

    /// Paquets annoncés encore en attente (nœud arrêté pendant l'enregistrement) : la tâche
    /// `connect.catalog_install` est relancée ; elle ne reprend que ceux-là.
    async fn start(&self, _ctx: &ModuleContext) -> Result<(), RuntimeError> {
        let status = ConnectStore::new(self.client.clone())
            .catalog_status(CatalogStatusParams::default())
            .await
            .map_err(|error| start_failure(ConnectError::from(error).code()))?;
        if !status.pending.is_empty() {
            let scheduler = SchedulerClient::new(SchedulerStore::new(self.client.clone()));
            crate::tasks::enqueue_catalog_install(&scheduler)
                .await
                .map_err(|error| start_failure(error.code()))?;
        }
        Ok(())
    }

    async fn stop(&self, _ctx: &ModuleContext) -> Result<(), RuntimeError> {
        Ok(())
    }
}
