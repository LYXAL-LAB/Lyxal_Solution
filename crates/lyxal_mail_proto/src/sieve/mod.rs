// SPDX-License-Identifier: AGPL-3.0-only

//! Interprète Sieve (RFC 5228 et extensions du profil Lyxal), sous-lot 10a du programme courrier.
//!
//! Le moteur (`engine`, interne) est porté de Stalwart `sieve` (option AGPL de la double licence,
//! voir `SOURCES.md`) sans aucun `unsafe` ; cette façade est écrite pour Lyxal :
//!
//! * [`Compiler`] compile un script sous un [`Profile`] d'extensions et des [`CompileLimits`] ;
//!   une erreur ([`CompileError`]) porte sa ligne et sa colonne et un texte anglais stable. Le
//!   code compilé est toujours vérifié ; [`CompiledScript::summary`] en tire ce que le script
//!   peut faire (redirection, réponse d'absence, refus, modification d'en-têtes, inclusions).
//! * [`Runtime`] porte le profil, les [`RunLimits`] et le nom du nœud ; [`Execution`] exécute
//!   un script **pas à pas** : [`Execution::step`] rend [`Step::Pending`] quand le script a
//!   besoin d'une réponse de l'appelant ([`Request`] : script inclus, dossier existant,
//!   identifiant déjà vu), puis [`Execution::resume`] reprend avec la réponse ([`Input`]). Aucune
//!   entrée-sortie dans le crate.
//! * L'issue ([`Outcome`]) est une liste d'actions possédées ([`Action`]) et les messages
//!   produits (message modifié par `editheader`, `replace` ou `enclose`, réponse d'absence).
//!   Une erreur d'exécution (borne d'instructions, de mémoire, échéance, inclusion manquante…)
//!   rend la **garde implicite** seule (RFC 5228 §2.10.6), sans aucune des actions décidées
//!   avant l'erreur, et l'erreur ([`RunError`]).
//!
//! Les identifiants vus (`duplicate`, `vacation`) sont rendus en clair à l'appelant, qui les
//! range sous leur empreinte calculée par `lyxal_crypto` (plan du lot 10, §3) : ce crate ne
//! dépend d'aucune primitive cryptographique.

pub mod absence;
mod engine;
#[cfg(all(test, feature = "sieve-testsuite"))]
mod testsuite;

use ahash::AHashSet;
use engine::{
    bytecode::{cursor::Cursor, ops, rec::tag, verify::verify},
    compiler::grammar::{Capability, Comparator},
    runtime::{
        tests::test_envelope::parse_envelope_address, Action as EngineAction, Arena as EngineArena,
        Handler, Input as EngineInput, Mailbox, MessageSource, Reply, RuntimeError,
        SeenKind as EngineSeenKind, Status, Variable,
    },
    Context, Envelope as EngineEnvelope, Sieve, SpamStatus, VirusStatus,
};
use mail_parser::HeaderName;
pub use mail_parser::Message;
use std::{
    borrow::Cow,
    fmt::{Display, Formatter},
    sync::Arc,
    time::{Duration, Instant},
};

/// Lecture d'un message pour l'interprète (`mail-parser`, réglages par défaut, comme la suite
/// d'essai) : une lecture par message, partagée par les exécutions de tous ses destinataires.
/// `None` : octets illisibles comme message (l'appelant remet alors sans filtre).
pub fn parse_message(raw: &[u8]) -> Option<Message<'_>> {
    mail_parser::MessageParser::default().parse(raw)
}

/// Extensions du profil Lyxal (plan du lot 10, §5.1), dans l'ordre de leur annonce.
const LYXAL_EXTENSIONS: &[Capability] = &[
    Capability::Comparator(Comparator::Octet),
    Capability::Comparator(Comparator::AsciiCaseMap),
    Capability::Comparator(Comparator::AsciiNumeric),
    Capability::FileInto,
    Capability::Envelope,
    Capability::EncodedCharacter,
    Capability::Relational,
    Capability::SubAddress,
    Capability::Copy,
    Capability::Body,
    Capability::Imap4Flags,
    Capability::Variables,
    Capability::Vacation,
    Capability::VacationSeconds,
    Capability::Date,
    Capability::Index,
    Capability::Mailbox,
    Capability::SpecialUse,
    Capability::MailboxId,
    Capability::Duplicate,
    Capability::Include,
    Capability::Reject,
    Capability::Ereject,
    Capability::EditHeader,
    Capability::Mime,
    Capability::ForEveryPart,
    Capability::ExtractText,
    Capability::Replace,
    Capability::Enclose,
    Capability::Environment,
    Capability::Ihave,
    Capability::Regex,
    Capability::SpamTest,
    Capability::SpamTestPlus,
    Capability::VirusTest,
    Capability::Fcc,
];

/// En-têtes que `editheader`, `replace` et `enclose` ne peuvent ni ajouter ni retirer (plan du
/// lot 10, §5.1) ; tout nom commençant par `ARC-` l'est aussi.
const PROTECTED_HEADERS: &[&str] = &[
    "Received",
    "Authentication-Results",
    "DKIM-Signature",
    "Return-Path",
    "Auto-Submitted",
];

/// Extension d'essai de la suite Pigeonhole, permise par la seule fonctionnalité
/// `sieve-testsuite`.
#[cfg(feature = "sieve-testsuite")]
const TESTSUITE_EXTENSION: &str = "vnd.dovecot.testsuite";

/// Ensemble des extensions Sieve permises (mot de `require`, `ihave` et capacité `SIEVE` de
/// ManageSieve).
#[derive(Debug, Clone)]
pub struct Profile {
    capabilities: AHashSet<Capability>,
}

impl Profile {
    /// Profil du plan du lot 10 (§5.1) : toutes les extensions retenues ; `enotify`, les
    /// extensions DSN et `deliverby` (non portées), `convert`, `extlists`, `mboxmetadata`, `servermetadata`,
    /// `imapsieve`, `include :global` et les extensions propres à Stalwart sont refusés à la
    /// compilation.
    pub fn lyxal() -> Self {
        Profile {
            capabilities: LYXAL_EXTENSIONS.iter().cloned().collect(),
        }
    }

    /// Retire une extension du profil (nom de `require`, par ex. `"vacation"`) ; rend `false`
    /// si elle n'y était pas.
    pub fn remove(&mut self, extension: &str) -> bool {
        self.capabilities.remove(&Capability::parse(extension))
    }

    /// Vrai si l'extension (nom de `require`) est permise.
    pub fn contains(&self, extension: &str) -> bool {
        self.capabilities.contains(&Capability::parse(extension))
    }

    /// Noms des extensions permises, dans l'ordre d'annonce, pour la capacité `SIEVE` de
    /// ManageSieve (RFC 5804 §1.7).
    pub fn extensions(&self) -> Vec<String> {
        LYXAL_EXTENSIONS
            .iter()
            .filter(|capability| self.capabilities.contains(capability))
            .map(ToString::to_string)
            .collect()
    }

    fn allowed(&self) -> AHashSet<Capability> {
        #[allow(unused_mut)]
        let mut allowed = self.capabilities.clone();
        #[cfg(feature = "sieve-testsuite")]
        allowed.insert(Capability::Other(TESTSUITE_EXTENSION.to_string()));
        allowed
    }
}

/// Bornes de la compilation (plan du lot 10, §6).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CompileLimits {
    /// Taille d'un script, en octets.
    pub max_script_bytes: usize,
    /// Taille d'une chaîne, en octets.
    pub max_string_bytes: usize,
    /// Taille d'un nom de variable, en octets.
    pub max_variable_name_bytes: usize,
    /// Taille d'un en-tête ajouté par `addheader`, en octets.
    pub max_header_bytes: usize,
    /// Blocs imbriqués.
    pub max_nested_blocks: usize,
    /// Tests imbriqués (`allof`, `anyof`, `not`).
    pub max_nested_tests: usize,
    /// Boucles `foreverypart` imbriquées.
    pub max_nested_foreverypart: usize,
    /// Variables de correspondance (`${1}`…).
    pub max_match_variables: usize,
    /// Variables locales.
    pub max_local_variables: usize,
    /// Commandes `include` d'un script.
    pub max_includes: usize,
}

impl Default for CompileLimits {
    fn default() -> Self {
        CompileLimits {
            max_script_bytes: 64 * 1024,
            max_string_bytes: 4096,
            max_variable_name_bytes: 32,
            max_header_bytes: 1024,
            max_nested_blocks: 15,
            max_nested_tests: 15,
            max_nested_foreverypart: 3,
            max_match_variables: 30,
            max_local_variables: 128,
            max_includes: 6,
        }
    }
}

/// Bornes d'une exécution (plan du lot 10, §6).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RunLimits {
    /// Instructions exécutées.
    pub max_instructions: usize,
    /// Mémoire de l'arène de l'exécution, en octets.
    pub max_memory_bytes: usize,
    /// Échéance de l'exécution, demandes à l'appelant comprises dans le temps écoulé (l'appelant
    /// la fixe hors de ses propres attentes en créant l'exécution juste avant de la mener).
    pub deadline: Duration,
    /// Texte d'une partie lu par `body` et `extracttext`, en octets ; la suite est ignorée.
    pub max_body_bytes: usize,
    /// Taille d'une variable, en octets.
    pub max_variable_bytes: usize,
    /// Taille d'un en-tête ajouté, en octets.
    pub max_header_bytes: usize,
    /// Inclusions imbriquées.
    pub max_nested_includes: usize,
    /// Messages produits (redirections et réponse d'absence).
    pub max_out_messages: usize,
    /// Redirections.
    pub max_redirects: usize,
    /// En-têtes `Received` au-delà desquels ni redirection ni réponse d'absence ne partent.
    pub max_received_headers: usize,
}

impl Default for RunLimits {
    fn default() -> Self {
        RunLimits {
            max_instructions: 10_000,
            max_memory_bytes: 2 * 1024 * 1024,
            deadline: Duration::from_millis(200),
            max_body_bytes: 1024 * 1024,
            max_variable_bytes: 4096,
            max_header_bytes: 1024,
            max_nested_includes: 3,
            max_out_messages: 3,
            max_redirects: 3,
            max_received_headers: 30,
        }
    }
}

/// Compilateur de scripts Sieve.
#[derive(Clone)]
pub struct Compiler {
    inner: engine::Compiler,
}

impl Compiler {
    /// Compilateur du profil et des bornes donnés.
    pub fn new(profile: &Profile, limits: CompileLimits) -> Self {
        let mut inner = engine::Compiler::new();
        inner.max_script_size = limits.max_script_bytes;
        inner.max_string_size = limits.max_string_bytes;
        inner.max_variable_name_size = limits.max_variable_name_bytes;
        inner.max_header_size = limits.max_header_bytes;
        inner.max_nested_blocks = limits.max_nested_blocks;
        inner.max_nested_tests = limits.max_nested_tests;
        inner.max_nested_foreverypart = limits.max_nested_foreverypart;
        inner.max_match_variables = limits.max_match_variables;
        inner.max_local_variables = limits.max_local_variables;
        inner.max_includes = limits.max_includes;
        inner.allowed_capabilities = profile.allowed();
        Compiler { inner }
    }

    /// Compile un script ; le code produit est vérifié avant d'être rendu.
    pub fn compile(&self, script: &[u8]) -> Result<CompiledScript, CompileError> {
        let sieve = self.inner.compile(script).map_err(|err| CompileError {
            line: err.line_num(),
            column: err.line_pos(),
            message: err.error_type().to_string(),
        })?;
        verify(&sieve).map_err(|_| CompileError {
            line: 0,
            column: 0,
            message: "Compiled script failed verification".to_string(),
        })?;
        Ok(CompiledScript {
            sieve: Arc::new(sieve),
        })
    }
}

/// Erreur de compilation : position (ligne et colonne à partir de 1 ; 0 quand l'erreur ne
/// désigne aucun endroit, par ex. un script trop long) et texte anglais stable.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompileError {
    /// Ligne.
    pub line: usize,
    /// Colonne.
    pub column: usize,
    /// Texte de l'erreur, sans la position.
    pub message: String,
}

impl Display for CompileError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        if self.line > 0 {
            write!(f, "line {}: {}", self.line, self.message)
        } else {
            f.write_str(&self.message)
        }
    }
}

impl std::error::Error for CompileError {}

/// Script compilé et vérifié, partagé entre exécutions.
#[derive(Debug, Clone)]
pub struct CompiledScript {
    sieve: Arc<Sieve<'static>>,
}

/// Ce que peut faire un script compilé, lu dans son code (sans l'exécuter).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ScriptSummary {
    /// Extensions demandées par `require`, sans doublon, dans l'ordre d'apparition.
    pub requires: Vec<String>,
    /// Le script contient `redirect`.
    pub redirect: bool,
    /// Une cible de `redirect` est calculée (variable) : inconnue avant l'exécution.
    pub redirect_dynamic: bool,
    /// Le script contient `vacation`.
    pub vacation: bool,
    /// Le script contient `reject` ou `ereject`.
    pub reject: bool,
    /// Le script contient `addheader` ou `deleteheader`.
    pub editheader: bool,
    /// Le script contient `include`.
    pub include: bool,
}

impl CompiledScript {
    /// Résumé du script (plan du lot 10, §4.2).
    pub fn summary(&self) -> ScriptSummary {
        let sieve = &*self.sieve;
        let mut summary = ScriptSummary::default();
        // Code vérifié à la compilation : une erreur de lecture n'arrive pas ; le résumé
        // s'arrête alors à ce qui a été lu.
        let _ = summarize(sieve, &mut summary);
        summary
    }

    /// Taille du code compilé (code, constantes), en octets.
    pub fn compiled_bytes(&self) -> usize {
        self.sieve.code_len() + self.sieve.constant_count()
    }
}

fn summarize(
    sieve: &Sieve<'_>,
    summary: &mut ScriptSummary,
) -> Result<(), engine::bytecode::Corrupt> {
    let mut cursor = Cursor::new(sieve.code(), 0);
    while !cursor.at_end() {
        let op = cursor.u8()?;
        match op {
            ops::Require::OP => {
                let require = ops::Require::decode(&mut cursor)?;
                for rec in sieve.recs(require.capabilities)? {
                    let name = Capability::from_rec(sieve, rec)
                        .map_err(|_| engine::bytecode::Corrupt)?
                        .to_string();
                    if !summary.requires.contains(&name) {
                        summary.requires.push(name);
                    }
                }
            }
            ops::Redirect::OP => {
                let redirect = ops::Redirect::decode(&mut cursor)?;
                summary.redirect = true;
                if redirect.address.tag != tag::TEXT {
                    summary.redirect_dynamic = true;
                }
            }
            ops::Vacation::OP => {
                ops::Vacation::decode(&mut cursor)?;
                summary.vacation = true;
            }
            ops::Reject::OP => {
                ops::Reject::decode(&mut cursor)?;
                summary.reject = true;
            }
            ops::AddHeader::OP | ops::DeleteHeader::OP => {
                ops::skip_op(op, &mut cursor)?;
                summary.editheader = true;
            }
            ops::Include::OP => {
                ops::Include::decode(&mut cursor)?;
                summary.include = true;
            }
            _ => ops::skip_op(op, &mut cursor)?,
        }
    }
    Ok(())
}

/// Moteur d'exécution d'un nœud : profil, bornes et nom du nœud.
#[derive(Debug, Clone)]
pub struct Runtime {
    inner: engine::Runtime,
    limits: RunLimits,
}

impl Runtime {
    /// Moteur du profil et des bornes donnés ; `host` est le nom du nœud (`smtp.hostname`),
    /// rendu par `environment "host"` et employé dans les `Message-ID` produits.
    pub fn new(profile: &Profile, limits: RunLimits, host: &str) -> Self {
        let environment = [
            ("name", "Lyxal"),
            ("location", "MS"),
            ("phase", "during"),
            ("host", host),
        ]
        .into_iter()
        .map(|(name, value)| (Cow::Borrowed(name), Variable::from(value.to_string())))
        .collect();
        Runtime {
            inner: engine::Runtime {
                allowed_capabilities: profile.allowed(),
                protected_headers: PROTECTED_HEADERS
                    .iter()
                    .filter_map(|name| HeaderName::parse(*name))
                    .collect(),
                environment,
                local_hostname: Cow::Owned(host.to_string()),
                max_nested_includes: limits.max_nested_includes,
                cpu_limit: limits.max_instructions,
                memory_limit: limits.max_memory_bytes,
                max_variable_size: limits.max_variable_bytes,
                max_redirects: limits.max_redirects,
                max_received_headers: limits.max_received_headers,
                max_header_size: limits.max_header_bytes,
                max_out_messages: limits.max_out_messages,
                max_body_bytes: limits.max_body_bytes,
                default_vacation_expiry: 7 * 86_400,
                default_duplicate_expiry: 7 * 86_400,
                vacation_default_subject: Cow::Borrowed("Automated reply"),
                vacation_subject_prefix: Cow::Borrowed("Auto: "),
            },
            limits,
        }
    }

    /// Bornes de l'exécution.
    pub fn limits(&self) -> &RunLimits {
        &self.limits
    }
}

/// Mémoire d'une exécution, réutilisable d'une exécution à l'autre (vidée à chaque début).
#[derive(Default)]
pub struct Arena {
    inner: EngineArena,
}

impl Arena {
    /// Arène vide.
    pub fn new() -> Self {
        Arena {
            inner: EngineArena::new(),
        }
    }

    /// Mémoire tenue par l'arène, en octets.
    pub fn allocated_bytes(&self) -> usize {
        self.inner.allocated_bytes()
    }
}

/// Verdict de l'anti-spam remis au test `spamtest` (RFC 5235).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum SpamVerdict {
    /// Message non analysé.
    #[default]
    Unknown,
    /// Message sain.
    Ham,
    /// Probabilité de spam, de 0 à 1.
    Probability(f64),
    /// Spam certain.
    Spam,
}

/// Verdict de l'antivirus remis au test `virustest` (RFC 5235).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum VirusVerdict {
    /// Message non analysé.
    #[default]
    Unknown,
    /// Aucun virus trouvé.
    Clean,
    /// Partie infectée remplacée.
    Replaced,
    /// Partie infectée nettoyée.
    Cured,
    /// Virus probable.
    Suspected,
    /// Virus trouvé.
    Virus,
}

/// Données d'une exécution : enveloppe, compte destinataire, verdicts et heure.
#[derive(Debug, Clone)]
pub struct ExecutionParams<'a> {
    /// Expéditeur de l'enveloppe (`MAIL FROM`), vide pour `<>`.
    pub envelope_from: &'a str,
    /// Destinataire de l'enveloppe (`RCPT TO` d'origine, sous-adresse comprise).
    pub envelope_to: &'a str,
    /// Adresse du compte (jamais redirigé vers elle-même, `From` de la réponse d'absence).
    pub account_address: &'a str,
    /// Nom complet du titulaire (affiché dans le `From` de la réponse d'absence), vide sinon.
    pub account_name: &'a str,
    /// Domaine du compte (`environment "domain"`).
    pub domain: &'a str,
    /// Sous-adressage du domaine par `+` (RFC 5233) ; `false` : `:detail` ne trouve rien et
    /// `:user` rend toute la partie locale.
    pub subaddress: bool,
    /// Verdict de l'anti-spam.
    pub spam: SpamVerdict,
    /// Verdict de l'antivirus.
    pub virus: VirusVerdict,
    /// Heure de l'exécution (secondes depuis l'époque Unix), pour `currentdate` et les dates
    /// produites.
    pub now: i64,
}

/// Nature d'un identifiant vu.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SeenKind {
    /// Test `duplicate` (RFC 7352).
    Duplicate,
    /// Réponse d'absence (RFC 5230 §4.2) : une par expéditeur et par période.
    Vacation,
}

/// Demande du script à l'appelant ; l'exécution reprend par [`Execution::resume`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Request {
    /// Script personnel inclus (`include`, RFC 6609) : répondre par [`Input::Script`].
    Include {
        /// Nom du script.
        name: String,
    },
    /// Existence de dossiers (`mailboxexists`, `mailboxidexists`, `specialuse_exists`) :
    /// répondre par [`Input::Bool`], vrai si **tous** existent (et portent les rôles
    /// demandés).
    MailboxExists {
        /// Dossiers par chemin ou par identifiant.
        mailboxes: Vec<MailboxName>,
        /// Rôles SPECIAL-USE demandés (RFC 8579).
        special_use: Vec<String>,
    },
    /// Identifiant déjà vu (`duplicate`, `vacation`) : répondre par [`Input::Bool`], vrai s'il
    /// a été vu et n'est pas échu. L'appelant le note vu (sous son empreinte) si l'exécution
    /// se termine sans erreur.
    Seen {
        /// Nature de l'identifiant.
        kind: SeenKind,
        /// Identifiant en clair.
        id: String,
        /// Durée de validité, en secondes.
        expiry_seconds: u64,
        /// `:last` de `duplicate` : l'échéance repart de cette exécution.
        last: bool,
    },
}

/// Dossier désigné par un script.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MailboxName {
    /// Chemin (`/` séparateur).
    Path(String),
    /// Identifiant de dossier (RFC 9042).
    Id(String),
}

/// Réponse de l'appelant à une [`Request`].
#[derive(Debug, Clone)]
pub enum Input {
    /// Réponse à [`Request::MailboxExists`] ou à [`Request::Seen`].
    Bool(bool),
    /// Réponse à [`Request::Include`] : le script compilé, ou `None` s'il n'existe pas.
    Script(Option<CompiledScript>),
}

/// Message auquel une action s'applique.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MessageRef {
    /// Message reçu, tel quel.
    Original,
    /// Message produit, rang dans [`Outcome::messages`].
    Produced(usize),
}

/// Action décidée par un script, dans l'ordre d'exécution.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    /// Rangement dans le dossier par défaut (garde explicite ou implicite).
    Keep {
        /// Drapeaux et mots-clés IMAP.
        flags: Vec<String>,
        /// Message rangé.
        message: MessageRef,
        /// Garde demandée par le script (`keep`) ; faux : garde implicite (RFC 5228 §2.10.2).
        /// L'appelant range une garde explicite dans la boîte de réception même pour un
        /// message jugé indésirable (choix de l'utilisateur, lot 11).
        explicit: bool,
    },
    /// Rangement dans un dossier (`fileinto`, ou `:fcc` d'une réponse d'absence).
    FileInto {
        /// Chemin du dossier.
        mailbox: String,
        /// Identifiant du dossier (`:mailboxid`, RFC 9042), prioritaire sur le chemin.
        mailbox_id: Option<String>,
        /// Rôle SPECIAL-USE (`:specialuse`, RFC 8579), prioritaire sur le chemin.
        special_use: Option<String>,
        /// `:create` (RFC 5490) : créer le dossier s'il manque.
        create: bool,
        /// Drapeaux et mots-clés IMAP.
        flags: Vec<String>,
        /// Message rangé.
        message: MessageRef,
    },
    /// Message abandonné (`discard`).
    Discard,
    /// Refus (`reject`, `ereject`, RFC 5429).
    Reject {
        /// `ereject` : refus au niveau du protocole demandé.
        extended: bool,
        /// Raison donnée par le script.
        reason: String,
    },
    /// Redirection (`redirect`).
    Redirect {
        /// Adresse de destination.
        address: String,
        /// Message redirigé.
        message: MessageRef,
    },
    /// Réponse d'absence (`vacation`) composée par l'interprète.
    Vacation {
        /// Destinataire (expéditeur de l'enveloppe).
        to: String,
        /// Message de la réponse.
        message: MessageRef,
    },
}

/// Erreur d'exécution : l'issue se réduit alors à la garde implicite.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RunError {
    /// Borne d'instructions atteinte.
    Instructions,
    /// Borne de mémoire atteinte.
    Memory,
    /// Échéance dépassée.
    Deadline,
    /// Trop d'inclusions imbriquées.
    TooManyIncludes,
    /// Script inclus absent.
    IncludeNotFound(String),
    /// Extension demandée hors du profil.
    ExtensionNotAllowed(String),
    /// Commande `error` du script (RFC 5463).
    ScriptError(String),
    /// Commande ou test inconnu atteint.
    InvalidInstruction {
        /// Nom.
        name: String,
        /// Ligne.
        line: u32,
        /// Colonne.
        column: u32,
    },
    /// Code compilé illisible.
    InvalidBytecode,
    /// Réponse attendue et non remise.
    AwaitingInput,
}

impl From<RuntimeError> for RunError {
    fn from(err: RuntimeError) -> Self {
        match err {
            RuntimeError::TooManyIncludes => RunError::TooManyIncludes,
            RuntimeError::ScriptNotFound(name) => RunError::IncludeNotFound(name),
            RuntimeError::InvalidInstruction {
                name,
                line_num,
                line_pos,
            } => RunError::InvalidInstruction {
                name,
                line: line_num,
                column: line_pos,
            },
            RuntimeError::ScriptErrorMessage(message) => RunError::ScriptError(message),
            RuntimeError::CapabilityNotAllowed(capability) => {
                RunError::ExtensionNotAllowed(capability.to_string())
            }
            RuntimeError::CapabilityNotSupported(name) => RunError::ExtensionNotAllowed(name),
            RuntimeError::CPULimitReached => RunError::Instructions,
            RuntimeError::MemoryLimitReached => RunError::Memory,
            RuntimeError::Deadline => RunError::Deadline,
            RuntimeError::InvalidBytecode => RunError::InvalidBytecode,
            RuntimeError::AwaitingInput => RunError::AwaitingInput,
        }
    }
}

impl Display for RunError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            RunError::Instructions => f.write_str("instruction limit reached"),
            RunError::Memory => f.write_str("memory limit reached"),
            RunError::Deadline => f.write_str("deadline exceeded"),
            RunError::TooManyIncludes => f.write_str("too many nested includes"),
            RunError::IncludeNotFound(_) => f.write_str("included script not found"),
            RunError::ExtensionNotAllowed(name) => write!(f, "extension {name:?} not allowed"),
            RunError::ScriptError(_) => f.write_str("script reported an error"),
            RunError::InvalidInstruction { name, line, column } => {
                write!(
                    f,
                    "invalid instruction {name:?} at line {line}, column {column}"
                )
            }
            RunError::InvalidBytecode => f.write_str("invalid compiled script"),
            RunError::AwaitingInput => f.write_str("awaiting input"),
        }
    }
}

impl std::error::Error for RunError {}

/// Issue d'une exécution.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Outcome {
    /// Actions dans l'ordre ; la garde implicite y figure quand elle s'applique.
    pub actions: Vec<Action>,
    /// Messages produits, désignés par [`MessageRef::Produced`].
    pub messages: Vec<Vec<u8>>,
    /// Erreur d'exécution ; `actions` se réduit alors à la garde implicite.
    pub error: Option<RunError>,
    /// Instructions exécutées.
    pub instructions: usize,
}

/// Pas d'une exécution.
#[derive(Debug, Clone, PartialEq)]
pub enum Step {
    /// Exécution terminée.
    Finished(Outcome),
    /// Réponse de l'appelant attendue.
    Pending(Request),
}

/// Exécution d'un script sur un message.
pub struct Execution<'x> {
    ctx: Context<'x>,
    collector: Collector<'x>,
    awaiting: bool,
}

impl<'x> Execution<'x> {
    /// Prépare l'exécution ; l'échéance court à partir de cet appel.
    pub fn new(
        runtime: &'x Runtime,
        script: &'x CompiledScript,
        message: &'x Message<'x>,
        arena: &'x mut Arena,
        params: ExecutionParams<'_>,
    ) -> Self {
        let deadline = Instant::now().checked_add(runtime.limits.deadline);
        arena.inner.prepare(runtime.inner.memory_limit);
        let arena: &'x EngineArena = &arena.inner;
        let sieve: &'x Sieve<'static> = &script.sieve;
        let mut ctx = Context::new(&runtime.inner, message, sieve, arena, deadline);
        ctx.current_time = params.now;
        ctx.subaddress = params.subaddress;
        ctx.user_address = Cow::Borrowed(ctx.alloc_str(params.account_address));
        ctx.set_user_full_name(params.account_name);
        ctx.spam_status = match params.spam {
            SpamVerdict::Unknown => SpamStatus::Unknown,
            SpamVerdict::Ham => SpamStatus::Ham,
            SpamVerdict::Probability(p) => SpamStatus::MaybeSpam(p.clamp(0.0, 1.0)),
            SpamVerdict::Spam => SpamStatus::Spam,
        };
        ctx.virus_status = match params.virus {
            VirusVerdict::Unknown => VirusStatus::Unknown,
            VirusVerdict::Clean => VirusStatus::Clean,
            VirusVerdict::Replaced => VirusStatus::Replaced,
            VirusVerdict::Cured => VirusStatus::Cured,
            VirusVerdict::Suspected => VirusStatus::MaybeVirus,
            VirusVerdict::Virus => VirusStatus::Virus,
        };
        let domain = ctx.alloc_str(params.domain);
        ctx.vars_env
            .insert(Cow::Borrowed("domain"), Variable::borrowed(domain));
        for (kind, value) in [
            (EngineEnvelope::From, params.envelope_from),
            (EngineEnvelope::To, params.envelope_to),
        ] {
            // `<>` et adresse vide : valeur vide (RFC 5228 §5.4).
            let value = parse_envelope_address(value).unwrap_or_default();
            let value = ctx.alloc_str(value);
            ctx.envelope.push((kind, Variable::borrowed(value)));
        }
        Execution {
            ctx,
            collector: Collector::default(),
            awaiting: false,
        }
    }

    /// Exécute jusqu'à la fin ou jusqu'à la prochaine demande.
    pub fn step(&mut self) -> Step {
        if self.awaiting {
            return self.fail(RunError::AwaitingInput);
        }
        match self.ctx.run(&mut self.collector) {
            Ok(Status::Finished) => Step::Finished(self.outcome()),
            Ok(Status::Pending) => match self.collector.request.take() {
                Some(request) => {
                    self.awaiting = true;
                    Step::Pending(request)
                }
                None => self.fail(RunError::AwaitingInput),
            },
            Err(err) => self.fail(err.into()),
        }
    }

    /// Remet la réponse à la dernière demande.
    pub fn resume(&mut self, input: Input) {
        self.awaiting = false;
        self.ctx.resume(match input {
            Input::Bool(value) => EngineInput::Bool(value),
            Input::Script(script) => EngineInput::Script(script.map(|script| script.sieve)),
        });
    }

    fn fail(&mut self, error: RunError) -> Step {
        self.collector.actions.clear();
        Step::Finished(Outcome {
            actions: vec![Action::Keep {
                flags: Vec::new(),
                message: MessageRef::Original,
                explicit: false,
            }],
            messages: Vec::new(),
            error: Some(error),
            instructions: self.ctx.instructions_executed(),
        })
    }

    fn outcome(&mut self) -> Outcome {
        let mut messages = Vec::new();
        let mut produced: Vec<(usize, usize)> = Vec::new();
        let mut actions = Vec::new();
        let message_ref = |produced: &[(usize, usize)], id: usize| {
            produced
                .iter()
                .find(|(message_id, _)| *message_id == id)
                .map_or(MessageRef::Original, |(_, index)| {
                    MessageRef::Produced(*index)
                })
        };
        for action in std::mem::take(&mut self.collector.actions) {
            match action {
                EngineAction::CreatedMessage {
                    message_id,
                    message,
                } => {
                    produced.push((message_id, messages.len()));
                    messages.push(message);
                }
                EngineAction::Keep {
                    flags,
                    message_id,
                    explicit,
                } => actions.push(Action::Keep {
                    flags: owned(flags),
                    message: message_ref(&produced, message_id),
                    explicit,
                }),
                EngineAction::FileInto {
                    folder,
                    flags,
                    mailbox_id,
                    special_use,
                    create,
                    message_id,
                } => actions.push(Action::FileInto {
                    mailbox: folder.to_string(),
                    mailbox_id: mailbox_id.map(str::to_string),
                    special_use: special_use.map(str::to_string),
                    create,
                    flags: owned(flags),
                    message: message_ref(&produced, message_id),
                }),
                EngineAction::Discard => actions.push(Action::Discard),
                EngineAction::Reject { extended, reason } => actions.push(Action::Reject {
                    extended,
                    reason: reason.to_string(),
                }),
                EngineAction::SendMessage {
                    source,
                    recipient,
                    message_id,
                } => {
                    let message = message_ref(&produced, message_id);
                    actions.push(match source {
                        MessageSource::Redirect => Action::Redirect {
                            address: recipient.to_string(),
                            message,
                        },
                        MessageSource::Vacation => Action::Vacation {
                            to: recipient.to_string(),
                            message,
                        },
                    });
                }
            }
        }
        Outcome {
            actions,
            messages,
            error: None,
            instructions: self.ctx.instructions_executed(),
        }
    }
}

fn owned(flags: &[&str]) -> Vec<String> {
    flags.iter().map(|flag| flag.to_string()).collect()
}

/// Gestionnaire interne : range la demande et les actions, ne répond jamais lui-même.
#[derive(Default)]
struct Collector<'x> {
    request: Option<Request>,
    actions: Vec<EngineAction<'x>>,
}

impl<'x> Handler<'x> for Collector<'x> {
    fn include_script(&mut self, _ctx: &Context<'x>, name: &str) -> Reply<Option<&'x Sieve<'x>>> {
        self.request = Some(Request::Include {
            name: name.to_string(),
        });
        Reply::Pending
    }

    fn mailbox_exists(
        &mut self,
        _ctx: &Context<'x>,
        mailboxes: &[Mailbox<'_>],
        special_use: &[&str],
    ) -> Reply<bool> {
        self.request = Some(Request::MailboxExists {
            mailboxes: mailboxes
                .iter()
                .map(|mailbox| match mailbox {
                    Mailbox::Name(name) => MailboxName::Path(name.to_string()),
                    Mailbox::Id(id) => MailboxName::Id(id.to_string()),
                })
                .collect(),
            special_use: special_use.iter().map(|role| role.to_string()).collect(),
        });
        Reply::Pending
    }

    fn duplicate_id(
        &mut self,
        _ctx: &Context<'x>,
        kind: EngineSeenKind,
        id: &str,
        expiry: u64,
        last: bool,
    ) -> Reply<bool> {
        self.request = Some(Request::Seen {
            kind: match kind {
                EngineSeenKind::Duplicate => SeenKind::Duplicate,
                EngineSeenKind::Vacation => SeenKind::Vacation,
            },
            id: id.to_string(),
            expiry_seconds: expiry,
            last,
        });
        Reply::Pending
    }

    fn action(&mut self, _ctx: &Context<'x>, action: EngineAction<'x>) -> Reply<()> {
        self.actions.push(action);
        Reply::Ready(())
    }
}
