#!/usr/bin/env bash
# Essais POP3 de l'hôte lyxal-groupware avec des clients indépendants (plan du lot 9 du courrier,
# §9.3 ; sous-lot 9f) : `poplib` de la bibliothèque standard de Python et `fetchmail`.
#
# Les clients sont des OUTILS EXTÉRIEURS, pris tels que le système les fournit (Python 3,
# paquet `fetchmail` de Debian ou Ubuntu : `apt-get install fetchmail`) ; ils ne sont jamais liés
# à notre code, ni distribués avec lui, ni ajoutés au workspace. Hors CI : `fetchmail` n'est pas
# dans l'image de la CI (entrée en CI au lot 21 avec une image préparée, comme imaptest).
#
# Usage :
#   scripts/conformance/pop3.sh            poplib puis fetchmail (défaut)
#   scripts/conformance/pop3.sh poplib     poplib seul
#
# Le serveur est l'essai `pop3test_server` de lyxal-groupware
# (`apps/lyxal-groupware/tests/it/pop3test.rs`) : hôte complet sur une base embarquée neuve,
# écoutes `pop3` (STLS) et `pop3s` (TLS implicite), certificat d'essai de `mail.example.test`
# vérifié par les clients (autorité d'essai des fixtures de `lyxal_crypto`), six messages remis
# dans la boîte de réception de jean et écrits dans `<travail>/attendus/<n>.eml`. Le script le
# lance, attend sa ligne `POP3TEST …`, fait dialoguer les clients, puis l'arrête :
#
#   1. poplib (`pop3_poplib.py check`) : TLS implicite, puis STLS et AUTH PLAIN, puis contrôle ;
#      chaque RETR comparé octet pour octet ; DELE, RSET, QUIT ; UIDL stable ; LF seul refusé ;
#   2. fetchmail, TLS implicite, `keep` : les messages restants relevés par un agent de remise
#      (`mda`) et comparés aux messages remis (fins de ligne LF, comme fetchmail les remet) ;
#   3. fetchmail, STLS (`sslproto tls1.2+` sans `ssl`), `fetchall` sans `keep` : relevés et
#      effacés au QUIT ;
#   4. poplib (`pop3_poplib.py empty`) : boîte vide.
#
# Variables : POP3TEST_WORK (dossier de travail, `.sources/pop3test` par défaut).
# Résultats : `<travail>/pop3.log` ; à reporter dans crates/lyxal_mail/README.md
# (« Conformité : clients POP3 »).
set -euo pipefail

cd "$(dirname "$0")/../.."
ROOT="$(pwd)"
WORK="${POP3TEST_WORK:-${ROOT}/.sources/pop3test}"
MODE="${1:-all}"
case "${MODE}" in
    all | poplib) ;;
    *) echo "usage : $0 [all|poplib]" >&2; exit 2 ;;
esac
if [ "${MODE}" = "all" ] && ! command -v fetchmail >/dev/null 2>&1; then
    echo "fetchmail absent : l'installer (apt-get install fetchmail) ou lancer « $0 poplib »" >&2
    exit 2
fi

rm -rf "${WORK}"
mkdir -p "${WORK}/attendus" "${WORK}/releves-tls" "${WORK}/releves-stls"
LOG="${WORK}/pop3.log"
: >"${LOG}"

SERVER_PID=""
stop_server() {
    if [ -n "${SERVER_PID}" ]; then
        kill -- "-${SERVER_PID}" 2>/dev/null || true
        wait "${SERVER_PID}" 2>/dev/null || true
        SERVER_PID=""
    fi
}
trap stop_server EXIT

LYXAL_POP3TEST_DIR="${WORK}/attendus" setsid cargo test -p lyxal-groupware --test it -- \
    --ignored --nocapture --test-threads 1 pop3test_server >"${WORK}/server.log" 2>&1 &
SERVER_PID=$!
line=""
for _ in $(seq 1 1800); do
    line="$(grep -a -m1 -o 'POP3TEST host=.*' "${WORK}/server.log" || true)"
    [ -n "${line}" ] && break
    if ! kill -0 "${SERVER_PID}" 2>/dev/null; then
        echo "le serveur d'essai s'est arrêté (journal : ${WORK}/server.log)" >&2
        exit 1
    fi
    sleep 1
done
if [ -z "${line}" ]; then
    echo "serveur d'essai non prêt (journal : ${WORK}/server.log)" >&2
    exit 1
fi
field() { sed -n "s/.* $1=\([^ ]*\).*/\1/p" <<<"${line}"; }
HOST="$(field host)"
STLS_PORT="$(field stls)"
TLS_PORT="$(field tls)"
USER_NAME="$(field user)"
PASS="$(field pass)"
CA="$(field ca)"
NAME="$(field name)"
COMMON=(--host "${HOST}" --stls "${STLS_PORT}" --tls "${TLS_PORT}" --user "${USER_NAME}"
    --password "${PASS}" --ca "${CA}" --name "${NAME}" --dir "${WORK}/attendus")

status=0
echo "=== poplib (check)" | tee -a "${LOG}"
python3 -I "${ROOT}/scripts/conformance/pop3_poplib.py" check "${COMMON[@]}" 2>&1 | tee -a "${LOG}" || status=1

if [ "${MODE}" = "all" ]; then
    # Agent de remise : chaque message relevé dans un fichier numéroté, dans l'ordre
    cat >"${WORK}/mda.sh" <<'EOF'
#!/bin/sh
dir="$1"
n=$(($(find "${dir}" -name '*.eml' | wc -l) + 1))
cat >"${dir}/${n}.eml"
EOF
    chmod 0700 "${WORK}/mda.sh"
    # fetchmail : options communes (aucun courrier renvoyé, en-tête Received non ajouté, adresses
    # non réécrites, certificat vérifié par l'autorité d'essai). fetchmail se connecte à
    # l'adresse de `via` et l'annonce comme nom du serveur : l'hôte sert alors son certificat par
    # défaut, vérifié sous son nom (`default.example.test`, fixtures de lyxal_crypto)
    rc() {
        local file="$1" port="$2" transport="$3" keep="$4" out="$5"
        cat >"${file}" <<EOF
set no bouncemail
set invisible
poll ${NAME} via ${HOST} port ${port} protocol pop3 uidl
    user "${USER_NAME}" there with password "${PASS}" is "$(id -un)" here
    ${transport} sslcertck sslcertfile "${CA}" sslcommonname "default.example.test"
    ${keep} no rewrite
    mda "${WORK}/mda.sh ${out}"
EOF
        chmod 0600 "${file}"
    }
    fetch() {
        local name="$1" file="$2"
        echo "=== fetchmail (${name})" | tee -a "${LOG}"
        local code=0
        HOME="${WORK}" fetchmail --nodetach --nosyslog -v -f "${file}" -i "${WORK}/${name}.ids" \
            --pidfile "${WORK}/${name}.pid" >>"${LOG}" 2>&1 || code=$?
        # 0 : messages relevés ; 1 : aucun message (échec ici)
        if [ "${code}" -ne 0 ]; then
            echo "ÉCART : fetchmail (${name}) a rendu le code ${code}" | tee -a "${LOG}"
            status=1
        fi
    }
    # Compare les messages relevés aux messages remis 2 à 6 (le 1 est effacé par poplib)
    compare() {
        local name="$1" out="$2"
        local count
        count="$(find "${out}" -name '*.eml' | wc -l)"
        local remaining=$(($(find "${WORK}/attendus" -name '*.eml' | wc -l) - 1))
        if [ "${count}" -ne "${remaining}" ]; then
            echo "ÉCART : fetchmail (${name}) : ${count} messages relevés, ${remaining} attendus" | tee -a "${LOG}"
            status=1
        fi
        for n in $(seq 1 "${count}"); do
            if ! python3 -I - "${WORK}/attendus/$((n + 1)).eml" "${out}/${n}.eml" <<'EOF'; then
import sys
expected = open(sys.argv[1], "rb").read().replace(b"\r\n", b"\n")
got = open(sys.argv[2], "rb").read()
sys.exit(0 if got == expected else 1)
EOF
                echo "ÉCART : fetchmail (${name}) : message $((n + 1)) différent du message remis" | tee -a "${LOG}"
                status=1
            fi
        done
        echo "fetchmail (${name}) : ${count} messages relevés et comparés" | tee -a "${LOG}"
    }
    rc "${WORK}/fetchmailrc-tls" "${TLS_PORT}" "ssl" "keep" "${WORK}/releves-tls"
    fetch tls "${WORK}/fetchmailrc-tls"
    compare tls "${WORK}/releves-tls"
    rc "${WORK}/fetchmailrc-stls" "${STLS_PORT}" "sslproto 'tls1.2+'" "fetchall nokeep" "${WORK}/releves-stls"
    fetch stls "${WORK}/fetchmailrc-stls"
    compare stls "${WORK}/releves-stls"
    echo "=== poplib (empty)" | tee -a "${LOG}"
    python3 -I "${ROOT}/scripts/conformance/pop3_poplib.py" empty "${COMMON[@]}" 2>&1 | tee -a "${LOG}" || status=1
fi

stop_server
if [ "${status}" -eq 0 ]; then
    echo "POP3 : clients conformes (journal : ${LOG})"
else
    echo "POP3 : écarts relevés (journal : ${LOG})" >&2
fi
exit "${status}"
