#!/usr/bin/env bash
# Essai ManageSieve de l'hôte lyxal-groupware avec un client indépendant (sous-lot 10e du lot 10
# du courrier) : `sievelib` de Python (client ManageSieve, licence MPL-2.0) puis `sieve-connect`
# (client en Perl, licence BSD, paquet `sieve-connect` de Debian ou d'Ubuntu).
#
# Les clients sont des OUTILS EXTÉRIEURS : `sievelib` est installé par pip dans un environnement
# virtuel du dossier de travail (version figée ci-dessous), `sieve-connect` est pris dans le PATH
# (phase sautée, et signalée, s'il manque) ; ils ne sont jamais liés à notre code, ni distribués
# avec lui, ni ajoutés au workspace. Hors CI (accès à PyPI).
#
# Usage : scripts/conformance/managesieve.sh
#
# Le serveur est l'essai `managesievetest_server` de lyxal-groupware
# (`apps/lyxal-groupware/tests/it/managesieve.rs`) : hôte complet sur une base embarquée neuve,
# écoute `managesieve` en STARTTLS, certificat d'essai de `mail.example.test` vérifié par le
# client (autorité d'essai des fixtures de `lyxal_crypto`), mot de passe d'application de jean.
# Le script le lance, attend sa ligne `MANAGESIEVETEST …`, fait dialoguer le client
# (`managesieve_sievelib.py`), puis l'arrête.
#
# Variables : MANAGESIEVETEST_WORK (dossier de travail, `.sources/managesievetest` par défaut).
# Résultats : `<travail>/managesieve.log` ; à reporter dans crates/lyxal_mail/README.md
# (« Conformité : client ManageSieve »).
set -euo pipefail

SIEVELIB_VERSION="1.6.0"

cd "$(dirname "$0")/../.."
ROOT="$(pwd)"
WORK="${MANAGESIEVETEST_WORK:-${ROOT}/.sources/managesievetest}"

rm -rf "${WORK}"
mkdir -p "${WORK}"
LOG="${WORK}/managesieve.log"
: >"${LOG}"

python3 -m venv "${WORK}/venv"
"${WORK}/venv/bin/pip" install --quiet "sievelib==${SIEVELIB_VERSION}"

SERVER_PID=""
stop_server() {
    if [ -n "${SERVER_PID}" ]; then
        kill -- "-${SERVER_PID}" 2>/dev/null || true
        wait "${SERVER_PID}" 2>/dev/null || true
        SERVER_PID=""
    fi
}
trap stop_server EXIT

setsid cargo test -p lyxal-groupware --test it -- --ignored --nocapture --test-threads 1 \
    managesievetest_server >"${WORK}/server.log" 2>&1 &
SERVER_PID=$!
line=""
for _ in $(seq 1 1800); do
    line="$(grep -a -m1 -o 'MANAGESIEVETEST host=.*' "${WORK}/server.log" || true)"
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

status=0
echo "=== sievelib ${SIEVELIB_VERSION}" | tee -a "${LOG}"
"${WORK}/venv/bin/python3" -I "${ROOT}/scripts/conformance/managesieve_sievelib.py" \
    --host "$(field host)" --port "$(field port)" --user "$(field user)" \
    --password "$(field pass)" --ca "$(field ca)" --name "$(field name)" 2>&1 | tee -a "${LOG}" || status=1

# sieve-connect : chaque commande ouvre sa propre session (STARTTLS, certificat vérifié par
# l'autorité d'essai, AUTHENTICATE PLAIN, mot de passe lu sur le descripteur 3).
sc() {
    sieve-connect --server "$(field host)" --port "$(field port)" --user "$(field user)" \
        --tlscafile "$(field ca)" --tlshostname "$(field name)" --authmech PLAIN \
        --passwordfd 3 "$@" 3<<<"$(field pass)"
}
# expect ok|fail <étape> <commande…> : la commande doit réussir (ok) ou échouer (fail).
expect() {
    local want="$1" label="$2" got=ok
    shift 2
    "$@" >>"${LOG}" 2>&1 || got=fail
    if [ "${got}" = "${want}" ]; then echo "ok     ${label}" | tee -a "${LOG}"; else
        echo "ÉCART : ${label}" | tee -a "${LOG}"
        status=1
    fi
}
listed() { sc --list 2>&1 | tee -a "${LOG}" | grep -Eq "$1"; }
listed_empty() { ! sc --list 2>&1 | tee -a "${LOG}" | grep -q '[^[:space:]]'; }
same_text() { cmp -s <(tr -d '\r' <"$1") "$2"; }
if command -v sieve-connect >/dev/null 2>&1; then
    echo "=== $(sieve-connect --version 2>&1 | head -1)" | tee -a "${LOG}"
    printf 'require ["fileinto"];\nif header :contains "subject" "lot" { fileinto "Lots"; }\n' \
        >"${WORK}/tri.sieve"
    printf 'if true { stop;\n' >"${WORK}/invalide.sieve"
    expect ok "CHECKSCRIPT d'un script valide" sc --checkscript --localsieve "${WORK}/tri.sieve"
    expect fail "CHECKSCRIPT d'un script invalide refusé" \
        sc --checkscript --localsieve "${WORK}/invalide.sieve"
    expect ok "PUTSCRIPT" sc --upload --localsieve "${WORK}/tri.sieve" --remotesieve Tri
    expect ok "SETACTIVE" sc --activate --remotesieve Tri
    expect ok "LISTSCRIPTS : Tri actif" listed '^"Tri" ACTIVE$'
    expect ok "GETSCRIPT" sc --download --remotesieve Tri --localsieve "${WORK}/lu.sieve"
    expect ok "GETSCRIPT rend le texte rangé" same_text "${WORK}/lu.sieve" "${WORK}/tri.sieve"
    expect fail "DELETESCRIPT du script actif refusé" sc --delete --remotesieve Tri
    expect ok "SETACTIVE \"\" désactive" sc --deactivate
    expect ok "DELETESCRIPT" sc --delete --remotesieve Tri
    expect ok "LISTSCRIPTS vide à la fin" listed_empty
else
    echo "sieve-connect absent du PATH : phase non passée" | tee -a "${LOG}"
fi

stop_server
if [ "${status}" -eq 0 ]; then
    echo "ManageSieve : clients conformes (journal : ${LOG})"
else
    echo "ManageSieve : écarts relevés (journal : ${LOG})" >&2
fi
exit "${status}"
