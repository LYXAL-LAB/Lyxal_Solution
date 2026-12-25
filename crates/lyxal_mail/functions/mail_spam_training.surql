-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- FONCTIONS : anti-spam — modèle ouvert, échantillons relus, réentraînements dus (sous-lot 11d)
-- MODULE    : lyxal_mail
-- ============================================================================
-- Session système et compte de service (mail.worker) seulement (plan du lot 11, §4.4, §7.4).
-- Le modèle d'une organisation est ouvert sans bail par les nœuds qui jugent (clé scellée et
-- fichier, jamais rendus à un administrateur) ; l'entraîneur relit par pages les traits des
-- échantillons gardés (équilibre des classes, réentraînement complet) ; la tâche planifiée
-- demande les organisations dont une étiquette a changé, la sonde l'âge du plus ancien
-- échantillon à apprendre.

-- ----------------------------------------------------------------------------
-- fn::mail_spam_model_open
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_spam_model_open($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        tenant: { checks: [|$v: any| fn::validation_record($v, "auth_organization")], required: true },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    IF !fn::mail_can({ action: "worker" }) { RETURN fn::error_result("MAIL_PERMISSION_DENIED", $p.language, {}); };
    LET $model = (SELECT version, bits, object, key, reset_at FROM ONLY fn::mail_spam_model_key($p.tenant));
    IF $model == NONE OR $model.object IS NONE OR $model.key IS NONE { RETURN fn::error_result("MAIL_SPAM_MODEL_NOT_FOUND", $p.language, {}); };
    RETURN fn::result_ok($model);
} COMMENT "Modèle d'une organisation à charger par un nœud qui juge ({ tenant }), sans bail : { version, bits, object (fichier chiffré du bucket lyxal-mail, lu par la session système), key : { sealed, key_id, created_at } (clé de hachage scellée), reset_at (dernière remise à zéro : un modèle plus ancien gardé en mémoire ne sert plus) } ; MAIL_SPAM_MODEL_NOT_FOUND (jamais entraîné, ou remis à zéro). Droit : session système, compte de service";

-- ----------------------------------------------------------------------------
-- fn::mail_spam_sample_page
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_spam_sample_page($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        tenant: { checks: [|$v: any| fn::validation_record($v, "auth_organization")], required: true },
        label: { checks: [|$v: any| fn::validation_enum($v, ["ham", "spam"], true)], required: true },
        trained: { checks: [|$v: any| fn::validation_boolean($v)], default: false },
        cursor: { checks: [|$v: any| fn::validation_checks_report($v, {
            labeled_at: fn::validation_datetime($v.labeled_at, NONE, NONE),
            sample: fn::validation_record($v.sample, "mail_spam_sample")
        })] },
        limit: { checks: [|$v: any| fn::validation_integer($v, 1, 500)], default: 128 },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    IF !fn::mail_can({ action: "worker" }) { RETURN fn::error_result("MAIL_PERMISSION_DENIED", $p.language, {}); };
    -- Du plus récemment étiqueté au plus ancien (index (tenant, label, labeled_at)) ; la fiche à
    -- égalité de date est écartée par son identifiant, filtre des traits et de l'état après l'index
    LET $earlier = $p.cursor.labeled_at ?? time::now() + 1d;
    LET $last = $p.cursor.sample;
    LET $rows = (SELECT id, account, features, state, labeled_at FROM mail_spam_sample
        WHERE tenant = $p.tenant AND label = $p.label AND labeled_at <= $earlier
            AND ($last IS NONE OR labeled_at < $earlier OR id < $last)
        ORDER BY labeled_at DESC, id DESC LIMIT $p.limit);
    LET $end = array::last($rows);
    RETURN fn::result_ok({
        samples: array::map(array::filter($rows, |$r| $r.features IS NOT NONE AND (!$p.trained OR $r.state = "trained")), |$r| { sample: $r.id, account: $r.account, features: $r.features }),
        cursor: IF array::len($rows) < $p.limit { NONE } ELSE { { labeled_at: $end.labeled_at, sample: <string> $end.id } }
    });
} COMMENT "Page d'échantillons d'une organisation sous une étiquette, du plus récemment étiqueté au plus ancien ({ tenant, label : ham ou spam, trained : seulement ceux déjà appris (faux), cursor : { labeled_at, sample } de la page précédente, limit (128 ; 500 au plus) }) : { samples : [{ sample, account (NONE : adresse piège), features }] (traits rangés seulement : une page peut en rendre moins que limit), cursor (à redonner tel quel ; NONE à la fin) } ; employée par l'entraîneur : équilibre des classes d'un lot, réentraînement complet. Droit : session système, compte de service";

-- ----------------------------------------------------------------------------
-- fn::mail_spam_retrain_due
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_spam_retrain_due($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        limit: { checks: [|$v: any| fn::validation_integer($v, 1, 1000)], default: 100 },
        after: { checks: [|$v: any| fn::validation_record($v, "mail_spam_model")] },
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    LET $p = $report.value;
    IF !fn::mail_can({ action: "worker" }) { RETURN fn::error_result("MAIL_PERMISSION_DENIED", $p.language, {}); };
    -- Une fiche par organisation : parcours par identifiant, reprise après la dernière lue
    LET $rows = (SELECT id, tenant, object, relabeled_at, retired, writing FROM mail_spam_model WHERE $p.after IS NONE OR id > $p.after ORDER BY id LIMIT $p.limit);
    LET $due = array::filter($rows, |$m| ($m.object IS NOT NONE AND $m.relabeled_at IS NOT NONE) OR array::len($m.retired) > 0 OR array::len($m.writing) > 0);
    RETURN fn::result_ok({
        models: array::map($due, |$m| { tenant: $m.tenant, retrain: $m.object IS NOT NONE AND $m.relabeled_at IS NOT NONE }),
        next: IF array::len($rows) < $p.limit { NONE } ELSE { array::last($rows).id }
    });
} COMMENT "Modèles à reprendre par la tâche mail.spam_retrain ({ limit : fiches lues (100 ; 1 000 au plus), after : dernière fiche lue }) : { models : [{ tenant, retrain (vrai : une étiquette a changé depuis le dernier réentraînement complet ; faux : seulement des fichiers retirés, ou écrits et jamais validés, à supprimer) }], next (NONE à la fin) }. Droit : session système, compte de service";

-- ----------------------------------------------------------------------------
-- fn::mail_spam_training_backlog
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::mail_spam_training_backlog($params: object) {
    LET $report = fn::validation_fields_execute($params, {
        language: { checks: [|$v: any| fn::validation_language_code($v, false, NONE)], default: "fr" }
    }, "reject");
    IF !$report.valid {
        RETURN fn::error_result("MAIL_INVALID_PARAMETERS", IF type::is_string($params.language) { $params.language } ELSE { NONE }, { fields: $report.by_field });
    };
    IF !fn::mail_can({ action: "worker" }) { RETURN fn::error_result("MAIL_PERMISSION_DENIED", $report.value.language, {}); };
    LET $oldest = (SELECT VALUE labeled_at FROM mail_spam_sample WHERE state = "pending" ORDER BY labeled_at LIMIT 1)[0];
    RETURN fn::result_ok({ oldest: $oldest, waiting_seconds: IF $oldest IS NONE OR $oldest > time::now() { 0 } ELSE { duration::secs(time::now() - $oldest) } });
} COMMENT "Retard de l'apprentissage anti-spam, lu par la sonde ({}) : { oldest : date d'étiquette du plus ancien échantillon à apprendre (NONE : aucun), waiting_seconds }. Droit : session système, compte de service";
