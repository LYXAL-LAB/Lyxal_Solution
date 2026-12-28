#!/usr/bin/env bash
# Essai des agendas de l'hôte lyxal-groupware avec un logiciel indépendant (sous-lot 16e) :
# `caldav-server-tester`, qui éprouve une à une les fonctions d'un serveur par la bibliothèque
# `caldav` de Python.
#
# C'est un OUTIL EXTÉRIEUR : installé par pip dans un environnement virtuel du dossier de travail
# (versions figées ci-dessous), jamais lié à notre code, ni distribué avec lui, ni ajouté au
# workspace. Hors CI (accès à PyPI).
#
# Usage : scripts/conformance/caldav.sh [arguments de caldav-server-tester, ex. --run-feature …]
#
# Le serveur est l'essai `caldavtest_server` de `apps/lyxal-groupware/tests/it/dav.rs` : hôte
# complet sur une base embarquée neuve, HTTPS, mot de passe d'application de jean. L'outil ne rend
# pas de verdict : il décrit chaque fonction. À reporter dans crates/lyxal_calendar/README.md
# (« Conformité »).
#
# Variables : CALDAVTEST_WORK (dossier de travail, `.sources/caldavtest` par défaut).
set -euo pipefail

TESTER_VERSION="1.8.0"
CALDAV_VERSION="3.7.0"
VOBJECT_VERSION="0.9.13"

cd "$(dirname "$0")/../.."
ROOT="$(pwd)"
WORK="${CALDAVTEST_WORK:-${ROOT}/.sources/caldavtest}"
mkdir -p "${WORK}"

python3 -m venv "${WORK}/venv"
"${WORK}/venv/bin/pip" install --quiet \
    "caldav-server-tester==${TESTER_VERSION}" "caldav==${CALDAV_VERSION}" "vobject==${VOBJECT_VERSION}"

SERVER_PID=""
stop_server() {
    if [ -n "${SERVER_PID}" ]; then
        kill -- "-${SERVER_PID}" 2>/dev/null || true
        wait "${SERVER_PID}" 2>/dev/null || true
        SERVER_PID=""
    fi
}
trap stop_server EXIT

: >"${WORK}/server.log"
setsid cargo test -p lyxal-groupware --test it -- --ignored --nocapture --test-threads 1 \
    caldavtest_server >"${WORK}/server.log" 2>&1 &
SERVER_PID=$!
line=""
for _ in $(seq 1 1800); do
    line="$(grep -a -m1 -o 'CALDAVTEST host=.*' "${WORK}/server.log" || true)"
    [ -n "${line}" ] && break
    kill -0 "${SERVER_PID}" 2>/dev/null || break
    sleep 1
done
if [ -z "${line}" ]; then
    echo "serveur d'essai non prêt (journal : ${WORK}/server.log)" >&2
    exit 1
fi
field() { sed -n "s/.* $1=\([^ ]*\).*/\1/p" <<<"${line}"; }

# Mot de passe d'essai, d'une base qui disparaît avec le serveur
cat >"${WORK}/caldav.json" <<JSON
{ "default": {
  "caldav_url": "https://$(field name):$(field port)/dav/",
  "caldav_username": "$(field user)",
  "caldav_password": "$(field pass)",
  "caldav_ssl_verify_cert": "$(field ca)"
} }
JSON
CALDAV_SERVER_TESTER_LIMIT_OBJECTS="${CALDAV_SERVER_TESTER_LIMIT_OBJECTS:-1500}" \
    no_proxy="$(field name)" NO_PROXY="$(field name)" CALDAV_CONFIG_FILE="${WORK}/caldav.json" "${WORK}/venv/bin/python3" -I \
    "${ROOT}/scripts/conformance/caldav_tester.py" "$(field name)" "$(field host)" \
    --config-section default --verbose "$@" 2>&1 | tee "${WORK}/caldav.log"
