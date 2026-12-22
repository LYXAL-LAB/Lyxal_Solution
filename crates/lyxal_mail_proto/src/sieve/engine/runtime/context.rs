/*
 * SPDX-FileCopyrightText: 2020 Stalwart Labs LLC <hello@stalw.art>
 *
 * SPDX-License-Identifier: AGPL-3.0-only
 */
// Modifié pour Lyxal OS (sous-lot 10a du programme courrier) : porté de Stalwart `sieve`
// (`src/runtime/context.rs`, commit 3adead9, option AGPL de la double licence). Changements :
// arène empruntée en lecture (`&'x Arena`) et allocations par les méthodes `try_alloc_*` de
// `bumpalo`, sans allongement de durée de vie (`extend` et ses trois appels retirés, plan §4.3) ;
// message vide statique ; script inclus remis en `Arc` et gardé par l'arène ; échéance de temps
// contrôlée toutes les 256 instructions ; `include :global` non porté (refusé à la
// compilation) ; fonctions, métadonnées et réglages `with_*` non portés ; commande d'essai par
// `Handler::test_command`.

use super::message::{
    edits::Edits,
    parts::{PartCursor, Scope, EMPTY_MESSAGE, ROOT_PART},
};
use super::Arena;
use super::{
    handler::{Action, Handler, Input, Reply, Status},
    tests::TestResult,
    variable::Array,
    RuntimeError, Variable,
};
use crate::sieve::engine::{
    bytecode::{
        cursor::Cursor,
        ops,
        rec::{tag, Rec},
    },
    compiler::grammar::Capability,
    Context, Runtime, Sieve, SpamStatus, VirusStatus,
};
use ahash::AHashMap;
use mail_parser::{Message, PartId};
use std::{
    borrow::Cow,
    cell::{Cell, RefCell},
    time::Instant,
};

/// Période, en instructions, du contrôle de l'échéance de temps (plan du lot 10, §4.2).
const DEADLINE_CHECK_PERIOD: usize = 256;

#[derive(Clone, Copy)]
pub(crate) struct Frame<'x> {
    pub(crate) script: &'x Sieve<'x>,
    pub(crate) prev_pos: usize,
    pub(crate) local_base: usize,
    pub(crate) match_base: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Pending<'x> {
    Idle,
    Test { is_not: bool },
    Include { name: &'x str, optional: bool },
    Action,
    Finished,
    Aborted,
}

impl<'x> Context<'x> {
    pub(crate) fn new(
        runtime: &'x Runtime,
        message: &'x Message<'x>,
        script: &'x Sieve<'x>,
        arena: &'x Arena,
        deadline: Option<Instant>,
    ) -> Self {
        let message_size = message.raw().len();
        let message = if message.part(ROOT_PART).is_some() {
            message
        } else {
            &EMPTY_MESSAGE
        };
        Context {
            runtime,
            deadline,
            subaddress: true,
            message,
            script,
            frames: Vec::with_capacity(2),
            local_base: 0,
            match_base: 0,
            part: ROOT_PART,
            part_iter: PartCursor::default(),
            part_iter_stack: Vec::new(),
            pos: 0,
            test_result: false,
            pending: Pending::Idle,
            error: None,
            rejected: false,
            included: Vec::new(),
            vars_global: AHashMap::new(),
            vars_env: AHashMap::new(),
            vars_local: Vec::with_capacity(script.num_vars()),
            vars_match: Vec::with_capacity(script.num_match_vars()),
            envelope: Vec::new(),
            message_size,
            edits: Edits::default(),
            body_cache: RefCell::new(Vec::new()),
            final_action: Some(Action::Keep {
                flags: &[],
                message_id: 0,
                explicit: false,
            }),
            explicit_keep: None,
            flags: Vec::new(),
            actions: Vec::new(),
            has_changes: false,
            oom: Cell::new(false),
            dynamic_regexes: RefCell::new(AHashMap::new()),
            user_address: "".into(),
            user_full_name: "".into(),
            current_time: super::platform::unix_time(),
            num_redirects: 0,
            redirect_targets: Vec::new(),
            num_instructions: 0,
            num_scanned_bytes: 0,
            num_out_messages: 0,
            last_message_id: 0,
            main_message_id: 0,
            virus_status: VirusStatus::Unknown,
            spam_status: SpamStatus::Unknown,
            arena,
        }
    }

    #[inline(always)]
    pub(crate) fn alloc_str(&self, s: &str) -> &'x str {
        if s.is_empty() {
            return "";
        }
        let arena: &'x Arena = self.arena;
        match arena.bump.try_alloc_str(s) {
            Ok(text) => text,
            Err(_) => {
                self.note_oom();
                ""
            }
        }
    }

    #[inline(always)]
    pub(crate) fn alloc_string(&self, s: String) -> &'x str {
        self.alloc_str(&s)
    }

    pub(crate) fn alloc_strs(&self, items: &[&'x str]) -> &'x [&'x str] {
        if items.is_empty() {
            return &[];
        }
        let arena: &'x Arena = self.arena;
        match arena.bump.try_alloc_slice_copy(items) {
            Ok(slice) => slice,
            Err(_) => {
                self.note_oom();
                &[]
            }
        }
    }

    pub(crate) fn alloc_variables(&self, items: Vec<Variable<'x>>) -> &'x [Variable<'x>] {
        match self.try_alloc_variables(items) {
            Ok(slice) => slice,
            Err(_) => {
                self.note_oom();
                &[]
            }
        }
    }

    pub(crate) fn try_alloc_variables<I>(
        &self,
        items: I,
    ) -> Result<&'x [Variable<'x>], RuntimeError>
    where
        I: IntoIterator<Item = Variable<'x>>,
        I::IntoIter: ExactSizeIterator,
    {
        let items = items.into_iter();
        if items.len() == 0 {
            return Ok(&[]);
        }
        let arena: &'x Arena = self.arena;
        arena
            .bump
            .try_alloc_slice_fill_iter(items.map(|v| self.intern(v)))
            .map(|slice| &*slice)
            .map_err(|_| RuntimeError::MemoryLimitReached)
    }

    #[inline(always)]
    pub(crate) fn intern(&self, value: Variable<'x>) -> Variable<'x> {
        match value {
            Variable::String(Cow::Owned(s)) => Variable::String(Cow::Borrowed(self.alloc_str(&s))),
            Variable::Array(Array::Owned(items)) => {
                Variable::Array(Array::Borrowed(self.alloc_variables(items)))
            }
            value => value,
        }
    }

    #[inline(always)]
    pub(crate) fn intern_cow(&self, value: Cow<'x, str>) -> &'x str {
        match value {
            Cow::Borrowed(s) => s,
            Cow::Owned(s) => self.alloc_str(&s),
        }
    }

    #[cold]
    pub(crate) fn note_oom(&self) {
        self.oom.set(true);
    }

    pub(crate) fn run<H: Handler<'x>>(&mut self, handler: &mut H) -> Result<Status, RuntimeError> {
        match self.pending {
            Pending::Idle => {
                self.pending = Pending::Action;
                self.push_frame(self.script);
            }
            Pending::Finished => return Ok(Status::Finished),
            Pending::Aborted => {
                return match self.error.take() {
                    Some(err) => Err(err),
                    None => self.finish(handler),
                };
            }
            Pending::Action => (),
            _ => return Err(RuntimeError::AwaitingInput),
        }

        // Échéance contrôlée à chaque reprise : elle compte l'attente des réponses de
        // l'appelant, pas seulement les instructions.
        if self.deadline_passed() {
            return Err(self.abort(RuntimeError::Deadline));
        }

        match self.flush_actions(handler) {
            Ok(true) => (),
            Ok(false) => return Ok(Status::Pending),
            Err(err) => return Err(self.abort(err)),
        }

        if self.frames.is_empty() {
            return self.finish(handler);
        }

        let cpu_limit = self.runtime.cpu_limit;

        'outer: loop {
            if self.frames.is_empty() {
                return self.finish(handler);
            }
            let script = self.script;
            let mut cur = Cursor::new(script.code(), self.pos);

            while !cur.at_end() {
                self.num_instructions += 1;
                if self.num_instructions > cpu_limit {
                    return Err(self.abort(RuntimeError::CPULimitReached));
                }
                if self.num_instructions.is_multiple_of(DEADLINE_CHECK_PERIOD)
                    && self.deadline_passed()
                {
                    return Err(self.abort(RuntimeError::Deadline));
                }
                if self.oom.get() {
                    return Err(self.abort(RuntimeError::MemoryLimitReached));
                }
                let op = cur.u8()?;

                match op {
                    ops::Jz::OP => {
                        let jump = ops::Jz::decode(&mut cur)?;
                        if !self.test_result {
                            cur.pos = jump.target.0 as usize;
                        }
                        continue;
                    }
                    ops::Jnz::OP => {
                        let jump = ops::Jnz::decode(&mut cur)?;
                        if self.test_result {
                            cur.pos = jump.target.0 as usize;
                        }
                        continue;
                    }
                    ops::Jmp::OP => {
                        let jump = ops::Jmp::decode(&mut cur)?;
                        cur.pos = jump.target.0 as usize;
                        continue;
                    }
                    ops::Clear::OP => {
                        let clear = ops::Clear::decode(&mut cur)?;
                        self.exec_clear(&clear);
                        continue;
                    }
                    ops::Discard::OP => {
                        self.final_action = Some(Action::Discard);
                        continue;
                    }
                    ops::Stop::OP => {
                        self.pos = cur.pos;
                        self.frames.clear();
                        return self.finish(handler);
                    }
                    ops::Return::OP => {
                        self.pos = cur.pos;
                        self.pop_frame();
                        continue 'outer;
                    }
                    _ => (),
                }

                match self.exec_op(op, &mut cur, handler) {
                    Ok(Flow::Continue) => (),
                    Ok(Flow::Jump(target)) => {
                        cur.pos = target;
                    }
                    Ok(Flow::Switch) => {
                        continue 'outer;
                    }
                    Ok(Flow::Pending) => {
                        return Ok(Status::Pending);
                    }
                    Err(err) => {
                        return Err(self.abort(err));
                    }
                }
            }

            self.pos = cur.pos;
            self.pop_frame();
        }
    }

    #[inline(always)]
    fn exec_op<H: Handler<'x>>(
        &mut self,
        op: u8,
        cur: &mut Cursor<'x>,
        handler: &mut H,
    ) -> Result<Flow, RuntimeError> {
        let script = self.script;
        let flow = match op {
            ops::TestHeader::OP => {
                let test = ops::TestHeader::decode(cur)?;
                self.pos = cur.pos;
                {
                    let result = self.test_header(script, &test)?;
                    self.test_outcome(result)
                }
            }
            ops::TestString::OP => {
                let test = ops::TestString::decode(cur)?;
                self.pos = cur.pos;
                {
                    let result = self.test_string(script, &test, false)?;
                    self.test_outcome(result)
                }
            }
            ops::TestEnvironment::OP => {
                let test = ops::TestEnvironment::decode(cur)?;
                self.pos = cur.pos;
                {
                    let result = self.test_environment(script, &test)?;
                    self.test_outcome(result)
                }
            }
            ops::TestAddress::OP => {
                let test = ops::TestAddress::decode(cur)?;
                self.pos = cur.pos;
                {
                    let result = self.test_address(script, &test)?;
                    self.test_outcome(result)
                }
            }
            ops::TestEnvelope::OP => {
                let test = ops::TestEnvelope::decode(cur)?;
                self.pos = cur.pos;
                {
                    let result = self.test_envelope(script, &test)?;
                    self.test_outcome(result)
                }
            }
            ops::TestExists::OP => {
                let test = ops::TestExists::decode(cur)?;
                self.pos = cur.pos;
                {
                    let result = self.test_exists(script, &test)?;
                    self.test_outcome(result)
                }
            }
            ops::TestSize::OP => {
                let test = ops::TestSize::decode(cur)?;
                self.pos = cur.pos;
                self.test_outcome(self.test_size(&test))
            }
            ops::TestBody::OP => {
                let test = ops::TestBody::decode(cur)?;
                self.pos = cur.pos;
                {
                    let result = self.test_body(script, &test)?;
                    self.test_outcome(result)
                }
            }
            ops::TestDate::OP => {
                let test = ops::TestDate::decode(cur)?;
                self.pos = cur.pos;
                {
                    let result = self.test_date(script, &test)?;
                    self.test_outcome(result)
                }
            }
            ops::TestCurrentDate::OP => {
                let test = ops::TestCurrentDate::decode(cur)?;
                self.pos = cur.pos;
                {
                    let result = self.test_current_date(script, &test)?;
                    self.test_outcome(result)
                }
            }
            ops::TestDuplicate::OP => {
                let test = ops::TestDuplicate::decode(cur)?;
                self.pos = cur.pos;
                {
                    let result = self.test_duplicate(script, &test, handler)?;
                    self.test_outcome(result)
                }
            }
            ops::TestHasFlag::OP => {
                let test = ops::TestHasFlag::decode(cur)?;
                self.pos = cur.pos;
                {
                    let result = self.test_hasflag(script, &test)?;
                    self.test_outcome(result)
                }
            }
            ops::TestIhave::OP => {
                let test = ops::TestIhave::decode(cur)?;
                self.pos = cur.pos;
                {
                    let result = self.test_ihave(script, &test)?;
                    self.test_outcome(result)
                }
            }
            ops::TestMailboxExists::OP => {
                let test = ops::TestMailboxExists::decode(cur)?;
                self.pos = cur.pos;
                {
                    let result = self.test_mailbox_exists(script, &test, handler)?;
                    self.test_outcome(result)
                }
            }
            ops::TestMailboxIdExists::OP => {
                let test = ops::TestMailboxIdExists::decode(cur)?;
                self.pos = cur.pos;
                {
                    let result = self.test_mailbox_id_exists(script, &test, handler)?;
                    self.test_outcome(result)
                }
            }
            ops::TestSpecialUseExists::OP => {
                let test = ops::TestSpecialUseExists::decode(cur)?;
                self.pos = cur.pos;
                {
                    let result = self.test_special_use_exists(script, &test, handler)?;
                    self.test_outcome(result)
                }
            }
            ops::TestSpamTest::OP => {
                let test = ops::TestSpamTest::decode(cur)?;
                self.pos = cur.pos;
                {
                    let result = self.test_spamtest(script, &test)?;
                    self.test_outcome(result)
                }
            }
            ops::TestVirusTest::OP => {
                let test = ops::TestVirusTest::decode(cur)?;
                self.pos = cur.pos;
                {
                    let result = self.test_virustest(script, &test)?;
                    self.test_outcome(result)
                }
            }
            ops::TestVacation::OP => {
                let test = ops::TestVacation::decode(cur)?;
                self.pos = cur.pos;
                {
                    let result = self.test_vacation(script, &test, handler)?;
                    self.test_outcome(result)
                }
            }
            ops::TestTrue::OP => {
                self.pos = cur.pos;
                self.test_result = true;
                Flow::Continue
            }
            ops::TestFalse::OP => {
                self.pos = cur.pos;
                self.test_result = false;
                Flow::Continue
            }
            ops::TestInvalid::OP => {
                let test = ops::TestInvalid::decode(cur)?;
                return Err(RuntimeError::InvalidInstruction {
                    name: script.str(test.name)?.to_string(),
                    line_num: test.line_num,
                    line_pos: test.line_pos,
                });
            }
            ops::Set::OP => {
                let set = ops::Set::decode(cur)?;
                self.pos = cur.pos;
                self.exec_set(script, &set)?;
                self.flush(handler)?
            }
            ops::Keep::OP => {
                let keep = ops::Keep::decode(cur)?;
                self.pos = cur.pos;
                self.exec_keep(script, &keep)?;
                self.flush(handler)?
            }
            ops::FileInto::OP => {
                let fileinto = ops::FileInto::decode(cur)?;
                self.pos = cur.pos;
                self.exec_fileinto(script, &fileinto)?;
                self.flush(handler)?
            }
            ops::Redirect::OP => {
                let redirect = ops::Redirect::decode(cur)?;
                self.pos = cur.pos;
                self.exec_redirect(script, &redirect)?;
                self.flush(handler)?
            }
            ops::Reject::OP => {
                let reject = ops::Reject::decode(cur)?;
                self.pos = cur.pos;
                let reason = self.eval_value(script, reject.reason)?.into_string();
                self.final_action = None;
                self.explicit_keep = None;
                self.rejected = true;
                let reason = self.intern_cow(reason);
                self.actions.push(Action::Reject {
                    extended: reject.ereject,
                    reason,
                });
                self.flush(handler)?
            }
            ops::ForEveryPart::OP => {
                let fep = ops::ForEveryPart::decode(cur)?;
                self.pos = cur.pos;
                if let Some(next_part) = self.next_part() {
                    self.part = next_part;
                    Flow::Continue
                } else if let Some((prev_part, prev_iter)) = self.part_iter_stack.pop() {
                    self.part_iter = prev_iter;
                    self.part = prev_part;
                    Flow::Jump(fep.jz_pos.0 as usize)
                } else {
                    self.part = ROOT_PART;
                    Flow::Continue
                }
            }
            ops::ForEveryPartPush::OP => {
                self.pos = cur.pos;
                let part_iter = self
                    .current_part()
                    .map(|part| {
                        PartCursor::subtree(part, self.part_iter_stack.is_empty(), Scope::Message)
                    })
                    .unwrap_or_default();
                let prev_iter = std::mem::replace(&mut self.part_iter, part_iter);
                self.part_iter_stack.push((self.part, prev_iter));
                Flow::Continue
            }
            ops::ForEveryPartPop::OP => {
                let pop = ops::ForEveryPartPop::decode(cur)?;
                self.pos = cur.pos;
                for _ in 0..pop.num_pops {
                    if let Some((prev_part, prev_iter)) = self.part_iter_stack.pop() {
                        self.part_iter = prev_iter;
                        self.part = prev_part;
                    } else {
                        break;
                    }
                }
                Flow::Continue
            }
            ops::Replace::OP => {
                let replace = ops::Replace::decode(cur)?;
                self.pos = cur.pos;
                self.exec_replace(script, &replace)?;
                Flow::Continue
            }
            ops::Enclose::OP => {
                let enclose = ops::Enclose::decode(cur)?;
                self.pos = cur.pos;
                self.exec_enclose(script, &enclose)?;
                Flow::Continue
            }
            ops::ExtractText::OP => {
                let extract = ops::ExtractText::decode(cur)?;
                self.pos = cur.pos;
                self.exec_extracttext(script, &extract)?;
                self.flush(handler)?
            }
            ops::AddHeader::OP => {
                let add = ops::AddHeader::decode(cur)?;
                self.pos = cur.pos;
                self.exec_addheader(script, &add)?;
                Flow::Continue
            }
            ops::DeleteHeader::OP => {
                let delete = ops::DeleteHeader::decode(cur)?;
                self.pos = cur.pos;
                self.exec_deleteheader(script, &delete)?;
                Flow::Continue
            }
            ops::Vacation::OP => {
                let vacation = ops::Vacation::decode(cur)?;
                self.pos = cur.pos;
                self.exec_vacation(script, &vacation)?;
                self.flush(handler)?
            }
            ops::EditFlags::OP => {
                let flags = ops::EditFlags::decode(cur)?;
                self.pos = cur.pos;
                self.exec_editflags(script, &flags)?;
                Flow::Continue
            }
            ops::Include::OP => {
                let include = ops::Include::decode(cur)?;
                self.pos = cur.pos;
                self.exec_include(script, &include, handler)?
            }
            ops::Require::OP => {
                let require = ops::Require::decode(cur)?;
                self.pos = cur.pos;
                for rec in script.recs(require.capabilities)? {
                    let capability = Capability::from_rec(script, rec)?;
                    if !self.runtime.allowed_capabilities.contains(&capability) {
                        return Err(if let Capability::Other(not_supported) = capability {
                            RuntimeError::CapabilityNotSupported(not_supported)
                        } else {
                            RuntimeError::CapabilityNotAllowed(capability)
                        });
                    }
                }
                Flow::Continue
            }
            ops::Error::OP => {
                let error = ops::Error::decode(cur)?;
                self.pos = cur.pos;
                let message = self.eval_value(script, error.message)?;
                return Err(RuntimeError::ScriptErrorMessage(
                    message.to_string().into_owned(),
                ));
            }
            ops::Invalid::OP => {
                let invalid = ops::Invalid::decode(cur)?;
                return Err(RuntimeError::InvalidInstruction {
                    name: script.str(invalid.name)?.to_string(),
                    line_num: invalid.line_num,
                    line_pos: invalid.line_pos,
                });
            }
            #[cfg(feature = "sieve-testsuite")]
            ops::TestCmd::OP => {
                let cmd = ops::TestCmd::decode(cur)?;
                self.pos = cur.pos;
                {
                    let result = self.exec_test_cmd(script, cmd.arguments, false, handler)?;
                    self.test_outcome(result)
                }
            }
            #[cfg(feature = "sieve-testsuite")]
            ops::TestCmdTest::OP => {
                let cmd = ops::TestCmdTest::decode(cur)?;
                self.pos = cur.pos;
                {
                    let result = self.exec_test_cmd(script, cmd.arguments, cmd.is_not, handler)?;
                    self.test_outcome(result)
                }
            }
            _ => return Err(RuntimeError::InvalidBytecode),
        };
        Ok(flow)
    }

    #[inline(always)]
    fn test_outcome(&mut self, result: TestResult) -> Flow {
        match result {
            TestResult::Bool(value) => {
                self.test_result = value;
                Flow::Continue
            }
            TestResult::Pending { is_not } => {
                self.pending = Pending::Test { is_not };
                Flow::Pending
            }
        }
    }

    #[inline(always)]
    fn flush<H: Handler<'x>>(&mut self, handler: &mut H) -> Result<Flow, RuntimeError> {
        if self.oom.get() {
            return Err(RuntimeError::MemoryLimitReached);
        }
        if self.actions.is_empty() || self.flush_actions(handler)? {
            Ok(Flow::Continue)
        } else {
            Ok(Flow::Pending)
        }
    }

    fn flush_actions<H: Handler<'x>>(&mut self, handler: &mut H) -> Result<bool, RuntimeError> {
        let mut actions = std::mem::take(&mut self.actions).into_iter();
        while let Some(action) = actions.next() {
            match handler.action(self, action) {
                Reply::Ready(()) => (),
                Reply::Pending => {
                    let remaining: Vec<Action<'x>> = actions.collect();
                    self.actions = remaining;
                    self.pending = Pending::Action;
                    return Ok(false);
                }
            }
        }
        Ok(true)
    }

    fn deadline_passed(&self) -> bool {
        self.deadline
            .is_some_and(|deadline| Instant::now() >= deadline)
    }

    fn finish<H: Handler<'x>>(&mut self, handler: &mut H) -> Result<Status, RuntimeError> {
        // Aucun succès rendu après l'échéance ; une exécution arrêtée rend sa garde implicite.
        if self.pending != Pending::Aborted && self.deadline_passed() {
            return Err(self.abort(RuntimeError::Deadline));
        }
        self.frames.clear();
        // Un `keep` explicite l'emporte sur la garde implicite et sur `discard`, qui
        // n'annule que la garde implicite (RFC 5228, §4.4).
        let explicit_keep = self.explicit_keep.take();
        let final_action = explicit_keep.or_else(|| self.final_action.take());
        if let Some(action) = final_action {
            match action {
                Action::Keep {
                    flags,
                    message_id,
                    explicit,
                } => {
                    let create_message = if self.has_changes {
                        self.build_message_id()
                    } else {
                        None
                    };
                    let flags = if flags.is_empty() && !self.flags.is_empty() {
                        let flags = std::mem::take(&mut self.flags);
                        let flags = self.alloc_strs(&flags);
                        if self.oom.get() {
                            return Err(self.abort(RuntimeError::MemoryLimitReached));
                        }
                        flags
                    } else {
                        flags
                    };
                    if let Some(create_message) = create_message {
                        self.actions.push(create_message);
                        self.actions.push(Action::Keep {
                            flags,
                            message_id: self.main_message_id,
                            explicit,
                        });
                    } else {
                        self.actions.push(Action::Keep {
                            flags,
                            message_id,
                            explicit,
                        });
                    }
                }
                action => self.actions.push(action),
            }
        }
        match self.flush_actions(handler) {
            Ok(true) => {
                self.pending = Pending::Finished;
                Ok(Status::Finished)
            }
            Ok(false) => Ok(Status::Pending),
            Err(err) => Err(self.abort(err)),
        }
    }

    fn abort(&mut self, err: RuntimeError) -> RuntimeError {
        self.frames.clear();
        self.actions.clear();
        self.explicit_keep = None;
        if self.pending != Pending::Aborted && !self.rejected {
            self.final_action = Some(Action::Keep {
                flags: &[],
                message_id: 0,
                explicit: false,
            });
        }
        self.pending = Pending::Aborted;
        err
    }

    pub(crate) fn resume(&mut self, input: impl Into<Input>) {
        let input = input.into();
        match std::mem::replace(&mut self.pending, Pending::Action) {
            Pending::Test { is_not } => {
                self.test_result = matches!(input, Input::Bool(true)) ^ is_not;
            }
            Pending::Include { name, optional } => match input {
                Input::Script(Some(script)) => {
                    let arena: &'x Arena = self.arena;
                    self.push_included(name, arena.keep_script(script));
                }
                _ if optional => (),
                _ => {
                    let err = RuntimeError::ScriptNotFound(name.to_string());
                    self.error = Some(self.abort(err));
                }
            },
            Pending::Action => (),
            Pending::Idle => {
                self.pending = Pending::Idle;
            }
            Pending::Finished => {
                self.pending = Pending::Finished;
            }
            Pending::Aborted => {
                self.pending = Pending::Aborted;
            }
        }
    }

    fn push_included(&mut self, name: &'x str, script: &'x Sieve<'x>) {
        if !self.included.contains(&name) {
            self.included.push(name);
        }
        self.push_frame(script);
    }

    pub(crate) fn push_frame(&mut self, script: &'x Sieve<'x>) {
        self.frames.push(Frame {
            script: self.script,
            prev_pos: self.pos,
            local_base: self.vars_local.len(),
            match_base: self.vars_match.len(),
        });
        self.local_base = self.vars_local.len();
        self.match_base = self.vars_match.len();
        self.vars_local
            .resize_with(self.vars_local.len() + script.num_vars(), Variable::default);
        self.vars_match.resize_with(
            self.vars_match.len() + script.num_match_vars(),
            Variable::default,
        );
        self.script = script;
        self.pos = 0;
        self.test_result = false;
    }

    pub(crate) fn pop_frame(&mut self) {
        if let Some(frame) = self.frames.pop() {
            self.vars_local.truncate(frame.local_base);
            self.vars_match.truncate(frame.match_base);
            self.script = frame.script;
            self.pos = frame.prev_pos;
            self.local_base = self.frames.last().map_or(0, |f| f.local_base);
            self.match_base = self.frames.last().map_or(0, |f| f.match_base);
        }
    }

    #[inline(always)]
    pub(crate) fn local_base(&self) -> usize {
        self.local_base
    }

    #[inline(always)]
    pub(crate) fn match_base(&self) -> usize {
        self.match_base
    }

    fn exec_clear(&mut self, clear: &ops::Clear) {
        if clear.local_vars_num > 0 {
            let base = self.local_base() + clear.local_vars_idx as usize;
            if let Some(local_vars) = self
                .vars_local
                .get_mut(base..base + clear.local_vars_num as usize)
            {
                for local_var in local_vars.iter_mut() {
                    if !local_var.is_empty() {
                        *local_var = Variable::default();
                    }
                }
            }
        }
        if clear.match_vars != 0 {
            self.clear_match_variables(clear.match_vars);
        }
    }

    fn exec_include<H: Handler<'x>>(
        &mut self,
        script: &'x Sieve<'x>,
        include: &ops::Include,
        handler: &mut H,
    ) -> Result<Flow, RuntimeError> {
        let name = self.eval_value(script, include.value)?.into_string();
        if name.is_empty() {
            return Ok(Flow::Continue);
        }
        let script_name = self.intern_cow(name);
        if include.once && self.included.contains(&script_name) {
            return Ok(Flow::Continue);
        }
        if self.frames.len() >= self.runtime.max_nested_includes {
            return Err(RuntimeError::TooManyIncludes);
        }
        match handler.include_script(self, script_name) {
            Reply::Ready(Some(included)) => {
                self.push_included(script_name, included);
                Ok(Flow::Switch)
            }
            Reply::Ready(None) if include.optional => Ok(Flow::Continue),
            Reply::Ready(None) => Err(RuntimeError::ScriptNotFound(script_name.to_string())),
            Reply::Pending => {
                self.pending = Pending::Include {
                    name: script_name,
                    optional: include.optional,
                };
                Ok(Flow::Pending)
            }
        }
    }

    #[inline(always)]
    fn next_part(&mut self) -> Option<PartId> {
        let mut cursor = self.part_iter;
        let part = self.advance(&mut cursor);
        self.part_iter = cursor;
        part.map(|part| part.id())
    }

    /// Nom complet du titulaire, guillemets et barres obliques inverses échappés.
    pub(crate) fn set_user_full_name(&mut self, name: &str) {
        let mut escaped = String::with_capacity(name.len());
        for ch in name.chars() {
            if ['"', '\\'].contains(&ch) {
                escaped.push('\\');
            }
            escaped.push(ch);
        }
        self.user_full_name = escaped.into();
    }

    pub(crate) fn user_from_field(&self) -> String {
        if !self.user_full_name.is_empty() {
            format!("\"{}\" <{}>", self.user_full_name, self.user_address)
        } else {
            self.user_address.to_string()
        }
    }

    pub(crate) fn instructions_executed(&self) -> usize {
        self.num_instructions
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Flow {
    Continue,
    Jump(usize),
    Switch,
    Pending,
}

impl Capability {
    pub(crate) fn from_rec(script: &Sieve<'_>, rec: Rec) -> Result<Capability, RuntimeError> {
        if rec.tag != tag::CAPABILITY {
            return Err(RuntimeError::InvalidBytecode);
        }
        Ok(match rec.b {
            5 => Capability::Comparator(
                crate::sieve::engine::compiler::grammar::Comparator::from_code(rec.c as u8),
            ),
            6 => Capability::Other(script.str(rec.str())?.to_string()),
            id => Capability::from_id(id),
        })
    }
}

#[cfg(feature = "sieve-testsuite")]
impl<'x> Context<'x> {
    #[cfg(test)]
    pub(crate) fn set_message(&mut self, message: &'x Message<'x>) {
        self.message_size = message.raw().len();
        self.message = if message.part(ROOT_PART).is_some() {
            message
        } else {
            &EMPTY_MESSAGE
        };
        self.edits = Edits::default();
        self.reset_body_cache();
        self.part = ROOT_PART;
    }

    pub(crate) fn exec_test_cmd<H: Handler<'x>>(
        &mut self,
        script: &'x Sieve<'x>,
        arguments: crate::sieve::engine::bytecode::rec::Range,
        is_not: bool,
        handler: &mut H,
    ) -> Result<super::tests::TestResult, RuntimeError> {
        let arguments = self.eval_values(script, arguments)?;
        match handler.test_command(self, &arguments) {
            Reply::Ready(value) => Ok(super::tests::TestResult::Bool(value ^ is_not)),
            Reply::Pending => Ok(super::tests::TestResult::Pending { is_not }),
        }
    }
}
