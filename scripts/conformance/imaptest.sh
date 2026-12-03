#!/usr/bin/env bash
# Banc de conformité IMAP `imaptest` (Dovecot) contre l'hôte lyxal-groupware (plan du lot 8 du
# courrier, §19, décision I27, question Q4 ; sous-lot 8e).
#
# `imaptest` est un OUTIL EXTÉRIEUR : il est construit ici depuis ses sources, à des commits
# figés, dans un dossier de travail hors du dépôt suivi (`.sources/`, ignoré par Git), et lancé
# contre une écoute IMAP ; il n'est jamais lié à notre code, ni distribué avec lui, ni ajouté au
# workspace. Licence : MIT (fichiers COPYING et COPYING.MIT d'imaptest) ; il lie des
# bibliothèques de Dovecot sous MIT ou LGPL-2.1 (même COPYING). Hors CI au lot 8 : il télécharge
# ses sources (la CI n'appelle pas Internet, décision P10) ; entrée en CI au lot 21 avec une
# image préparée.
#
# Usage :
#   scripts/conformance/imaptest.sh build     construit Dovecot (bibliothèques) et imaptest
#   scripts/conformance/imaptest.sh scripts   scripts de conformité (`test=`) d'imaptest
#   scripts/conformance/imaptest.sh stress    charge : 10 clients pendant 5 minutes
#   scripts/conformance/imaptest.sh stress-sort  charge avec SEARCH, SORT et THREAD mêlés
#                                             (plan du lot 9, §9.3 ; sous-lot 9f)
#   scripts/conformance/imaptest.sh all       scripts, stress et stress-sort, dans l'ordre (défaut)
#
# Pour `scripts` et `stress`, le serveur est l'essai `imaptest_server` de lyxal-groupware
# (`apps/lyxal-groupware/tests/it/imaptest.rs`) : hôte complet sur une base embarquée neuve,
# écoute `imaps` (TLS implicite, certificat d'essai), compte et mot de passe d'application de
# jean. Le script le lance, attend sa ligne `IMAPTEST host=… port=… user=… pass=…`, lance
# imaptest, puis l'arrête. Chaque mode a son propre serveur (base neuve).
#
# Variables : IMAPTEST_WORK (dossier de travail, `.sources/imaptest` par défaut),
# LYXAL_IMAPTEST_PORT (10993), IMAPTEST_CLIENTS (10), IMAPTEST_SECS (300), JOBS (cœurs).
#
# Dépendances de construction (Debian ou Ubuntu) : build-essential autoconf automake libtool
# pkg-config bison flex gettext libssl-dev zlib1g-dev git curl.
#
# Résultats : `<travail>/scripts.log`, `<travail>/stress.log`, `<travail>/stress-sort.log` ; à
# reporter dans
# crates/lyxal_mail/README.md (« Conformité : imaptest »).
set -euo pipefail

cd "$(dirname "$0")/../.."
ROOT="$(pwd)"
WORK="${IMAPTEST_WORK:-${ROOT}/.sources/imaptest}"
PORT="${LYXAL_IMAPTEST_PORT:-10993}"
CLIENTS="${IMAPTEST_CLIENTS:-10}"
SECS="${IMAPTEST_SECS:-300}"
JOBS="${JOBS:-$(nproc 2>/dev/null || echo 2)}"

# Commits figés (branche main des deux dépôts, lus le 30 novembre 2026)
DOVECOT_URL="https://github.com/dovecot/core"
DOVECOT_COMMIT="bf4b1eadd502e25e63d94ddacc882e180dce81a3"
IMAPTEST_URL="https://github.com/dovecot/imaptest"
IMAPTEST_COMMIT="f0fbd425be10348a5fc95abdd440fc65d1aaedea"
# Boîte de départ de la charge (messages de la liste de diffusion de Dovecot, Message-ID uniques,
# documentation d'imaptest) : téléchargée, jamais versée dans le dépôt
MBOX_URL="https://www.dovecot.org/tmp/dovecot-crlf"
MBOX_SHA256="e07fd2fab006d9a96c80300e41cd27ee71f0afbbb4e22c5589cc3e468b2ee18c"

IMAPTEST_BIN="${WORK}/imaptest/src/imaptest"

# Clone superficiel d'un commit figé, vérifié ; aucun hook ni sous-module
fetch() {
    local url="$1" commit="$2" dest="$3"
    if [ -d "${dest}/.git" ]; then
        local head
        head="$(git -C "${dest}" rev-parse HEAD)"
        if [ "${head}" != "${commit}" ]; then
            echo "${dest} est au commit ${head}, attendu ${commit} : le supprimer pour le recloner" >&2
            exit 1
        fi
        return
    fi
    git init -q "${dest}"
    git -C "${dest}" -c core.hooksPath=/dev/null fetch -q --depth 1 "${url}" "${commit}"
    git -C "${dest}" -c core.hooksPath=/dev/null checkout -q FETCH_HEAD
    test "$(git -C "${dest}" rev-parse HEAD)" = "${commit}"
}

build() {
    mkdir -p "${WORK}"
    fetch "${DOVECOT_URL}" "${DOVECOT_COMMIT}" "${WORK}/core"
    fetch "${IMAPTEST_URL}" "${IMAPTEST_COMMIT}" "${WORK}/imaptest"
    if [ ! -x "${WORK}/core/src/lib-dovecot/.libs/libdovecot.so" ] && [ ! -f "${WORK}/core/dovecot-config" ]; then
        (cd "${WORK}/core" && ./autogen.sh && ./configure --enable-silent-rules --with-ssl=openssl --without-docs && make -j"${JOBS}")
    fi
    if [ ! -x "${IMAPTEST_BIN}" ]; then
        (cd "${WORK}/imaptest" && ./autogen.sh && ./configure --with-dovecot=../core && make -j"${JOBS}")
    fi
    if [ ! -f "${WORK}/dovecot-crlf" ]; then
        curl -sSfL -o "${WORK}/dovecot-crlf.part" "${MBOX_URL}"
        echo "${MBOX_SHA256}  ${WORK}/dovecot-crlf.part" | sha256sum -c --quiet
        mv "${WORK}/dovecot-crlf.part" "${WORK}/dovecot-crlf"
    fi
    "${IMAPTEST_BIN}" --help >/dev/null 2>&1 || true
    echo "imaptest construit : ${IMAPTEST_BIN}"
}

SERVER_PID=""
stop_server() {
    if [ -n "${SERVER_PID}" ]; then
        # Groupe de processus entier : cargo et le binaire d'essai
        kill -- "-${SERVER_PID}" 2>/dev/null || true
        wait "${SERVER_PID}" 2>/dev/null || true
        SERVER_PID=""
    fi
}
trap stop_server EXIT

# Lance l'hôte d'essai et lit ses paramètres de connexion (HOST, SERVER_PORT, USER_NAME, PASS)
start_server() {
    local log="$1"
    LYXAL_IMAPTEST_PORT="${PORT}" setsid cargo test -p lyxal-groupware --test it -- \
        --ignored --nocapture --test-threads 1 imaptest_server >"${log}" 2>&1 &
    SERVER_PID=$!
    local line=""
    for _ in $(seq 1 1800); do
        line="$(grep -a -m1 -o 'IMAPTEST host=.*' "${log}" || true)"
        if [ -n "${line}" ]; then
            break
        fi
        if ! kill -0 "${SERVER_PID}" 2>/dev/null; then
            echo "le serveur d'essai s'est arrêté (journal : ${log})" >&2
            exit 1
        fi
        sleep 1
    done
    if [ -z "${line}" ]; then
        echo "serveur d'essai non prêt (journal : ${log})" >&2
        exit 1
    fi
    HOST="$(sed -n 's/.* host=\([^ ]*\).*/\1/p' <<<"${line}")"
    SERVER_PORT="$(sed -n 's/.* port=\([^ ]*\).*/\1/p' <<<"${line}")"
    USER_NAME="$(sed -n 's/.* user=\([^ ]*\).*/\1/p' <<<"${line}")"
    PASS="$(sed -n 's/.* pass=\([^ ]*\).*/\1/p' <<<"${line}")"
}

run_scripts() {
    # Scripts de conformité : un test demandant une capacité non annoncée (SORT, THREAD,
    # CATENATE, MULTIAPPEND, NOTIFY, ESORT…) est sauté par imaptest lui-même (en-tête
    # `capabilities`). Un script qui écrit un littéral dans ses commandes (`{{{`, `~{{{` :
    # append-binary) arrête imaptest (« FIXME: Add support for sync literals ») sans LITERAL+ :
    # Lyxal annonce LITERAL- (décision I4) ; ces scripts sont écartés, et chaque script est lancé
    # seul (un résumé par script dans scripts.log)
    local tests="${WORK}/tests-lyxal"
    rm -rf "${tests}"
    mkdir -p "${tests}"
    start_server "${WORK}/server-scripts.log"
    : >"${WORK}/scripts.log"
    local source="${WORK}/imaptest/src/tests"
    for script in "${source}"/*; do
        local name
        name="$(basename "${script}")"
        case "${name}" in *.mbox) continue ;; esac
        [ -f "${script}" ] || continue
        if grep -aq '{{{' "${script}"; then
            echo "${name} : écarté (littéral dans une commande, LITERAL+ exigé par imaptest)" >>"${WORK}/scripts.log"
            continue
        fi
        rm -rf "${tests:?}"/*
        cp "${script}" "${tests}/"
        [ -f "${script}.mbox" ] && cp "${script}.mbox" "${tests}/"
        [ -f "${source}/default.mbox" ] && cp "${source}/default.mbox" "${tests}/"
        {
            echo "=== ${name}"
            "${IMAPTEST_BIN}" host="${HOST}" port="${SERVER_PORT}" user="${USER_NAME}" pass="${PASS}" \
                ssl=any-cert test="${tests}" 2>&1 || true
        } >>"${WORK}/scripts.log"
    done
    stop_server
    grep -a -E '^=== |test groups|individual commands' "${WORK}/scripts.log" || true
}

run_stress() {
    start_server "${WORK}/server-stress.log"
    "${IMAPTEST_BIN}" host="${HOST}" port="${SERVER_PORT}" user="${USER_NAME}" pass="${PASS}" \
        ssl=any-cert mbox="${WORK}/dovecot-crlf" clients="${CLIENTS}" secs="${SECS}" \
        2>&1 | tee "${WORK}/stress.log" || true
    stop_server
}

# Charge du lot 9 : en plus des commandes par défaut d'imaptest, SEARCH, SORT et THREAD tirés au
# sort (poids relatifs des états d'imaptest ; SORT et THREAD sont à 0 par défaut)
run_stress_sort() {
    start_server "${WORK}/server-stress-sort.log"
    "${IMAPTEST_BIN}" host="${HOST}" port="${SERVER_PORT}" user="${USER_NAME}" pass="${PASS}" \
        ssl=any-cert mbox="${WORK}/dovecot-crlf" clients="${CLIENTS}" secs="${SECS}" \
        search=20 sort=20 thread=10 \
        2>&1 | tee "${WORK}/stress-sort.log" || true
    stop_server
}

MODE="${1:-all}"
case "${MODE}" in
    build) build ;;
    scripts) build; run_scripts ;;
    stress) build; run_stress ;;
    stress-sort) build; run_stress_sort ;;
    all) build; run_scripts; run_stress; run_stress_sort ;;
    *) echo "usage : $0 [build|scripts|stress|stress-sort|all]" >&2; exit 2 ;;
esac
