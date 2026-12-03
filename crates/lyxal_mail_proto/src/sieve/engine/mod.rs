/*
 * SPDX-FileCopyrightText: 2020 Stalwart Labs LLC <hello@stalw.art>
 *
 * SPDX-License-Identifier: AGPL-3.0-only
 */
// Modifié pour Lyxal OS (sous-lot 10a du programme courrier) : porté de Stalwart `sieve`
// (`src/lib.rs`, commit 3adead9, option AGPL de la double licence). Changements : racine
// interne du module `lyxal_mail_proto::sieve` (la façade publique est écrite pour Lyxal dans
// `sieve/mod.rs`) ; arène de l'exécution empruntée en lecture (`&'x Arena`), sans `unsafe` ;
// échéance de temps et plafond du texte lu par `body` ajoutés ; fonctions extérieures,
// métadonnées, listes extérieures et notifications non portées.

use ahash::{AHashMap, AHashSet};
use compiler::grammar::Capability;
use mail_parser::{HeaderName, Message, PartId};
use runtime::{
    context::{Frame, Pending},
    handler::Action,
    message::{body::BodyCache, edits::Edits, parts::PartCursor},
    RuntimeError, Variable,
};
use std::{
    borrow::Cow,
    cell::{Cell, RefCell},
    time::Instant,
};

pub(crate) mod bytecode;
pub(crate) mod compiler;
mod regex;
pub(crate) mod runtime;
pub(crate) mod sieve;

pub(crate) use runtime::Arena;
pub(crate) use sieve::Sieve;

pub(crate) const MAX_MATCH_VARIABLES: u32 = 63;

#[derive(Clone)]
pub(crate) struct Compiler {
    pub(crate) max_script_size: usize,
    pub(crate) max_string_size: usize,
    pub(crate) max_variable_name_size: usize,
    pub(crate) max_nested_blocks: usize,
    pub(crate) max_nested_tests: usize,
    pub(crate) max_nested_foreverypart: usize,
    pub(crate) max_match_variables: usize,
    pub(crate) max_local_variables: usize,
    pub(crate) max_header_size: usize,
    pub(crate) max_includes: usize,
    pub(crate) allowed_capabilities: AHashSet<Capability>,
}

#[derive(Debug, Clone)]
pub(crate) struct Runtime {
    pub(crate) allowed_capabilities: AHashSet<Capability>,
    pub(crate) protected_headers: Vec<HeaderName<'static>>,
    pub(crate) environment: AHashMap<Cow<'static, str>, Variable<'static>>,
    pub(crate) local_hostname: Cow<'static, str>,

    pub(crate) max_nested_includes: usize,
    pub(crate) cpu_limit: usize,
    pub(crate) memory_limit: usize,
    pub(crate) max_variable_size: usize,
    pub(crate) max_redirects: usize,
    pub(crate) max_received_headers: usize,
    pub(crate) max_header_size: usize,
    pub(crate) max_out_messages: usize,
    pub(crate) max_body_bytes: usize,

    pub(crate) default_vacation_expiry: u64,
    pub(crate) default_duplicate_expiry: u64,

    pub(crate) vacation_default_subject: Cow<'static, str>,
    pub(crate) vacation_subject_prefix: Cow<'static, str>,
}

pub(crate) struct Context<'x> {
    pub(crate) runtime: &'x Runtime,
    pub(crate) user_address: Cow<'x, str>,
    pub(crate) user_full_name: Cow<'x, str>,
    pub(crate) current_time: i64,
    pub(crate) deadline: Option<Instant>,
    pub(crate) subaddress: bool,

    pub(crate) message: &'x Message<'x>,
    pub(crate) message_size: usize,
    pub(crate) edits: Edits<'x>,
    pub(crate) body_cache: RefCell<BodyCache<'x>>,
    pub(crate) envelope: Vec<(Envelope, Variable<'x>)>,

    pub(crate) part: PartId,
    pub(crate) part_iter: PartCursor,
    pub(crate) part_iter_stack: Vec<(PartId, PartCursor)>,

    pub(crate) spam_status: SpamStatus,
    pub(crate) virus_status: VirusStatus,

    pub(crate) script: &'x Sieve<'x>,
    pub(crate) frames: Vec<Frame<'x>>,
    pub(crate) local_base: usize,
    pub(crate) match_base: usize,
    pub(crate) pos: usize,
    pub(crate) test_result: bool,
    pub(crate) pending: Pending<'x>,
    pub(crate) error: Option<RuntimeError>,
    pub(crate) rejected: bool,
    pub(crate) included: Vec<&'x str>,
    pub(crate) vars_global: AHashMap<Cow<'x, str>, Variable<'x>>,
    pub(crate) vars_env: AHashMap<Cow<'static, str>, Variable<'x>>,
    pub(crate) vars_local: Vec<Variable<'x>>,
    pub(crate) vars_match: Vec<Variable<'x>>,

    pub(crate) flags: Vec<&'x str>,
    pub(crate) actions: Vec<Action<'x>>,
    /// Garde implicite (`Keep`) ou `Discard` : annulés par `keep`, `fileinto`, `redirect`,
    /// `discard` et `reject`.
    pub(crate) final_action: Option<Action<'x>>,
    /// Dernier `keep` explicite, rangé à part : `redirect`, `fileinto` et `discard` n'annulent
    /// que la garde implicite (RFC 5228, §2.10.2 et §4.4).
    pub(crate) explicit_keep: Option<Action<'x>>,
    pub(crate) last_message_id: usize,
    pub(crate) main_message_id: usize,

    pub(crate) has_changes: bool,
    pub(crate) oom: Cell<bool>,
    pub(crate) dynamic_regexes: RefCell<AHashMap<&'x str, Option<::regex::Regex>>>,
    pub(crate) num_redirects: usize,
    pub(crate) num_instructions: usize,
    pub(crate) num_scanned_bytes: usize,
    pub(crate) num_out_messages: usize,

    pub(crate) arena: &'x Arena,
}

#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash)]
#[repr(u8)]
pub(crate) enum Envelope {
    From = 0,
    To = 1,
    ByTimeAbsolute = 2,
    ByTimeRelative = 3,
    ByMode = 4,
    ByTrace = 5,
    Notify = 6,
    Orcpt = 7,
    Ret = 8,
    Envid = 9,
}

impl Envelope {
    #[inline(always)]
    pub(crate) fn from_code(code: u8) -> Envelope {
        match code {
            0 => Envelope::From,
            1 => Envelope::To,
            2 => Envelope::ByTimeAbsolute,
            3 => Envelope::ByTimeRelative,
            4 => Envelope::ByMode,
            5 => Envelope::ByTrace,
            6 => Envelope::Notify,
            7 => Envelope::Orcpt,
            8 => Envelope::Ret,
            _ => Envelope::Envid,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct FileCarbonCopy<T> {
    pub mailbox: T,
    pub mailbox_id: Option<T>,
    pub create: bool,
    pub flags: Box<[T]>,
    pub special_use: Option<T>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum SpamStatus {
    Unknown,
    Ham,
    MaybeSpam(f64),
    Spam,
}

#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash)]
pub(crate) enum VirusStatus {
    Unknown,
    Clean,
    Replaced,
    Cured,
    MaybeVirus,
    Virus,
}
