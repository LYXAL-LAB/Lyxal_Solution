#!/usr/bin/env bash
# Récupère les sources de travail du programme courrier, agendas et contacts, aux commits
# figés par la décision C2 (crates/lyxal_mail/SOURCES.md §1), dans `.sources/<nom>/`.
#
# `.sources/` est ignoré par Git : les sources ne sont jamais versées dans le dépôt.
# Le script ne fait que cloner et vérifier : il n'exécute, ne compile et n'installe rien de ce
# qu'il récupère (aucun hook, aucun sous-module, aucun filtre). Après le clone de Stalwart, il
# lance `strip_sel.py`, qui retire le code sous licence Entreprise (décisions F5 et C3) : seule
# cette copie triée sert de source aux lots suivants.
#
# Rejouable : une source déjà présente au bon commit n'est pas reclonée ; une source présente
# à un autre commit arrête le script (la supprimer à la main pour la recloner).
#
# Usage :
#   scripts/sources/fetch_sources.sh [--from <dossier>] [nom ...]
#   scripts/sources/fetch_sources.sh --spam-corpus
#     --from <dossier>  clone depuis des dépôts locaux `<dossier>/<nom>` (miroir hors ligne)
#                       au lieu de GitHub ; le commit est vérifié de la même façon.
#     nom               limite aux sources citées (stalwart, mox, rustical, sabre_dav, kumomta,
#                       pigeonhole, spamfilter, disposable, st0155, caldavtester, vobject).
#     --spam-corpus     récupère seulement le corpus public de SpamAssassin (conformité de
#                       l'anti-spam, sous-lot 11f) dans `.sources/spam_corpus/`, archives
#                       vérifiées par leur empreinte. Les messages restent la propriété de leurs
#                       auteurs : usage d'essai local, jamais versés dans le dépôt, jamais envoyés.
#
# Changer un commit figé est un changement comme un autre (décision P14) : plan, `SOURCES.md`
# mis à jour, validation du CTO.
set -euo pipefail

cd "$(dirname "$0")/../.."
ROOT="$(pwd)"
DEST="${ROOT}/.sources"

# nom | URL publique | commit figé | licence déclarée par le projet
SOURCES=(
    "stalwart|https://github.com/stalwartlabs/stalwart|3adead91f3c87e7415b58c9ed8e6ec05a5dda521|AGPL-3.0-only OR LicenseRef-SEL"
    "mox|https://github.com/mjl-/mox|b32f0def9763b2644ad7bd1e8b3894786e80858b|MIT"
    "rustical|https://github.com/lennart-k/rustical|0698bb6b89b51207652eb60973a86364c3446ecb|AGPL-3.0-or-later"
    "sabre_dav|https://github.com/sabre-io/dav|be1d58d6bce7ca33313b02909f9088c93c35db02|BSD-3-Clause"
    "kumomta|https://github.com/KumoCorp/kumomta|81f191dff64876f84ca949b7e1d7771ba335800b|Apache-2.0"
    "pigeonhole|https://github.com/dovecot/pigeonhole|1a57373a68439e323dcadc142d358515fe833e9e|LGPL-2.1"
    # Anti-spam (sous-lot 11a) : jeu de règles v3.0.8, liste des domaines jetables (branche
    # gh-pages) et Stalwart 0.15.5, dont seuls les fichiers d'essai de
    # `tests/resources/smtp/antispam/` sont lus (données, aucun code repris).
    "spamfilter|https://github.com/stalwartlabs/spam-filter|3a8ce00dcd988c281a6f4fb46204a351f5887105|MIT OR Apache-2.0"
    "disposable|https://github.com/disposable/disposable-email-domains|2a4b519dc349edfd3ccabded34c683ac06b84332|MIT"
    "st0155|https://github.com/stalwartlabs/stalwart|9aecfc1dfd53a87c8918a6a98123c50af2001998|AGPL-3.0-only OR LicenseRef-SEL"
    # Agendas et contacts (décision FA13, sous-lot 14a) : fichiers d'essai `.ics` et `.vcf` lus par
    # le banc de corpus de `lyxal_dav`, jamais versés dans le dépôt.
    "caldavtester|https://github.com/apple/ccs-caldavtester|bed21e5924275552c1561febc8203a9f194cf737|Apache-2.0"
    # Comportements dont les essais de `lyxal_dav` sont transposés (décision FA13, sous-lot 14e).
    "vobject|https://github.com/sabre-io/vobject|07b55f458a4a2b4490766e666c07231d9d717bff|BSD-3-Clause"
)

# Corpus public de SpamAssassin : dossier | archive | SHA-256
CORPUS_URL="https://spamassassin.apache.org/old/publiccorpus"
CORPUS_SETS=(
    "easy_ham|20030228_easy_ham|2b7b65904bcfcc31d2b5f51946f2d261370b257402cbbd62930b46ab83367438"
    "easy_ham_2|20030228_easy_ham_2|b4bd3dc5ae5b40f38e99a0e41ad7d16b428b56e818e3a6ffa07330d62004dd38"
    "hard_ham|20030228_hard_ham|ce2ce67880643dbde65ea7f85bffbfe4417349c4bd80b6b0de56262ae6b0a9c9"
    "spam|20030228_spam|c08debc32413804949a866be45ef78195cec2cbafd1da744ed76cdb860589743"
    "spam_2|20050311_spam_2|44280a0e28bf7645b2279e8e42659271ad82c6f40bf8d364dbda7f1df344a765"
)
CORPUS=0
FROM=""
WANTED=()
while [ "$#" -gt 0 ]; do
    case "$1" in
        --from)
            [ "$#" -ge 2 ] || { echo "--from demande un dossier" >&2; exit 2; }
            FROM="$(cd "$2" && pwd)"; shift 2 ;;
        --spam-corpus) CORPUS=1; shift ;;
        -h|--help) sed -n '2,27p' "$0"; exit 0 ;;
        -*) echo "option inconnue : $1" >&2; exit 2 ;;
        *) WANTED+=("$1"); shift ;;
    esac
done

# Git sans configuration de l'utilisateur ni du système, sans hooks, sans invite.
safe_git() {
    GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_SYSTEM=/dev/null GIT_TERMINAL_PROMPT=0 \
        git -c core.hooksPath=/dev/null -c advice.detachedHead=false -c protocol.file.allow=always "$@"
}

wanted() {
    [ "${#WANTED[@]}" -eq 0 ] && return 0
    local item
    for item in "${WANTED[@]}"; do [ "${item}" = "$1" ] && return 0; done
    return 1
}

for item in "${WANTED[@]}"; do
    known=0
    for entry in "${SOURCES[@]}"; do [ "${entry%%|*}" = "${item}" ] && known=1; done
    [ "${known}" = 1 ] || { echo "source inconnue : ${item}" >&2; exit 2; }
done

mkdir -p "${DEST}"

if [ "${CORPUS}" = 1 ]; then
    [ "${#WANTED[@]}" -eq 0 ] || { echo "--spam-corpus ne prend aucun nom" >&2; exit 2; }
    mkdir -p "${DEST}/spam_corpus"
    for entry in "${CORPUS_SETS[@]}"; do
        IFS='|' read -r name archive digest <<< "${entry}"
        if [ -d "${DEST}/spam_corpus/${name}" ]; then
            echo "${name} : déjà présent."
            continue
        fi
        tmp="$(mktemp -d "${DEST}/spam_corpus.XXXXXX")"
        curl --fail --silent --show-error --max-time 120 --max-filesize 10000000 \
            --output "${tmp}/${archive}.tar.bz2" "${CORPUS_URL}/${archive}.tar.bz2"
        if ! echo "${digest}  ${tmp}/${archive}.tar.bz2" | sha256sum --check --status; then
            rm -rf "${tmp}"
            echo "${name} : empreinte inattendue." >&2
            exit 1
        fi
        tar --extract --bzip2 --no-same-owner --no-same-permissions \
            --file "${tmp}/${archive}.tar.bz2" --directory "${tmp}" "${name}"
        mv "${tmp}/${name}" "${DEST}/spam_corpus/${name}"
        rm -rf "${tmp}"
        echo "${name} : empreinte vérifiée."
    done
    echo "Corpus prêt dans ${DEST}/spam_corpus."
    exit 0
fi

for entry in "${SOURCES[@]}"; do
    IFS='|' read -r name url commit licence <<< "${entry}"
    wanted "${name}" || continue
    dir="${DEST}/${name}"

    if [ -d "${dir}/.git" ]; then
        current="$(safe_git -C "${dir}" rev-parse HEAD)"
        if [ "${current}" != "${commit}" ]; then
            echo "${name} : ${dir} est au commit ${current}, attendu ${commit}. Supprimer ce dossier puis relancer." >&2
            exit 1
        fi
        echo "${name} : déjà présent au commit ${commit}."
    elif [ -e "${dir}" ]; then
        echo "${name} : ${dir} existe mais n'est pas un clone. Supprimer ce dossier puis relancer." >&2
        exit 1
    else
        origin="${url}"
        [ -n "${FROM}" ] && origin="file://${FROM}/${name}"
        echo "${name} : clone de ${origin} au commit ${commit} (${licence})."
        tmp="${dir}.partial"
        rm -rf "${tmp}"
        safe_git init --quiet "${tmp}"
        if [ -n "${FROM}" ]; then
            # Un miroir local superficiel ne sert que son sommet : on le prend, puis on vérifie.
            safe_git -C "${tmp}" fetch --quiet --depth 1 --no-tags --no-recurse-submodules "${origin}" HEAD
        else
            safe_git -C "${tmp}" fetch --quiet --depth 1 --no-tags --no-recurse-submodules "${origin}" "${commit}"
        fi
        fetched="$(safe_git -C "${tmp}" rev-parse FETCH_HEAD)"
        if [ "${fetched}" != "${commit}" ]; then
            rm -rf "${tmp}"
            echo "${name} : commit reçu ${fetched}, attendu ${commit}." >&2
            exit 1
        fi
        safe_git -C "${tmp}" checkout --quiet --detach FETCH_HEAD
        safe_git -C "${tmp}" remote add origin "${url}"
        mv "${tmp}" "${dir}"
        echo "${name} : commit ${commit} vérifié."
    fi

    if [ "${name}" = "stalwart" ]; then
        mkdir -p "${DEST}/reports"
        report="${DEST}/reports/stalwart_sel"
        python3 -I "${ROOT}/scripts/sources/strip_sel.py" "${dir}" --compare-ossify \
            --report "${report}.new.md" --json "${report}.new.json" >/dev/null
        # Le rapport gardé est celui du passage qui a retiré quelque chose (le premier) : un
        # nouveau passage sur une copie déjà triée ne l'écrase pas par un rapport vide.
        if [ ! -f "${report}.json" ] || grep -q '"file":' "${report}.new.json" \
            || ! grep -q '"deleted_files": \[\]' "${report}.new.json"; then
            mv "${report}.new.md" "${report}.md"
            mv "${report}.new.json" "${report}.json"
        else
            rm -f "${report}.new.md" "${report}.new.json"
        fi
        echo "${name} : code sous LicenseRef-SEL retiré et vérifié (rapport : .sources/reports/stalwart_sel.md)."
    fi
done

echo "Sources prêtes dans ${DEST}."
