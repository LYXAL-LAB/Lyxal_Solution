-- SPDX-License-Identifier: AGPL-3.0-only
-- ============================================================================
-- SEEDS  : textes des invitations envoyées par courrier (clés lyxal_i18n)
-- MODULE : lyxal_calendar
-- ============================================================================
-- Rejouable, sans écraser un texte existant. Langue source fr, traduction en. Tous les champs sont écrits,
-- y compris ceux que la base calcule, pour une installation par import.

IF !record::exists(i18n_namespace:calendar) THEN (
    CREATE i18n_namespace:calendar CONTENT { key: "calendar", module: "lyxal_calendar", description: "Textes des invitations envoyées par courrier", source_locale: i18n_locale:⟨fr⟩, created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨calendar.mail.subject_invitation⟩) THEN (
    CREATE i18n_key:⟨calendar.mail.subject_invitation⟩ CONTENT { namespace: i18n_namespace:calendar, name: "mail.subject_invitation", full_key: "calendar.mail.subject_invitation", description: "Objet d'une première invitation", params: [{ name: "title", type: "string" }], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["calendar.mail.subject_invitation", "fr", "installation"]) THEN (
    CREATE i18n_translation:["calendar.mail.subject_invitation", "fr", "installation"] CONTENT { key: i18n_key:⟨calendar.mail.subject_invitation⟩, locale: i18n_locale:⟨fr⟩, text: "Invitation : {title}", syntax: "icu_mf1", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Invitation : {title}"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["calendar.mail.subject_invitation", "en", "installation"]) THEN (
    CREATE i18n_translation:["calendar.mail.subject_invitation", "en", "installation"] CONTENT { key: i18n_key:⟨calendar.mail.subject_invitation⟩, locale: i18n_locale:⟨en⟩, text: "Invitation: {title}", syntax: "icu_mf1", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Invitation : {title}"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨calendar.mail.subject_updated⟩) THEN (
    CREATE i18n_key:⟨calendar.mail.subject_updated⟩ CONTENT { namespace: i18n_namespace:calendar, name: "mail.subject_updated", full_key: "calendar.mail.subject_updated", description: "Objet d'un changement sans nouvelle date", params: [{ name: "title", type: "string" }], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["calendar.mail.subject_updated", "fr", "installation"]) THEN (
    CREATE i18n_translation:["calendar.mail.subject_updated", "fr", "installation"] CONTENT { key: i18n_key:⟨calendar.mail.subject_updated⟩, locale: i18n_locale:⟨fr⟩, text: "Mise à jour : {title}", syntax: "icu_mf1", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Mise à jour : {title}"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["calendar.mail.subject_updated", "en", "installation"]) THEN (
    CREATE i18n_translation:["calendar.mail.subject_updated", "en", "installation"] CONTENT { key: i18n_key:⟨calendar.mail.subject_updated⟩, locale: i18n_locale:⟨en⟩, text: "Updated: {title}", syntax: "icu_mf1", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Mise à jour : {title}"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨calendar.mail.subject_moved⟩) THEN (
    CREATE i18n_key:⟨calendar.mail.subject_moved⟩ CONTENT { namespace: i18n_namespace:calendar, name: "mail.subject_moved", full_key: "calendar.mail.subject_moved", description: "Objet d'un changement de dates", params: [{ name: "title", type: "string" }], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["calendar.mail.subject_moved", "fr", "installation"]) THEN (
    CREATE i18n_translation:["calendar.mail.subject_moved", "fr", "installation"] CONTENT { key: i18n_key:⟨calendar.mail.subject_moved⟩, locale: i18n_locale:⟨fr⟩, text: "Nouvelle date : {title}", syntax: "icu_mf1", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Nouvelle date : {title}"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["calendar.mail.subject_moved", "en", "installation"]) THEN (
    CREATE i18n_translation:["calendar.mail.subject_moved", "en", "installation"] CONTENT { key: i18n_key:⟨calendar.mail.subject_moved⟩, locale: i18n_locale:⟨en⟩, text: "New date: {title}", syntax: "icu_mf1", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Nouvelle date : {title}"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨calendar.mail.subject_cancelled⟩) THEN (
    CREATE i18n_key:⟨calendar.mail.subject_cancelled⟩ CONTENT { namespace: i18n_namespace:calendar, name: "mail.subject_cancelled", full_key: "calendar.mail.subject_cancelled", description: "Objet d'une annulation", params: [{ name: "title", type: "string" }], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["calendar.mail.subject_cancelled", "fr", "installation"]) THEN (
    CREATE i18n_translation:["calendar.mail.subject_cancelled", "fr", "installation"] CONTENT { key: i18n_key:⟨calendar.mail.subject_cancelled⟩, locale: i18n_locale:⟨fr⟩, text: "Annulé : {title}", syntax: "icu_mf1", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Annulé : {title}"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["calendar.mail.subject_cancelled", "en", "installation"]) THEN (
    CREATE i18n_translation:["calendar.mail.subject_cancelled", "en", "installation"] CONTENT { key: i18n_key:⟨calendar.mail.subject_cancelled⟩, locale: i18n_locale:⟨en⟩, text: "Cancelled: {title}", syntax: "icu_mf1", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Annulé : {title}"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨calendar.mail.subject_accepted⟩) THEN (
    CREATE i18n_key:⟨calendar.mail.subject_accepted⟩ CONTENT { namespace: i18n_namespace:calendar, name: "mail.subject_accepted", full_key: "calendar.mail.subject_accepted", description: "Objet d'une réponse : accepté", params: [{ name: "title", type: "string" }], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["calendar.mail.subject_accepted", "fr", "installation"]) THEN (
    CREATE i18n_translation:["calendar.mail.subject_accepted", "fr", "installation"] CONTENT { key: i18n_key:⟨calendar.mail.subject_accepted⟩, locale: i18n_locale:⟨fr⟩, text: "Accepté : {title}", syntax: "icu_mf1", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Accepté : {title}"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["calendar.mail.subject_accepted", "en", "installation"]) THEN (
    CREATE i18n_translation:["calendar.mail.subject_accepted", "en", "installation"] CONTENT { key: i18n_key:⟨calendar.mail.subject_accepted⟩, locale: i18n_locale:⟨en⟩, text: "Accepted: {title}", syntax: "icu_mf1", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Accepté : {title}"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨calendar.mail.subject_tentative⟩) THEN (
    CREATE i18n_key:⟨calendar.mail.subject_tentative⟩ CONTENT { namespace: i18n_namespace:calendar, name: "mail.subject_tentative", full_key: "calendar.mail.subject_tentative", description: "Objet d'une réponse : peut-être", params: [{ name: "title", type: "string" }], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["calendar.mail.subject_tentative", "fr", "installation"]) THEN (
    CREATE i18n_translation:["calendar.mail.subject_tentative", "fr", "installation"] CONTENT { key: i18n_key:⟨calendar.mail.subject_tentative⟩, locale: i18n_locale:⟨fr⟩, text: "Peut-être : {title}", syntax: "icu_mf1", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Peut-être : {title}"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["calendar.mail.subject_tentative", "en", "installation"]) THEN (
    CREATE i18n_translation:["calendar.mail.subject_tentative", "en", "installation"] CONTENT { key: i18n_key:⟨calendar.mail.subject_tentative⟩, locale: i18n_locale:⟨en⟩, text: "Maybe: {title}", syntax: "icu_mf1", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Peut-être : {title}"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨calendar.mail.subject_declined⟩) THEN (
    CREATE i18n_key:⟨calendar.mail.subject_declined⟩ CONTENT { namespace: i18n_namespace:calendar, name: "mail.subject_declined", full_key: "calendar.mail.subject_declined", description: "Objet d'une réponse : refusé", params: [{ name: "title", type: "string" }], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["calendar.mail.subject_declined", "fr", "installation"]) THEN (
    CREATE i18n_translation:["calendar.mail.subject_declined", "fr", "installation"] CONTENT { key: i18n_key:⟨calendar.mail.subject_declined⟩, locale: i18n_locale:⟨fr⟩, text: "Refusé : {title}", syntax: "icu_mf1", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Refusé : {title}"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["calendar.mail.subject_declined", "en", "installation"]) THEN (
    CREATE i18n_translation:["calendar.mail.subject_declined", "en", "installation"] CONTENT { key: i18n_key:⟨calendar.mail.subject_declined⟩, locale: i18n_locale:⟨en⟩, text: "Declined: {title}", syntax: "icu_mf1", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Refusé : {title}"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨calendar.mail.subject_answered⟩) THEN (
    CREATE i18n_key:⟨calendar.mail.subject_answered⟩ CONTENT { namespace: i18n_namespace:calendar, name: "mail.subject_answered", full_key: "calendar.mail.subject_answered", description: "Objet d'une réponse qui varie selon les dates", params: [{ name: "title", type: "string" }], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["calendar.mail.subject_answered", "fr", "installation"]) THEN (
    CREATE i18n_translation:["calendar.mail.subject_answered", "fr", "installation"] CONTENT { key: i18n_key:⟨calendar.mail.subject_answered⟩, locale: i18n_locale:⟨fr⟩, text: "Réponse : {title}", syntax: "icu_mf1", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Réponse : {title}"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["calendar.mail.subject_answered", "en", "installation"]) THEN (
    CREATE i18n_translation:["calendar.mail.subject_answered", "en", "installation"] CONTENT { key: i18n_key:⟨calendar.mail.subject_answered⟩, locale: i18n_locale:⟨en⟩, text: "Reply: {title}", syntax: "icu_mf1", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Réponse : {title}"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨calendar.mail.subject_countered⟩) THEN (
    CREATE i18n_key:⟨calendar.mail.subject_countered⟩ CONTENT { namespace: i18n_namespace:calendar, name: "mail.subject_countered", full_key: "calendar.mail.subject_countered", description: "Objet d'une contre-proposition", params: [{ name: "title", type: "string" }], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["calendar.mail.subject_countered", "fr", "installation"]) THEN (
    CREATE i18n_translation:["calendar.mail.subject_countered", "fr", "installation"] CONTENT { key: i18n_key:⟨calendar.mail.subject_countered⟩, locale: i18n_locale:⟨fr⟩, text: "Autre date proposée : {title}", syntax: "icu_mf1", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Autre date proposée : {title}"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["calendar.mail.subject_countered", "en", "installation"]) THEN (
    CREATE i18n_translation:["calendar.mail.subject_countered", "en", "installation"] CONTENT { key: i18n_key:⟨calendar.mail.subject_countered⟩, locale: i18n_locale:⟨en⟩, text: "New time proposed: {title}", syntax: "icu_mf1", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Autre date proposée : {title}"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨calendar.mail.subject_kept⟩) THEN (
    CREATE i18n_key:⟨calendar.mail.subject_kept⟩ CONTENT { namespace: i18n_namespace:calendar, name: "mail.subject_kept", full_key: "calendar.mail.subject_kept", description: "Objet du refus d'une contre-proposition", params: [{ name: "title", type: "string" }], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["calendar.mail.subject_kept", "fr", "installation"]) THEN (
    CREATE i18n_translation:["calendar.mail.subject_kept", "fr", "installation"] CONTENT { key: i18n_key:⟨calendar.mail.subject_kept⟩, locale: i18n_locale:⟨fr⟩, text: "Date maintenue : {title}", syntax: "icu_mf1", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Date maintenue : {title}"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["calendar.mail.subject_kept", "en", "installation"]) THEN (
    CREATE i18n_translation:["calendar.mail.subject_kept", "en", "installation"] CONTENT { key: i18n_key:⟨calendar.mail.subject_kept⟩, locale: i18n_locale:⟨en⟩, text: "Time kept: {title}", syntax: "icu_mf1", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Date maintenue : {title}"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨calendar.mail.intro_invitation⟩) THEN (
    CREATE i18n_key:⟨calendar.mail.intro_invitation⟩ CONTENT { namespace: i18n_namespace:calendar, name: "mail.intro_invitation", full_key: "calendar.mail.intro_invitation", description: "Première invitation", params: [{ name: "person", type: "string" }], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["calendar.mail.intro_invitation", "fr", "installation"]) THEN (
    CREATE i18n_translation:["calendar.mail.intro_invitation", "fr", "installation"] CONTENT { key: i18n_key:⟨calendar.mail.intro_invitation⟩, locale: i18n_locale:⟨fr⟩, text: "{person} vous invite.", syntax: "icu_mf1", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("{person} vous invite."), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["calendar.mail.intro_invitation", "en", "installation"]) THEN (
    CREATE i18n_translation:["calendar.mail.intro_invitation", "en", "installation"] CONTENT { key: i18n_key:⟨calendar.mail.intro_invitation⟩, locale: i18n_locale:⟨en⟩, text: "{person} has invited you.", syntax: "icu_mf1", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("{person} vous invite."), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨calendar.mail.intro_updated⟩) THEN (
    CREATE i18n_key:⟨calendar.mail.intro_updated⟩ CONTENT { namespace: i18n_namespace:calendar, name: "mail.intro_updated", full_key: "calendar.mail.intro_updated", description: "Changement sans nouvelle date", params: [{ name: "person", type: "string" }], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["calendar.mail.intro_updated", "fr", "installation"]) THEN (
    CREATE i18n_translation:["calendar.mail.intro_updated", "fr", "installation"] CONTENT { key: i18n_key:⟨calendar.mail.intro_updated⟩, locale: i18n_locale:⟨fr⟩, text: "{person} a mis à jour cette invitation.", syntax: "icu_mf1", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("{person} a mis à jour cette invitation."), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["calendar.mail.intro_updated", "en", "installation"]) THEN (
    CREATE i18n_translation:["calendar.mail.intro_updated", "en", "installation"] CONTENT { key: i18n_key:⟨calendar.mail.intro_updated⟩, locale: i18n_locale:⟨en⟩, text: "{person} has updated this invitation.", syntax: "icu_mf1", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("{person} a mis à jour cette invitation."), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨calendar.mail.intro_moved⟩) THEN (
    CREATE i18n_key:⟨calendar.mail.intro_moved⟩ CONTENT { namespace: i18n_namespace:calendar, name: "mail.intro_moved", full_key: "calendar.mail.intro_moved", description: "Changement de dates", params: [{ name: "person", type: "string" }], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["calendar.mail.intro_moved", "fr", "installation"]) THEN (
    CREATE i18n_translation:["calendar.mail.intro_moved", "fr", "installation"] CONTENT { key: i18n_key:⟨calendar.mail.intro_moved⟩, locale: i18n_locale:⟨fr⟩, text: "{person} a changé les dates de cette invitation.", syntax: "icu_mf1", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("{person} a changé les dates de cette invitation."), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["calendar.mail.intro_moved", "en", "installation"]) THEN (
    CREATE i18n_translation:["calendar.mail.intro_moved", "en", "installation"] CONTENT { key: i18n_key:⟨calendar.mail.intro_moved⟩, locale: i18n_locale:⟨en⟩, text: "{person} has changed the dates of this invitation.", syntax: "icu_mf1", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("{person} a changé les dates de cette invitation."), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨calendar.mail.intro_cancelled⟩) THEN (
    CREATE i18n_key:⟨calendar.mail.intro_cancelled⟩ CONTENT { namespace: i18n_namespace:calendar, name: "mail.intro_cancelled", full_key: "calendar.mail.intro_cancelled", description: "Annulation, ou retrait d'un invité", params: [{ name: "person", type: "string" }], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["calendar.mail.intro_cancelled", "fr", "installation"]) THEN (
    CREATE i18n_translation:["calendar.mail.intro_cancelled", "fr", "installation"] CONTENT { key: i18n_key:⟨calendar.mail.intro_cancelled⟩, locale: i18n_locale:⟨fr⟩, text: "{person} a annulé cette invitation.", syntax: "icu_mf1", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("{person} a annulé cette invitation."), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["calendar.mail.intro_cancelled", "en", "installation"]) THEN (
    CREATE i18n_translation:["calendar.mail.intro_cancelled", "en", "installation"] CONTENT { key: i18n_key:⟨calendar.mail.intro_cancelled⟩, locale: i18n_locale:⟨en⟩, text: "{person} has cancelled this invitation.", syntax: "icu_mf1", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("{person} a annulé cette invitation."), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨calendar.mail.intro_accepted⟩) THEN (
    CREATE i18n_key:⟨calendar.mail.intro_accepted⟩ CONTENT { namespace: i18n_namespace:calendar, name: "mail.intro_accepted", full_key: "calendar.mail.intro_accepted", description: "Réponse : accepté", params: [{ name: "person", type: "string" }], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["calendar.mail.intro_accepted", "fr", "installation"]) THEN (
    CREATE i18n_translation:["calendar.mail.intro_accepted", "fr", "installation"] CONTENT { key: i18n_key:⟨calendar.mail.intro_accepted⟩, locale: i18n_locale:⟨fr⟩, text: "{person} a accepté votre invitation.", syntax: "icu_mf1", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("{person} a accepté votre invitation."), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["calendar.mail.intro_accepted", "en", "installation"]) THEN (
    CREATE i18n_translation:["calendar.mail.intro_accepted", "en", "installation"] CONTENT { key: i18n_key:⟨calendar.mail.intro_accepted⟩, locale: i18n_locale:⟨en⟩, text: "{person} has accepted your invitation.", syntax: "icu_mf1", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("{person} a accepté votre invitation."), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨calendar.mail.intro_tentative⟩) THEN (
    CREATE i18n_key:⟨calendar.mail.intro_tentative⟩ CONTENT { namespace: i18n_namespace:calendar, name: "mail.intro_tentative", full_key: "calendar.mail.intro_tentative", description: "Réponse : peut-être", params: [{ name: "person", type: "string" }], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["calendar.mail.intro_tentative", "fr", "installation"]) THEN (
    CREATE i18n_translation:["calendar.mail.intro_tentative", "fr", "installation"] CONTENT { key: i18n_key:⟨calendar.mail.intro_tentative⟩, locale: i18n_locale:⟨fr⟩, text: "{person} viendra peut-être.", syntax: "icu_mf1", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("{person} viendra peut-être."), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["calendar.mail.intro_tentative", "en", "installation"]) THEN (
    CREATE i18n_translation:["calendar.mail.intro_tentative", "en", "installation"] CONTENT { key: i18n_key:⟨calendar.mail.intro_tentative⟩, locale: i18n_locale:⟨en⟩, text: "{person} may attend.", syntax: "icu_mf1", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("{person} viendra peut-être."), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨calendar.mail.intro_declined⟩) THEN (
    CREATE i18n_key:⟨calendar.mail.intro_declined⟩ CONTENT { namespace: i18n_namespace:calendar, name: "mail.intro_declined", full_key: "calendar.mail.intro_declined", description: "Réponse : refusé", params: [{ name: "person", type: "string" }], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["calendar.mail.intro_declined", "fr", "installation"]) THEN (
    CREATE i18n_translation:["calendar.mail.intro_declined", "fr", "installation"] CONTENT { key: i18n_key:⟨calendar.mail.intro_declined⟩, locale: i18n_locale:⟨fr⟩, text: "{person} a refusé votre invitation.", syntax: "icu_mf1", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("{person} a refusé votre invitation."), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["calendar.mail.intro_declined", "en", "installation"]) THEN (
    CREATE i18n_translation:["calendar.mail.intro_declined", "en", "installation"] CONTENT { key: i18n_key:⟨calendar.mail.intro_declined⟩, locale: i18n_locale:⟨en⟩, text: "{person} has declined your invitation.", syntax: "icu_mf1", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("{person} a refusé votre invitation."), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨calendar.mail.intro_answered⟩) THEN (
    CREATE i18n_key:⟨calendar.mail.intro_answered⟩ CONTENT { namespace: i18n_namespace:calendar, name: "mail.intro_answered", full_key: "calendar.mail.intro_answered", description: "Réponse qui varie selon les dates", params: [{ name: "person", type: "string" }], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["calendar.mail.intro_answered", "fr", "installation"]) THEN (
    CREATE i18n_translation:["calendar.mail.intro_answered", "fr", "installation"] CONTENT { key: i18n_key:⟨calendar.mail.intro_answered⟩, locale: i18n_locale:⟨fr⟩, text: "{person} a répondu à votre invitation. Le détail est dans la pièce d'agenda.", syntax: "icu_mf1", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("{person} a répondu à votre invitation. Le détail est dans la pièce d'agenda."), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["calendar.mail.intro_answered", "en", "installation"]) THEN (
    CREATE i18n_translation:["calendar.mail.intro_answered", "en", "installation"] CONTENT { key: i18n_key:⟨calendar.mail.intro_answered⟩, locale: i18n_locale:⟨en⟩, text: "{person} has replied to your invitation. See the calendar part for details.", syntax: "icu_mf1", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("{person} a répondu à votre invitation. Le détail est dans la pièce d'agenda."), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨calendar.mail.intro_countered⟩) THEN (
    CREATE i18n_key:⟨calendar.mail.intro_countered⟩ CONTENT { namespace: i18n_namespace:calendar, name: "mail.intro_countered", full_key: "calendar.mail.intro_countered", description: "Contre-proposition d'un invité", params: [{ name: "person", type: "string" }], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["calendar.mail.intro_countered", "fr", "installation"]) THEN (
    CREATE i18n_translation:["calendar.mail.intro_countered", "fr", "installation"] CONTENT { key: i18n_key:⟨calendar.mail.intro_countered⟩, locale: i18n_locale:⟨fr⟩, text: "{person} propose une autre date.", syntax: "icu_mf1", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("{person} propose une autre date."), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["calendar.mail.intro_countered", "en", "installation"]) THEN (
    CREATE i18n_translation:["calendar.mail.intro_countered", "en", "installation"] CONTENT { key: i18n_key:⟨calendar.mail.intro_countered⟩, locale: i18n_locale:⟨en⟩, text: "{person} has proposed another time.", syntax: "icu_mf1", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("{person} propose une autre date."), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨calendar.mail.intro_kept⟩) THEN (
    CREATE i18n_key:⟨calendar.mail.intro_kept⟩ CONTENT { namespace: i18n_namespace:calendar, name: "mail.intro_kept", full_key: "calendar.mail.intro_kept", description: "Refus d'une contre-proposition", params: [{ name: "person", type: "string" }], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["calendar.mail.intro_kept", "fr", "installation"]) THEN (
    CREATE i18n_translation:["calendar.mail.intro_kept", "fr", "installation"] CONTENT { key: i18n_key:⟨calendar.mail.intro_kept⟩, locale: i18n_locale:⟨fr⟩, text: "{person} n'a pas retenu la date que vous proposiez.", syntax: "icu_mf1", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("{person} n'a pas retenu la date que vous proposiez."), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["calendar.mail.intro_kept", "en", "installation"]) THEN (
    CREATE i18n_translation:["calendar.mail.intro_kept", "en", "installation"] CONTENT { key: i18n_key:⟨calendar.mail.intro_kept⟩, locale: i18n_locale:⟨en⟩, text: "{person} has declined the time you proposed.", syntax: "icu_mf1", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("{person} n'a pas retenu la date que vous proposiez."), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨calendar.mail.date⟩) THEN (
    CREATE i18n_key:⟨calendar.mail.date⟩ CONTENT { namespace: i18n_namespace:calendar, name: "mail.date", full_key: "calendar.mail.date", description: "Date unique", params: [{ name: "date", type: "string" }], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["calendar.mail.date", "fr", "installation"]) THEN (
    CREATE i18n_translation:["calendar.mail.date", "fr", "installation"] CONTENT { key: i18n_key:⟨calendar.mail.date⟩, locale: i18n_locale:⟨fr⟩, text: "Date : {date}", syntax: "icu_mf1", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Date : {date}"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["calendar.mail.date", "en", "installation"]) THEN (
    CREATE i18n_translation:["calendar.mail.date", "en", "installation"] CONTENT { key: i18n_key:⟨calendar.mail.date⟩, locale: i18n_locale:⟨en⟩, text: "Date: {date}", syntax: "icu_mf1", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Date : {date}"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨calendar.mail.dates⟩) THEN (
    CREATE i18n_key:⟨calendar.mail.dates⟩ CONTENT { namespace: i18n_namespace:calendar, name: "mail.dates", full_key: "calendar.mail.dates", description: "Avant une liste de dates", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["calendar.mail.dates", "fr", "installation"]) THEN (
    CREATE i18n_translation:["calendar.mail.dates", "fr", "installation"] CONTENT { key: i18n_key:⟨calendar.mail.dates⟩, locale: i18n_locale:⟨fr⟩, text: "Dates :", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Dates :"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["calendar.mail.dates", "en", "installation"]) THEN (
    CREATE i18n_translation:["calendar.mail.dates", "en", "installation"] CONTENT { key: i18n_key:⟨calendar.mail.dates⟩, locale: i18n_locale:⟨en⟩, text: "Dates:", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Dates :"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨calendar.mail.dates_more⟩) THEN (
    CREATE i18n_key:⟨calendar.mail.dates_more⟩ CONTENT { namespace: i18n_namespace:calendar, name: "mail.dates_more", full_key: "calendar.mail.dates_more", description: "Après une liste de dates incomplète", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["calendar.mail.dates_more", "fr", "installation"]) THEN (
    CREATE i18n_translation:["calendar.mail.dates_more", "fr", "installation"] CONTENT { key: i18n_key:⟨calendar.mail.dates_more⟩, locale: i18n_locale:⟨fr⟩, text: "et d'autres dates", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("et d'autres dates"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["calendar.mail.dates_more", "en", "installation"]) THEN (
    CREATE i18n_translation:["calendar.mail.dates_more", "en", "installation"] CONTENT { key: i18n_key:⟨calendar.mail.dates_more⟩, locale: i18n_locale:⟨en⟩, text: "and more dates", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("et d'autres dates"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨calendar.mail.place⟩) THEN (
    CREATE i18n_key:⟨calendar.mail.place⟩ CONTENT { namespace: i18n_namespace:calendar, name: "mail.place", full_key: "calendar.mail.place", description: "Lieu", params: [{ name: "place", type: "string" }], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["calendar.mail.place", "fr", "installation"]) THEN (
    CREATE i18n_translation:["calendar.mail.place", "fr", "installation"] CONTENT { key: i18n_key:⟨calendar.mail.place⟩, locale: i18n_locale:⟨fr⟩, text: "Lieu : {place}", syntax: "icu_mf1", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Lieu : {place}"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["calendar.mail.place", "en", "installation"]) THEN (
    CREATE i18n_translation:["calendar.mail.place", "en", "installation"] CONTENT { key: i18n_key:⟨calendar.mail.place⟩, locale: i18n_locale:⟨en⟩, text: "Location: {place}", syntax: "icu_mf1", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Lieu : {place}"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨calendar.mail.untitled⟩) THEN (
    CREATE i18n_key:⟨calendar.mail.untitled⟩ CONTENT { namespace: i18n_namespace:calendar, name: "mail.untitled", full_key: "calendar.mail.untitled", description: "Titre d'un événement sans titre", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["calendar.mail.untitled", "fr", "installation"]) THEN (
    CREATE i18n_translation:["calendar.mail.untitled", "fr", "installation"] CONTENT { key: i18n_key:⟨calendar.mail.untitled⟩, locale: i18n_locale:⟨fr⟩, text: "Sans titre", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Sans titre"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["calendar.mail.untitled", "en", "installation"]) THEN (
    CREATE i18n_translation:["calendar.mail.untitled", "en", "installation"] CONTENT { key: i18n_key:⟨calendar.mail.untitled⟩, locale: i18n_locale:⟨en⟩, text: "Untitled", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Sans titre"), created_at: time::now(), updated_at: time::now() }
) END;
