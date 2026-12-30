-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- FONCTIONS : effets d'une écriture de message (compteurs, vues, fils, états JMAP)
-- MODULE    : lyxal_mail
-- ============================================================================
-- Internes, appelées par les événements de garde (fn::mail_counters_apply) dans la transaction de
-- chaque écriture. Un message \Deleted n'existe pas pour JMAP (RFC 8621 §4.1.1, décision J2) : il
-- compte pour IMAP (total, unseen), jamais dans les compteurs, la vue de compte ni les fils de JMAP.

-- ----------------------------------------------------------------------------
-- fn::mail_thread_key (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_thread_key($account: record<mail_account>, $thread: string) -> record<mail_thread> {
    RETURN type::record("mail_thread", string::concat(<string> record::id($account), "_", $thread));
} COMMENT "Interne : identifiant de la fiche du fil $thread dans le compte $account (mail_thread:⟨<clé du compte>_<fil>⟩)";

-- ----------------------------------------------------------------------------
-- fn::mail_thread_unread (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_thread_unread($boxes: array<object>, $trash: option<record<mail_mailbox>>) -> array<record<mail_mailbox>> {
    LET $elsewhere = array::any($boxes, |$b| $b.unread > 0 AND $b.mailbox != $trash);
    RETURN array::filter($boxes, |$b| IF $b.mailbox = $trash { $b.unread > 0 } ELSE { $elsewhere }).mailbox;
} COMMENT "Interne : dossiers où un fil ($boxes : [{ mailbox, total, unread }]) est montré non lu (RFC 8621 §2, unreadThreads) : hors corbeille, dès qu'un message du fil est non lu dans un dossier autre que la corbeille ($trash : dossier de rôle trash, NONE s'il n'y en a pas) ; corbeille, seulement si un message non lu y est";

-- ----------------------------------------------------------------------------
-- fn::mail_thread_shift (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_thread_shift($message: object, $total: int, $unread: int, $modseq: int) -> array<object> {
    LET $key = fn::mail_thread_key($message.account, $message.thread);
    LET $was = (SELECT boxes, modseq FROM ONLY $key);
    LET $boxes = $was.boxes ?? [];
    LET $own = array::find($boxes, |$b| $b.mailbox = $message.mailbox);
    LET $mine = { mailbox: $message.mailbox, total: ($own.total ?? 0) + $total, unread: ($own.unread ?? 0) + $unread };
    LET $others = array::filter($boxes, |$b| $b.mailbox != $message.mailbox);
    LET $after = IF $mine.total > 0 { array::append($others, $mine) } ELSE { $others };
    IF $was == NONE {
        CREATE $key CONTENT { tenant: $message.tenant, account: $message.account, owner: $message.owner, thread: $message.thread, boxes: $after, modseq: $modseq, create_modseq: $modseq } RETURN NONE;
    } ELSE IF $total = 0 {
        UPDATE $key SET boxes = $after RETURN NONE;
    } ELSE IF $total < 0 {
        UPDATE $key SET boxes = $after, modseq_before = modseq, modseq = $modseq RETURN NONE;
    } ELSE IF $message.visible_modseq < $modseq AND $was.modseq = $modseq {
        -- Déplacement : le message vient de quitter le fil sous ce même numéro ; le fil n'a pas changé
        UPDATE $key SET boxes = $after, modseq = modseq_before, modseq_before = NONE RETURN NONE;
    } ELSE {
        UPDATE $key SET boxes = $after, modseq = $modseq, modseq_before = NONE, create_modseq = IF array::len($boxes) = 0 { $modseq } ELSE { create_modseq } RETURN NONE;
    };
    LET $seat = |$list: array, $box: any| IF $box IN $list { 1 } ELSE { 0 };
    -- Cas courant : le fil n'a de message que dans ce dossier, la corbeille ne change rien
    IF array::len($others) = 0 {
        RETURN [{
            mailbox: $message.mailbox,
            threads: array::len($after) - array::len($boxes),
            unread: (IF $mine.unread > 0 { 1 } ELSE { 0 }) - (IF $own.unread > 0 { 1 } ELSE { 0 })
        }];
    };
    LET $account = $message.account;
    LET $trash = (SELECT VALUE id FROM ONLY mail_mailbox WHERE account = $account AND role = "trash" LIMIT 1);
    LET $before_unread = fn::mail_thread_unread($boxes, $trash);
    LET $after_unread = fn::mail_thread_unread($after, $trash);
    RETURN array::filter(array::map(array::distinct(array::concat($boxes.mailbox, $after.mailbox)), |$box| {
        RETURN {
            mailbox: $box,
            threads: $seat($after.mailbox, $box) - $seat($boxes.mailbox, $box),
            unread: $seat($after_unread, $box) - $seat($before_unread, $box)
        };
    }), |$d| $d.threads != 0 OR $d.unread != 0);
} COMMENT "Interne : effet sur son fil d'un message visible qui apparaît ($total 1), disparaît (-1) ou change de lecture (0 ; $unread : -1, 0 ou 1), sous le numéro $modseq : fiche mail_thread créée ou mise à jour (messages et non lus par dossier, numéros du fil ; un déplacement rend au fil le numéro d'avant : visible_modseq du message plus ancien que $modseq, et départ sous ce même numéro) ; rend [{ mailbox, threads, unread }] : changement de total_threads et de unread_threads de chaque dossier du fil, le dossier du message comme les autres";

-- ----------------------------------------------------------------------------
-- fn::mail_threads_trash_apply (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_threads_trash_apply($mailbox: object, $trashed: bool) -> none {
    -- Seuls les fils partagés entre ce dossier et d'autres changent : un fil d'un seul dossier est
    -- montré non lu de la même façon, corbeille ou non. Un compte n'a qu'une corbeille (index unique) :
    -- avant ce changement (ou après), aucun dossier ne l'est
    LET $account = $mailbox.account;
    LET $moves = array::flatten(array::map((SELECT VALUE boxes FROM mail_thread WHERE account = $account AND array::len(boxes) > 1 AND boxes.mailbox CONTAINS $mailbox.id), |$boxes| {
        LET $as_trash = fn::mail_thread_unread($boxes, $mailbox.id);
        LET $as_other = fn::mail_thread_unread($boxes, NONE);
        LET $step = IF $trashed { 1 } ELSE { -1 };
        RETURN array::concat(
            array::map(array::complement($as_trash, $as_other), |$box| { mailbox: $box, unread: $step }),
            array::map(array::complement($as_other, $as_trash), |$box| { mailbox: $box, unread: -$step })
        );
    }));
    FOR $box IN array::distinct($moves.mailbox) {
        LET $delta = math::sum(array::filter($moves, |$m| $m.mailbox = $box).unread);
        IF $delta != 0 { UPDATE $box SET unread_threads += $delta, counters_modseq = $mailbox.modseq RETURN NONE; };
    };
    RETURN NONE;
} COMMENT "Interne : le dossier $mailbox ({ id, account, modseq }) vient de prendre ($trashed) ou de perdre le rôle trash : unread_threads recalculé pour les dossiers des fils qu'il partage avec d'autres (la corbeille compte à part, fn::mail_thread_unread)";

-- ----------------------------------------------------------------------------
-- fn::mail_account_date_key (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_account_date_key($account: record<mail_account>, $received_at: datetime, $email_id: string) -> record<mail_message_date> {
    RETURN type::record("mail_message_date", string::concat(<string> record::id($account), "_", <string> (500000000000000000 - time::micros($received_at)), "_", $email_id));
} COMMENT "Interne : identifiant de la fiche d'un message dans la vue par date de tout le compte (mail_message_date:⟨<clé du compte>_<5·10^17 − date interne en µs>_<email_id>⟩) : du plus récent au plus ancien dans l'ordre croissant des identifiants ; 18 chiffres pour toute date de l'an 0 à l'an 9999";

-- ----------------------------------------------------------------------------
-- fn::mail_account_date_page (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_account_date_page($account: record<mail_account>, $cursor: option<object>, $want: int) -> array<object> {
    LET $prefix = string::concat(<string> record::id($account), "_");
    -- Après le curseur exclu : « ! » suit l'identifiant exact et précède tout autre
    LET $from = IF $cursor IS NONE { $prefix } ELSE { string::concat(<string> record::id(fn::mail_account_date_key($account, $cursor.received_at, $cursor.email_id)), "!") };
    RETURN (SELECT message, received_at, array::last(string::split(<string> record::id(id), "_")) AS email_id, id
        FROM type::record("mail_message_date", $from..string::concat($prefix, "~")) ORDER BY id LIMIT $want).{ message, received_at, email_id };
} COMMENT "Interne : jusqu'à $want messages visibles par JMAP du compte $account, tous dossiers confondus, du plus récent au plus ancien (puis par email_id), après le curseur $cursor ({ received_at, email_id } ; NONE : depuis le plus récent) : [{ message, received_at, email_id }] ; une seule plage d'identifiants bornée, arrêtée par LIMIT. L'appelant contrôle les droits (fn::mail_account_scope)";

-- ----------------------------------------------------------------------------
-- fn::mail_message_apply (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_message_apply($previous: any, $next: any) -> none {
    LET $row = $next ?? $previous;
    LET $owner = (SELECT state, modseq FROM ONLY $row.account);
    IF $owner == NONE AND $next IS NONE {
        DELETE type::record("mail_message_date", fn::mail_message_date_key_text($row.mailbox, time::micros($row.received_at), $row.uid)), fn::mail_account_date_key($row.account, $row.received_at, $row.email_id);
        RETURN NONE;
    };
    -- Compte en purge : ni pierre tombale, ni numéro de modification, ni fil
    LET $purged = $next IS NONE AND $owner.state = "deleting";
    LET $modseq = IF $next IS NOT NONE { $next.modseq } ELSE IF $purged { $owner.modseq } ELSE { $owner.modseq + 1 };
    -- Message vu par JMAP (ni absent, ni \Deleted), et non lu (ni $seen, ni $draft), avant et après
    LET $count = |$yes: bool| IF $yes { 1 } ELSE { 0 };
    LET $was = $previous IS NOT NONE AND !$previous.deleted;
    LET $is = $next IS NOT NONE AND !$next.deleted;
    LET $shown = $count($is) - $count($was);
    LET $unread = $count($is AND !$next.seen AND !$next.draft) - $count($was AND !$previous.seen AND !$previous.draft);
    LET $spread = IF $purged OR ($shown = 0 AND $unread = 0) { [] } ELSE { fn::mail_thread_shift($row, $shown, $unread, $modseq) };
    LET $own = array::find($spread, |$d| $d.mailbox = $row.mailbox);
    LET $counted = $shown != 0 OR $unread != 0;
    -- Vue par date de tout le compte : les seuls messages visibles
    IF $shown = 1 {
        CREATE fn::mail_account_date_key($row.account, $row.received_at, $row.email_id) CONTENT {
            tenant: $row.tenant, account: $row.account, owner: $row.owner, message: $row.id, received_at: $row.received_at
        } RETURN NONE;
    } ELSE IF $shown = -1 {
        DELETE fn::mail_account_date_key($row.account, $row.received_at, $row.email_id);
    };
    IF $previous IS NONE {
        -- Lecteurs du document de l'index du contenu (lot 9) : un jeton trouvé devient un UID par eux
        UPDATE type::record("mail_search_doc", record::id($next.content)) SET messages += $next.id RETURN NONE;
        UPDATE $next.mailbox SET total += 1, unseen += $count(!$next.seen), deleted_count += $count($next.deleted), size += $next.size,
            visible_total += $shown, unread += $unread, total_threads += $own.threads ?? 0, unread_threads += $own.unread ?? 0,
            counters_modseq = IF $counted { $modseq } ELSE { counters_modseq },
            keywords = fn::mail_keywords_merge(keywords, $next.keywords),
            uid_next = math::max([uid_next, $next.uid + 1]), highest_modseq = math::max([highest_modseq, $modseq]),
            received_min = IF received_min IS NONE OR $next.received_at < received_min { $next.received_at } ELSE { received_min },
            received_max = IF received_max IS NONE OR $next.received_at > received_max { $next.received_at } ELSE { received_max } RETURN NONE;
        UPDATE $next.account SET message_count += 1, used_bytes += $next.size, modseq = math::max([modseq, $modseq]),
            states = fn::mail_states_advance(states, $modseq, $counted, $shown != 0, $shown = 1 AND $next.origin = "delivery") RETURN NONE;
        UPDATE $next.content SET refs += 1, expires_at = NONE, state = "stored" RETURN NONE;
        -- Vue par date du dossier (pages par date, décision P1)
        CREATE type::record("mail_message_date", fn::mail_message_date_key_text($next.mailbox, time::micros($next.received_at), $next.uid)) CONTENT {
            tenant: $next.tenant, account: $next.account, owner: $next.owner, mailbox: $next.mailbox, message: $next.id, received_at: $next.received_at, uid: $next.uid
        } RETURN NONE;
    } ELSE IF $next IS NONE {
        DELETE type::record("mail_message_date", fn::mail_message_date_key_text($previous.mailbox, time::micros($previous.received_at), $previous.uid));
        UPDATE type::record("mail_search_doc", record::id($previous.content)) SET messages -= $previous.id RETURN NONE;
        IF !$purged {
            CREATE mail_tombstone CONTENT { tenant: $previous.tenant, account: $previous.account, owner: $previous.owner, kind: "message", mailbox: <string> $previous.mailbox, uid: $previous.uid, object: <string> $previous.id, email_id: $previous.email_id, thread: $previous.thread, modseq: $modseq } RETURN NONE;
        };
        -- Mots-clés gardés tant que le dossier a des messages, oubliés quand il se vide (avant le décompte)
        UPDATE $previous.mailbox SET keywords = IF total <= 1 { [] } ELSE { keywords }, total -= 1, unseen -= $count(!$previous.seen),
            deleted_count -= $count($previous.deleted), size -= $previous.size,
            visible_total += $shown, unread += $unread, total_threads += $own.threads ?? 0, unread_threads += $own.unread ?? 0,
            counters_modseq = IF $counted { $modseq } ELSE { counters_modseq },
            highest_modseq = math::max([highest_modseq, $modseq]) RETURN NONE;
        -- De la place se libère : un nouveau dépassement pourra publier mail.quota.exceeded
        UPDATE $previous.account SET message_count -= 1, used_bytes -= $previous.size, modseq = $modseq,
            states = fn::mail_states_advance(states, $modseq, $counted, $shown != 0, false),
            quota_exceeded_at = IF $previous.size > 0 { NONE } ELSE { quota_exceeded_at } RETURN NONE;
        fn::mail_content_release($previous.content);
    } ELSE IF $modseq != $previous.modseq {
        -- Un changement visible d'un client prend toujours un numéro (garde) : les autres n'ont pas d'effet
        UPDATE $next.mailbox SET unseen += $count(!$next.seen) - $count(!$previous.seen), deleted_count += $count($next.deleted) - $count($previous.deleted),
            visible_total += $shown, unread += $unread, total_threads += $own.threads ?? 0, unread_threads += $own.unread ?? 0,
            counters_modseq = IF $counted { $modseq } ELSE { counters_modseq },
            keywords = fn::mail_keywords_merge(keywords, $next.keywords), highest_modseq = math::max([highest_modseq, $modseq]) RETURN NONE;
        UPDATE $next.account SET modseq = math::max([modseq, $modseq]), states = fn::mail_states_advance(states, $modseq, $counted, $shown != 0, false) RETURN NONE;
    };
    -- Autres dossiers du fil : montrés lus ou non lus par ce message (RFC 8621 §2)
    FOR $other IN array::filter($spread, |$d| $d.mailbox != $row.mailbox) {
        UPDATE $other.mailbox SET unread_threads += $other.unread, counters_modseq = $modseq RETURN NONE;
    };
    RETURN NONE;
} COMMENT "Interne : effets de l'inscription, du changement ou de l'effacement d'un message ($previous, $next : NONE à la création, à la suppression), appelée par fn::mail_counters_apply. Pour IMAP : compteurs du dossier (total, non lus, \\Deleted, volume, mots-clés en usage, oubliés quand il se vide, prochain UID, HIGHESTMODSEQ, bornes de dates) et du compte (messages, volume, numéro de modification), vue par date du dossier, lecteurs du contenu et messages de son document de l'index, pierre tombale (effacement, déplacement). Pour JMAP (sous-lot 12a) : compteurs visible_total, unread, total_threads et unread_threads du dossier et des autres dossiers du fil, fiche du fil, vue par date du compte, états du compte. Une écriture par fiche. Compte en purge : ni pierre tombale, ni numéro, ni fil";

-- ----------------------------------------------------------------------------
-- fn::mail_states_advance (interne)
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_states_advance($states: object, $modseq: int, $mailbox: bool, $thread: bool, $delivery: bool) -> object {
    RETURN {
        mailbox: IF $mailbox { $modseq } ELSE { $states.mailbox }, email: $modseq,
        thread: IF $thread { $modseq } ELSE { $states.thread }, delivery: IF $delivery { $modseq } ELSE { $states.delivery }
    };
} COMMENT "Interne : états JMAP d'un compte ($states) après un changement de message sous le numéro $modseq : email toujours, mailbox si un compteur a changé, thread si un message est apparu ou a disparu, delivery si un message visible a été remis";
