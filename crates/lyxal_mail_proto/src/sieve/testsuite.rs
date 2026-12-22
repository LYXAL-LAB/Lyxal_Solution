// SPDX-License-Identifier: AGPL-3.0-only

//! Banc d'essai de la suite Pigeonhole (`tests/**/*.svtest`, extension
//! `vnd.dovecot.testsuite`), écrit pour Lyxal (sous-lot 10a, décision V13 du plan du lot 10).
//!
//! Compilé avec la seule fonctionnalité `sieve-testsuite`, en essai du crate :
//!
//! ```text
//! cargo test -p lyxal_mail_proto --features sieve-testsuite pigeonhole -- --nocapture
//! ```
//!
//! Les sources de Pigeonhole (LGPL-2.1, jamais versées dans le dépôt) sont lues dans
//! `.sources/pigeonhole` (`scripts/sources/fetch_sources.sh pigeonhole`) ou dans le dossier
//! de `PIGEONHOLE_DIR` ; absentes, l'essai le dit et ne vérifie rien.
//!
//! Chaque fichier est compilé sous le profil Lyxal (plus l'extension d'essai) : un fichier qui
//! demande une extension refusée par le profil est compté « refusé », sans être exécuté. Les
//! commandes d'essai interprétées sont `test`, `test_fail`, `test_set`, `test_message`,
//! `test_result_action`, `test_result_execute`, `test_result_reset`, `test_script_compile`,
//! `test_script_run`, `test_error` et `test_mailbox_create` ; `test_config_*`,
//! `test_result_print`, `test_binary_*` et `test_imap_metadata_set` sont acceptées sans effet ;
//! toute autre commande rend le test « non pris en charge ».

use super::engine::{
    runtime::{
        tests::test_envelope::parse_envelope_address, Action, Arena, Handler, Input, Mailbox,
        MessageSource, Reply, SeenKind, Status, Variable,
    },
    Context, Envelope, Sieve,
};
use super::{CompileLimits, Compiler, Profile, RunLimits, Runtime};
use ahash::{AHashMap, AHashSet};
use mail_parser::{Message, MessageParser};
use std::{
    path::{Path, PathBuf},
    sync::Arc,
    time::{Duration, Instant},
};

/// Bornes larges du banc : les fichiers de la suite dépassent les bornes de production.
const BENCH_MEMORY: usize = 256 * 1024 * 1024;
const BENCH_DEADLINE: Duration = Duration::from_secs(30);

/// Message posé avant tout `test_set "message"`, celui du banc de Pigeonhole.
const DEFAULT_MESSAGE: &[u8] =
    b"From: sender@example.com\r\nTo: recipient@example.org\r\nSubject: Frop!\r\n\r\nFriep!\r\n";

/// Plancher de tests réussis mesuré au sous-lot 10a (garde contre une régression).
const PASSED_FLOOR: usize = 404;

#[derive(Debug, Default)]
struct TestCase {
    name: String,
    failures: Vec<String>,
    unsupported: Vec<String>,
}

#[derive(Debug, Default)]
struct FileReport {
    path: String,
    refused: Option<String>,
    aborted: Option<String>,
    tests: Vec<TestCase>,
}

/// Action exécutée par `test_result_execute`, possédée.
struct Done {
    name: &'static str,
    target: String,
    message: Vec<u8>,
}

struct Bench<'x> {
    dir: PathBuf,
    compiler: &'x Compiler,
    runtime: &'x Runtime,
    arena: &'x Arena,
    message: &'x Message<'x>,
    envelope: Vec<(Envelope, String)>,
    compiled: Option<Arc<Sieve<'static>>>,
    errors: Vec<String>,
    result: Vec<Action<'x>>,
    script_ran: bool,
    folders: AHashMap<String, Vec<Vec<u8>>>,
    smtp: Vec<(String, String, Vec<u8>)>,
    seen: AHashSet<(SeenKind, String)>,
    pending: Option<Vec<String>>,
    nested: Vec<Action<'x>>,
    tests: Vec<TestCase>,
}

impl<'x> Bench<'x> {
    fn current(&mut self) -> &mut TestCase {
        if self.tests.is_empty() {
            self.tests.push(TestCase {
                name: "(hors test)".to_string(),
                ..TestCase::default()
            });
        }
        let last = self.tests.len() - 1;
        &mut self.tests[last]
    }

    fn keep_message(&self, raw: &[u8]) -> Option<&'x Message<'x>> {
        let message = MessageParser::default().parse(raw)?.into_owned();
        let arena: &'x Arena = self.arena;
        Some(arena.keep_message(message))
    }

    fn compile_file(&self, name: &str) -> Result<Arc<Sieve<'static>>, String> {
        let path = self.dir.join(name);
        let script = std::fs::read(&path).map_err(|err| format!("{}: {err}", path.display()))?;
        self.compiler
            .compile(&script)
            .map(|compiled| compiled.sieve)
            .map_err(|err| err.to_string())
    }

    fn apply_envelope(&self, ctx: &mut Context<'x>) {
        ctx.envelope.clear();
        for (kind, value) in &self.envelope {
            ctx.envelope.push((*kind, Variable::from(value.clone())));
        }
    }

    fn command(&mut self, ctx: &mut Context<'x>, args: &[String]) -> bool {
        let Some(name) = args.first() else {
            return false;
        };
        let rest = &args[1..];
        match name.as_str() {
            "test" => {
                self.tests.push(TestCase {
                    name: rest.first().cloned().unwrap_or_default(),
                    ..TestCase::default()
                });
                true
            }
            "test_fail" => {
                let reason = rest.first().cloned().unwrap_or_default();
                self.current().failures.push(reason);
                true
            }
            "test_set" => self.test_set(ctx, rest),
            "test_message" => self.test_message(ctx, rest),
            "test_result_reset" => {
                self.result.clear();
                self.script_ran = false;
                self.nested.clear();
                self.smtp.clear();
                ctx.actions.clear();
                ctx.explicit_keep = None;
                ctx.redirect_targets.clear();
                ctx.num_redirects = 0;
                ctx.num_out_messages = 0;
                ctx.final_action = Some(Action::Keep {
                    flags: &[],
                    message_id: 0,
                    explicit: false,
                });
                true
            }
            "test_result_action" => {
                let names: Vec<&'static str> = self
                    .result_actions(ctx)
                    .into_iter()
                    .map(|done| done.name)
                    .collect();
                result_matches(&names, rest)
            }
            "test_result_execute" => {
                for done in self.result_actions(ctx) {
                    match done.name {
                        "keep" | "store" => self
                            .folders
                            .entry(done.target)
                            .or_default()
                            .push(done.message),
                        // Expéditeur de l'enveloppe : celui du message reçu pour une
                        // redirection, `<>` pour une réponse d'absence (RFC 5230 §5.1).
                        "redirect" => {
                            let from = self
                                .envelope
                                .iter()
                                .find(|(kind, _)| *kind == Envelope::From)
                                .map(|(_, value)| value.clone())
                                .unwrap_or_default();
                            self.smtp.push((from, done.target, done.message))
                        }
                        "vacation" => self.smtp.push((String::new(), done.target, done.message)),
                        _ => (),
                    }
                }
                true
            }
            "test_script_compile" => match rest.first().map(|name| self.compile_file(name)) {
                Some(Ok(sieve)) => {
                    self.errors.clear();
                    self.compiled = Some(sieve);
                    true
                }
                Some(Err(err)) => {
                    self.errors = vec![err];
                    self.compiled = None;
                    false
                }
                None => false,
            },
            "test_script_run" => self.test_script_run(),
            "test_error" => error_matches(&self.errors, rest),
            "test_mailbox_create" => {
                if let Some(name) = rest.first() {
                    self.folders.entry(name.clone()).or_default();
                }
                true
            }
            "test_config_set"
            | "test_config_unset"
            | "test_config_reload"
            | "test_result_print"
            | "test_binary_save"
            | "test_binary_load"
            | "test_imap_metadata_set" => true,
            other => {
                let other = other.to_string();
                self.current().unsupported.push(other);
                false
            }
        }
    }

    fn test_set(&mut self, ctx: &mut Context<'x>, rest: &[String]) -> bool {
        let (Some(key), Some(value)) = (rest.first(), rest.get(1)) else {
            return false;
        };
        let kind = match key.as_str() {
            "message" => {
                // Messages de la suite écrits en LF : remis en CRLF, comme le fait Pigeonhole.
                let Some(message) = self.keep_message(&crlf(value)) else {
                    return false;
                };
                self.message = message;
                ctx.set_message(message);
                self.envelope_from_headers(ctx);
                return true;
            }
            "envelope.from" => Envelope::From,
            "envelope.to" => Envelope::To,
            // Destinataire d'origine (`envelope-dsn`) : hors du profil, sans effet.
            "envelope.orig_to" | "envelope.auth" => return true,
            _ => return false,
        };
        let value = parse_envelope_address(value)
            .unwrap_or_default()
            .to_string();
        self.envelope.retain(|(existing, _)| *existing != kind);
        self.envelope.push((kind, value));
        self.apply_envelope(ctx);
        true
    }

    fn test_message(&mut self, ctx: &mut Context<'x>, rest: &[String]) -> bool {
        let found = match rest.first().map(String::as_str) {
            Some(":smtp") => rest
                .get(1)
                .and_then(|index| index.parse::<usize>().ok())
                .and_then(|index| self.smtp.get(index))
                .map(|(from, to, raw)| (Some((from.clone(), to.clone())), raw.clone())),
            Some(":folder") => rest
                .get(1)
                .zip(rest.get(2).and_then(|index| index.parse::<usize>().ok()))
                .and_then(|(folder, index)| self.folders.get(folder)?.get(index))
                .map(|raw| (None, raw.clone())),
            _ => None,
        };
        let Some((to, raw)) = found else {
            return false;
        };
        let Some(message) = self.keep_message(&raw) else {
            return false;
        };
        self.message = message;
        ctx.set_message(message);
        match to {
            Some((from, to)) => {
                self.envelope = vec![(Envelope::From, from), (Envelope::To, to)];
                self.apply_envelope(ctx);
            }
            None => self.envelope_from_headers(ctx),
        }
        true
    }

    /// Enveloppe tirée des en-têtes du message posé, comme le banc de Pigeonhole
    /// (`testsuite_message_set_data`) : destinataire `Envelope-To` ou `To`, expéditeur
    /// `Return-Path`, `Sender` ou `From`, adresses par défaut sinon.
    fn envelope_from_headers(&mut self, ctx: &mut Context<'x>) {
        let message = self.message;
        let first = |names: &[&str]| names.iter().find_map(|name| header_address(message, name));
        let to = first(&["Envelope-To", "To"]).unwrap_or_else(|| "recipient@example.com".into());
        let from = first(&["Return-Path", "Sender", "From"])
            .unwrap_or_else(|| "sender@example.com".into());
        self.envelope = vec![(Envelope::From, from), (Envelope::To, to)];
        self.apply_envelope(ctx);
    }

    fn test_script_run(&mut self) -> bool {
        let Some(sieve) = self.compiled.clone() else {
            return false;
        };
        let arena: &'x Arena = self.arena;
        let script: &'x Sieve<'static> = arena.keep_script(sieve);
        let deadline = Instant::now().checked_add(BENCH_DEADLINE);
        let mut ctx = Context::new(&self.runtime.inner, self.message, script, arena, deadline);
        self.apply_envelope(&mut ctx);
        // Les actions du script principal déjà remises restent à part pendant le sous-script.
        let main = std::mem::take(&mut self.nested);
        let finished = matches!(ctx.run(self), Ok(Status::Finished));
        self.result = std::mem::replace(&mut self.nested, main);
        self.script_ran = true;
        finished
    }

    fn result_actions(&mut self, ctx: &mut Context<'x>) -> Vec<Done> {
        // Résultat du script principal en cours : actions déjà remises au banc, actions pas
        // encore remises, puis `keep` explicite ou garde implicite, sur le message modifié
        // par `editheader` s'il l'a été (comme `test_result_execute` de Pigeonhole).
        if !self.script_ran && ctx.explicit_keep.is_none() && ctx.final_action.is_some() {
            if let Some(created) = ctx.build_message_id() {
                self.nested.push(created);
                ctx.final_action = Some(Action::Keep {
                    flags: &[],
                    message_id: ctx.main_message_id,
                    explicit: false,
                });
            }
        }
        let last = ctx.explicit_keep.as_ref().or(ctx.final_action.as_ref());
        let (actions, base): (Vec<&Action<'x>>, &[u8]) = if self.script_ran {
            (self.result.iter().collect(), self.message.raw())
        } else {
            (
                self.nested
                    .iter()
                    .chain(ctx.actions.iter())
                    .chain(last)
                    .collect(),
                ctx.message.raw(),
            )
        };
        let message_of = |id: usize| -> Vec<u8> {
            actions
                .iter()
                .find_map(|action| match action {
                    Action::CreatedMessage {
                        message_id,
                        message,
                    } if *message_id == id => Some(message.clone()),
                    _ => None,
                })
                .unwrap_or_else(|| base.to_vec())
        };
        let mut done = actions
            .iter()
            .filter_map(|action| {
                Some(match action {
                    Action::Keep { message_id, .. } => Done {
                        name: "keep",
                        target: "INBOX".to_string(),
                        message: message_of(*message_id),
                    },
                    Action::FileInto {
                        folder, message_id, ..
                    } => Done {
                        name: "store",
                        target: folder.to_string(),
                        message: message_of(*message_id),
                    },
                    Action::Discard => Done {
                        name: "discard",
                        target: String::new(),
                        message: Vec::new(),
                    },
                    Action::Reject { .. } => Done {
                        name: "reject",
                        target: String::new(),
                        message: Vec::new(),
                    },
                    Action::SendMessage {
                        source,
                        recipient,
                        message_id,
                    } => Done {
                        name: match source {
                            MessageSource::Redirect => "redirect",
                            MessageSource::Vacation => "vacation",
                        },
                        target: recipient.to_string(),
                        message: message_of(*message_id),
                    },
                    Action::CreatedMessage { .. } => return None,
                })
            })
            .collect::<Vec<Done>>();
        // Un même dossier n'est rempli qu'une fois, et `fileinto "INBOX"` se confond avec
        // `keep`, comme le fait l'inscription de Lyxal (`fn::mail_delivery_commit`) et le
        // résultat de Pigeonhole.
        let has_keep = done.iter().any(|action| action.name == "keep");
        let mut stored: Vec<String> = Vec::new();
        done.retain(|action| {
            if action.name != "store" {
                return true;
            }
            if has_keep && action.target.eq_ignore_ascii_case("INBOX") {
                return false;
            }
            if stored.contains(&action.target) {
                return false;
            }
            stored.push(action.target.clone());
            true
        });
        done
    }
}

impl<'x> Handler<'x> for Bench<'x> {
    fn include_script(&mut self, _ctx: &Context<'x>, name: &str) -> Reply<Option<&'x Sieve<'x>>> {
        let candidates = [
            format!("{name}.sieve"),
            format!("included/{name}.sieve"),
            format!("included-personal/{name}.sieve"),
        ];
        for candidate in candidates {
            if self.dir.join(&candidate).is_file() {
                return Reply::Ready(self.compile_file(&candidate).ok().map(|sieve| {
                    let arena: &'x Arena = self.arena;
                    let script: &'x Sieve<'x> = arena.keep_script(sieve);
                    script
                }));
            }
        }
        Reply::Ready(None)
    }

    fn mailbox_exists(
        &mut self,
        _ctx: &Context<'x>,
        mailboxes: &[Mailbox<'_>],
        special_use: &[&str],
    ) -> Reply<bool> {
        // Aucun dossier du banc ne porte d'usage particulier (SPECIAL-USE).
        if !special_use.is_empty() {
            return Reply::Ready(false);
        }
        Reply::Ready(mailboxes.iter().all(|mailbox| match mailbox {
            Mailbox::Name(name) => self.folders.contains_key(*name),
            Mailbox::Id(_) => false,
        }))
    }

    fn duplicate_id(
        &mut self,
        _ctx: &Context<'x>,
        kind: SeenKind,
        id: &str,
        _expiry: u64,
        _last: bool,
    ) -> Reply<bool> {
        // Pigeonhole n'a pas de base des réponses d'absence déjà faites dans sa suite
        // (`duplicate_check` absent) : une réponse d'absence n'est jamais « déjà faite ».
        if kind == SeenKind::Vacation {
            return Reply::Ready(false);
        }
        Reply::Ready(!self.seen.insert((kind, id.to_string())))
    }

    fn action(&mut self, _ctx: &Context<'x>, action: Action<'x>) -> Reply<()> {
        self.nested.push(action);
        Reply::Ready(())
    }

    fn test_command(&mut self, _ctx: &Context<'x>, arguments: &[Variable<'x>]) -> Reply<bool> {
        self.pending = Some(
            arguments
                .iter()
                .map(|argument| argument.to_string().into_owned())
                .collect(),
        );
        Reply::Pending
    }
}

/// `:count <relation> <n>` ou `:index <i> <nom>` sur les noms des actions du résultat.
fn result_matches(names: &[&str], rest: &[String]) -> bool {
    match rest.first().map(String::as_str) {
        Some(":count") => compare_count(names.len(), rest),
        Some(":index") => rest
            .get(1)
            .and_then(|index| index.parse::<usize>().ok())
            .and_then(|index| names.get(index.checked_sub(1)?))
            .zip(rest.last())
            .is_some_and(|(name, wanted)| name == wanted),
        _ => false,
    }
}

/// `:count <relation> <n>` ou `:index <i> [:is|:contains|:matches] <motif>` sur les erreurs.
fn error_matches(errors: &[String], rest: &[String]) -> bool {
    match rest.first().map(String::as_str) {
        Some(":count") => compare_count(errors.len(), rest),
        Some(":index") => {
            let Some(error) = rest
                .get(1)
                .and_then(|index| index.parse::<usize>().ok())
                .and_then(|index| errors.get(index.checked_sub(1)?))
            else {
                return false;
            };
            let Some(pattern) = rest.last() else {
                return false;
            };
            if rest.iter().any(|arg| arg == ":contains") {
                error.contains(pattern.as_str())
            } else if rest.iter().any(|arg| arg == ":matches") {
                glob(error.as_bytes(), pattern.as_bytes())
            } else {
                error == pattern
            }
        }
        _ => false,
    }
}

fn compare_count(count: usize, rest: &[String]) -> bool {
    let Some(relation) = rest.get(1) else {
        return false;
    };
    let Some(wanted) = rest.last().and_then(|value| value.parse::<usize>().ok()) else {
        return false;
    };
    match relation.as_str() {
        "eq" => count == wanted,
        "ne" => count != wanted,
        "gt" => count > wanted,
        "ge" => count >= wanted,
        "lt" => count < wanted,
        "le" => count <= wanted,
        _ => false,
    }
}

/// Première adresse d'un en-tête du message, `None` si absent ou vide.
fn header_address(message: &Message<'_>, name: &str) -> Option<String> {
    let value = message.headers().value(name)?;
    if let Some(address) = value
        .as_address()
        .and_then(|address| address.first())
        .and_then(|address| address.address())
    {
        return Some(address.to_string()).filter(|address| !address.is_empty());
    }
    value
        .as_text()
        .and_then(parse_envelope_address)
        .map(|address| address.to_string())
        .filter(|address| !address.is_empty())
}

fn crlf(text: &str) -> Vec<u8> {
    let mut out = Vec::with_capacity(text.len() + text.len() / 32);
    let mut last = 0u8;
    for &byte in text.as_bytes() {
        if byte == b'\n' && last != b'\r' {
            out.push(b'\r');
        }
        out.push(byte);
        last = byte;
    }
    out
}

/// `*` et `?` de `:matches`, sans échappement.
fn glob(text: &[u8], pattern: &[u8]) -> bool {
    let (mut t, mut p) = (0, 0);
    let mut star: Option<(usize, usize)> = None;
    while t < text.len() {
        match pattern.get(p) {
            Some(b'*') => {
                star = Some((p, t));
                p += 1;
            }
            Some(c) if *c == b'?' || Some(c) == text.get(t) => {
                t += 1;
                p += 1;
            }
            _ => match star {
                Some((sp, st)) => {
                    p = sp + 1;
                    t = st + 1;
                    star = Some((sp, st + 1));
                }
                None => return false,
            },
        }
    }
    pattern[p..].iter().all(|c| *c == b'*')
}

fn run_file(path: &Path, compiler: &Compiler, runtime: &Runtime) -> FileReport {
    let mut report = FileReport {
        path: path.display().to_string(),
        ..FileReport::default()
    };
    let script = match std::fs::read(path) {
        Ok(script) => script,
        Err(err) => {
            report.aborted = Some(err.to_string());
            return report;
        }
    };
    let compiled = match compiler.compile(&script) {
        Ok(compiled) => compiled,
        Err(err) => {
            report.refused = Some(err.to_string());
            return report;
        }
    };
    let mut arena = Arena::new();
    arena.prepare(BENCH_MEMORY);
    let arena = &arena;
    let message = match MessageParser::default().parse(DEFAULT_MESSAGE) {
        Some(message) => arena.keep_message(message.into_owned()),
        None => {
            report.aborted = Some("message vide illisible".to_string());
            return report;
        }
    };
    let mut bench = Bench {
        dir: path.parent().map(Path::to_path_buf).unwrap_or_default(),
        compiler,
        runtime,
        arena,
        message,
        envelope: Vec::new(),
        compiled: None,
        errors: Vec::new(),
        result: Vec::new(),
        script_ran: false,
        folders: [("INBOX".to_string(), Vec::new())].into_iter().collect(),
        smtp: Vec::new(),
        seen: AHashSet::new(),
        pending: None,
        nested: Vec::new(),
        tests: Vec::new(),
    };
    let script: &Sieve<'static> = arena.keep_script(compiled.sieve);
    let deadline = Instant::now().checked_add(BENCH_DEADLINE);
    let mut ctx = Context::new(&runtime.inner, message, script, arena, deadline);
    bench.envelope_from_headers(&mut ctx);
    loop {
        match ctx.run(&mut bench) {
            Ok(Status::Finished) => break,
            Ok(Status::Pending) => {
                let args = bench.pending.take().unwrap_or_default();
                let value = bench.command(&mut ctx, &args);
                ctx.resume(Input::Bool(value));
            }
            Err(err) => {
                report.aborted = Some(err.to_string());
                break;
            }
        }
    }
    report.tests = bench.tests;
    report
}

fn collect(dir: &Path, files: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    let mut entries: Vec<PathBuf> = entries.filter_map(|e| e.ok().map(|e| e.path())).collect();
    entries.sort();
    for path in entries {
        if path.is_dir() {
            collect(&path, files);
        } else if path.extension().is_some_and(|ext| ext == "svtest") {
            files.push(path);
        }
    }
}

#[test]
fn pigeonhole() {
    let root = std::env::var_os("PIGEONHOLE_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.sources/pigeonhole"))
        .join("tests");
    if !root.is_dir() {
        println!(
            "Pigeonhole absent ({}) : suite non exécutée",
            root.display()
        );
        return;
    }
    let compiler = Compiler::new(
        &Profile::lyxal(),
        CompileLimits {
            max_script_bytes: 1024 * 1024,
            max_string_bytes: 1024 * 1024,
            ..CompileLimits::default()
        },
    );
    let runtime = Runtime::new(
        &Profile::lyxal(),
        RunLimits {
            max_instructions: 50_000_000,
            max_memory_bytes: BENCH_MEMORY,
            deadline: BENCH_DEADLINE,
            max_out_messages: 100,
            max_redirects: 100,
            max_variable_bytes: 1024 * 1024,
            max_body_bytes: 64 * 1024 * 1024,
            ..RunLimits::default()
        },
        "testsuite.example.com",
    );
    let mut files = Vec::new();
    collect(&root, &mut files);
    // `PIGEONHOLE_FILTER` : ne lance que les fichiers dont le chemin contient ce texte.
    let filter = std::env::var("PIGEONHOLE_FILTER").ok();
    if let Some(filter) = &filter {
        files.retain(|path| path.display().to_string().contains(filter.as_str()));
    }
    let (mut refused, mut aborted, mut passed, mut failed, mut unsupported) = (0, 0, 0, 0, 0);
    for path in &files {
        let report = run_file(path, &compiler, &runtime);
        let name = report
            .path
            .strip_prefix(&root.display().to_string())
            .unwrap_or(&report.path)
            .to_string();
        if let Some(reason) = &report.refused {
            refused += 1;
            println!("REFUSÉ   {name} : {reason}");
            continue;
        }
        let (mut ok, mut ko, mut na) = (0, 0, 0);
        for test in &report.tests {
            if !test.unsupported.is_empty() {
                na += 1;
            } else if test.failures.is_empty() {
                ok += 1;
            } else {
                ko += 1;
            }
        }
        passed += ok;
        failed += ko;
        unsupported += na;
        match &report.aborted {
            Some(reason) => {
                aborted += 1;
                println!("ARRÊTÉ   {name} : {ok} réussis, {ko} en échec, {na} non pris en charge ; {reason}");
            }
            None => {
                println!("EXÉCUTÉ  {name} : {ok} réussis, {ko} en échec, {na} non pris en charge")
            }
        }
        for test in report.tests.iter().filter(|test| !test.failures.is_empty()) {
            println!(
                "    échec « {} » : {}",
                test.name,
                test.failures.join(" ; ")
            );
        }
    }
    println!(
        "Pigeonhole : {} fichiers, {} refusés par le profil, {} arrêtés ; tests : {} réussis, {} en échec, {} non pris en charge",
        files.len(),
        refused,
        aborted,
        passed,
        failed,
        unsupported
    );
    assert!(
        filter.is_some() || passed >= PASSED_FLOOR,
        "régression : {passed} < {PASSED_FLOOR}"
    );
}
