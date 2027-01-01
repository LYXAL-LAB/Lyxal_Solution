#!/usr/bin/env bash
# Conformité JMAP de l'hôte lyxal-groupware par deux suites publiques (sous-lot 12j) :
#   * fastmail : `fastmail/JMAP-TestSuite` (Perl, licence MIT-0) ;
#   * jmapio   : `jmapio/jmap-test-suite` (Node ; AUCUNE LICENCE publiée : lancée, jamais recopiée).
#
# Ce sont des OUTILS EXTÉRIEURS, aux versions figées ci-dessous, téléchargés dans le dossier de
# travail, jamais liés à notre code ni distribués avec lui. Hors CI (réseau).
#
# Usage : scripts/conformance/jmap.sh [fastmail|jmapio]      les deux sans argument
#         scripts/conformance/jmap.sh run <commande…>        un logiciel JMAP, face au même serveur
#                                     (JMAP_URL, JMAP_CA, JMAP_ACCOUNTS : port local qui rend un
#                                     compte neuf par connexion, en une ligne JSON)
#
# Le serveur est l'essai `jmaptest_server` de `apps/lyxal-groupware/tests/it/jmaptest.rs` : hôte
# complet sur une base neuve en mémoire, comptes et mots de passe d'essai qui disparaissent avec
# lui. Serveur et suites tournent dans un espace de noms sans réseau extérieur (`unshare`), où le
# serveur tient le port 443 : rien ne sort, `smee.io` dont la seconde se sert compris.
# Bilan : crates/lyxal_mail/README.md.
#
# Variables : JMAPTEST_WORK (dossier de travail, `.sources/jmaptest` par défaut),
# JMAPTEST_FILTER (fastmail : chemins d'essais, `t` par défaut ; jmapio : motif de `--filter`).
set -euo pipefail

FASTMAIL_COMMIT="52161b5"
JMAPIO_COMMIT="0f2c117"
CPANM_VERSION="1.7048"
CPANM_SHA256="59b60907ab9fa4f72ca2004fbe6054911439ae9a906890b4d842a87b25f20f3c"
JMAP_TESTER_VERSION="0.113"
TYPESCRIPT_VERSION="5.9.3"
NODE_TYPES_VERSION="22.19.9"

cd "$(dirname "$0")/../.."
ROOT="$(pwd)"
WORK="${JMAPTEST_WORK:-${ROOT}/.sources/jmaptest}"
mkdir -p "${WORK}"

# Dépôt public au commit voulu
fetch() {
    [ -d "${WORK}/$2" ] || git clone --quiet "https://github.com/$1" "${WORK}/$2"
    git -C "${WORK}/$2" checkout --quiet "$3"
}

prepare_fastmail() {
    fetch fastmail/JMAP-TestSuite fastmail "${FASTMAIL_COMMIT}"
    local archive="${WORK}/cpanm.tar.gz" cpanm="${WORK}/App-cpanminus-${CPANM_VERSION}/bin/cpanm"
    if [ ! -f "${cpanm}" ]; then
        curl -sSfL -o "${archive}" \
            "https://cpan.metacpan.org/authors/id/M/MI/MIYAGAWA/App-cpanminus-${CPANM_VERSION}.tar.gz"
        echo "${CPANM_SHA256}  ${archive}" | sha256sum --check --quiet
        tar -xzf "${archive}" -C "${WORK}"
    fi
    cpan() {
        PERL_CPANM_HOME="${WORK}/cpanm" perl "${cpanm}" --quiet --notest \
            --local-lib-contained "${WORK}/perl" --mirror https://cpan.metacpan.org --mirror-only "$@"
    }
    cpan "JMAP::Tester@${JMAP_TESTER_VERSION}" LWP::Protocol::https
    cpan --installdeps "${WORK}/fastmail"
}

prepare_jmapio() {
    fetch jmapio/jmap-test-suite jmapio "${JMAPIO_COMMIT}"
    npm --prefix "${WORK}/jmapio" install --silent --no-save --no-package-lock --ignore-scripts \
        "typescript@${TYPESCRIPT_VERSION}" "@types/node@${NODE_TYPES_VERSION}"
    npm --prefix "${WORK}/jmapio" run --silent build
}

# Hors de l'espace de noms : sources, modules et exécutable d'essai
if [ "${1:-}" != "--inside" ]; then
    [ $# -gt 0 ] || set -- fastmail jmapio
    if [ "$1" != run ]; then
        for suite in "$@"; do "prepare_${suite}"; done
    fi
    # JMAPTEST_BINARY : exécutable d'essai déjà compilé
    binary="${JMAPTEST_BINARY:-}"
    if [ -z "${binary}" ]; then
        cargo test -p lyxal-groupware --test it --no-run 2>&1 | tee "${WORK}/build.log"
        binary="$(sed -n 's/.*Executable.*(\(.*\))$/\1/p' "${WORK}/build.log")"
    fi
    exec unshare --user --map-root-user --mount --net "$0" --inside "$(realpath "${binary}")" "$@"
fi
BINARY="$2"
shift 2
# Interface locale active (`ip link set lo up`, sans dépendre d'iproute2)
python3 -Ic 'import fcntl, socket, struct
fcntl.ioctl(socket.socket(), 0x8914, struct.pack("16sH14x", b"lo", 1))'

SERVER_PID=""
stop_server() {
    if [ -n "${SERVER_PID}" ]; then
        kill "${SERVER_PID}" 2>/dev/null || true
        wait "${SERVER_PID}" 2>/dev/null || true
        SERVER_PID=""
    fi
}
trap stop_server EXIT

: >"${WORK}/server.log"
(cd apps/lyxal-groupware && exec "${BINARY}" --ignored --nocapture --test-threads 1 \
    jmaptest_server) >"${WORK}/server.log" 2>&1 &
SERVER_PID=$!
line=""
for _ in $(seq 1 120); do
    line="$(grep -a -m1 -o 'JMAPTEST name=.*' "${WORK}/server.log" || true)"
    [ -n "${line}" ] && break
    kill -0 "${SERVER_PID}" 2>/dev/null || break
    sleep 1
done
if [ -z "${line}" ]; then
    echo "serveur d'essai non prêt (journal : ${WORK}/server.log)" >&2
    exit 1
fi
field() { sed -n "s/.* $1=\([^ ]*\).*/\1/p" <<<"${line}"; }
NAME="$(field name)"
URL="https://${NAME}"
CA="$(field ca)"
echo "127.0.0.1 localhost ${NAME}" >"${WORK}/hosts"
mount --bind "${WORK}/hosts" /etc/hosts

# Commande sans les variables de l'appelant
alone() { env -i HOME="${WORK}" PATH="${PATH}" LANG=C.UTF-8 "$@"; }

run_fastmail() {
    cat >"${WORK}/fastmail.json" <<JSON
{ "adapter": "=Lyxal", "base_uri": "${URL}", "accounts": "$(field accounts)" }
JSON
    (cd "${WORK}/fastmail" && alone JMAP_SERVER_ADAPTER_FILE="${WORK}/fastmail.json" \
        PERL5LIB="${WORK}/perl/lib/perl5" PERL_LWP_SSL_CA_FILE="${CA}" \
        prove -I"${ROOT}/scripts/conformance/jmap_perl" -Ilib -r ${JMAPTEST_FILTER:-t}) \
        2>&1 | tee "${WORK}/fastmail.log"
}

# Compte neuf : sa ligne JSON
account() {
    exec 9<>"/dev/tcp/127.0.0.1/$(field accounts)"
    head -n 1 <&9
    exec 9>&-
}

run_jmapio() {
    cat >"${WORK}/jmapio.json" <<JSON
{ "sessionUrl": "${URL}/.well-known/jmap", "authMethod": "basic", "timeout": 30000,
  "users": { "primary": $(account), "secondary": $(account) } }
JSON
    (cd "${WORK}/jmapio" && alone NODE_EXTRA_CA_CERTS="${CA}" \
        node dist/cli.js -c "${WORK}/jmapio.json" -o "${WORK}/jmapio-report.json" --verbose \
        ${JMAPTEST_FILTER:+--filter "${JMAPTEST_FILTER}"}) 2>&1 | tee "${WORK}/jmapio.log"
}

if [ "$1" = run ]; then
    shift
    alone JMAP_URL="${URL}" JMAP_CA="${CA}" JMAP_ACCOUNTS="$(field accounts)" "$@"
    exit
fi
status=0
for suite in "$@"; do "run_${suite}" || status=1; done
exit "${status}"
