#!/usr/bin/env bash
# Essais réels de lyxal_infra sur une Instance Scaleway (Ubuntu 24.04).
#
# Usage : coller ce fichier entier dans les « données utilisateur » (cloud-init) d'une Instance
# Ubuntu 24.04 (4 Go de mémoire au moins pour la compilation), après avoir rempli les trois
# variables ci-dessous. Au démarrage, l'Instance installe les outils de compilation et Rust,
# clone le dépôt, lance les essais ignorés `live_scaleway*` de lyxal_infra (lecture seule, puis
# cycle complet sur la zone d'essai) et écrit tout le journal dans /var/log/lyxal-essai.log et
# sur la console série. À la fin, le résultat est publié dans la zone d'essai par l'API, en TXT
# `_lyxal-essai-resultat` (« ok <date> » ou « echec <essai> <date> », commentaire
# `lyxal:essai-resultat`) : il se lit de loin par l'API ou par le DNS, sans se connecter à
# l'Instance.
#
# La clé est une clé d'essai jetable (application IAM limitée au projet d'essai) : la supprimer
# dans la console Scaleway, avec l'Instance, une fois l'essai lu. Elle n'est jamais affichée ;
# elle reste dans les données utilisateur de l'Instance tant que celle-ci existe.
#
# SurrealDB n'est pas installé : les essais utilisent le moteur embarqué (`mem://`).

set -euo pipefail

SCW_SECRET_KEY="COLLER_ICI"
SCW_PROJECT_ID="COLLER_ICI"
ZONE="lyxal-test.eu"

REPO="https://github.com/LYXAL-LAB/Lyxal_Solution"
BRANCH="claude/busy-feynman-mtqh9x"
WORKDIR="/opt/lyxal"
LOG="/var/log/lyxal-essai.log"
RESULT_NAME="_lyxal-essai-resultat"
API="https://api.scaleway.com/domain/v2beta1/dns-zones/${ZONE}/records"

export HOME="${HOME:-/root}"
export DEBIAN_FRONTEND=noninteractive

# Journal complet dans le fichier et sur la console série
touch "$LOG"
chmod 600 "$LOG"
exec > >(tee -a "$LOG" /dev/console) 2>&1

step() { echo "[lyxal-essai $(date -u +%H:%M:%S)] $*"; }

# En-tête d'authentification dans un fichier privé : la clé n'apparaît ni dans le journal ni
# dans la liste des processus
AUTH_HEADER="$(mktemp)"
chmod 600 "$AUTH_HEADER"
printf 'X-Auth-Token: %s\n' "$SCW_SECRET_KEY" > "$AUTH_HEADER"

STATUS="echec preparation"
PUBLISHED=0

# Publie le résultat en TXT : anciennes lignes du même nom supprimées et nouvelle ajoutée dans
# une seule modification groupée.
publish_result() {
  local value="$1"
  step "publication du résultat : ${value}"
  local ids body
  if ! ids="$(curl -sS --fail-with-body -H @"$AUTH_HEADER" \
      "${API}?name=${RESULT_NAME}&type=TXT&page_size=100" \
      | jq -r --arg n "$RESULT_NAME" '.records[] | select(.name == $n and .type == "TXT") | .id')"; then
    step "lecture des anciens résultats en échec"
    ids=""
  fi
  body="$(jq -n --arg n "$RESULT_NAME" --arg v "$value" --arg ids "$ids" '{
    changes: (
      [($ids | split("\n")[] | select(length > 0) | { delete: { id: . } })]
      + [{ add: { records: [{ name: $n, type: "TXT", data: ("\"" + $v + "\""), ttl: 300,
            comment: "lyxal:essai-resultat" }] } }]
    ),
    return_all_records: false,
    disallow_new_zone_creation: true
  }')"
  if curl -sS --fail-with-body -o /dev/null -X PATCH -H @"$AUTH_HEADER" \
      -H "Content-Type: application/json" --data "$body" "$API"; then
    step "résultat publié"
  else
    step "publication du résultat en échec"
  fi
}

finish() {
  local code=$?
  if [ "$PUBLISHED" -eq 0 ]; then
    PUBLISHED=1
    if [ "$code" -ne 0 ]; then
      step "arrêt sur une erreur (code ${code}) : ${STATUS}"
    fi
    if command -v jq > /dev/null && command -v curl > /dev/null; then
      publish_result "${STATUS} $(date -u +%Y-%m-%dT%H:%MZ)"
    fi
  fi
  rm -f "$AUTH_HEADER"
  step "fin (${STATUS})"
}
trap finish EXIT

if [ "$SCW_SECRET_KEY" = "COLLER_ICI" ] || [ "$SCW_PROJECT_ID" = "COLLER_ICI" ]; then
  step "clé ou projet non renseignés : rien n'est lancé"
  PUBLISHED=1
  exit 1
fi

step "installation des outils de compilation"
apt-get update -q
apt-get install -y -q build-essential pkg-config libssl-dev git curl clang cmake jq ca-certificates

step "installation de Rust (rustup, profil minimal ; version figée par rust-toolchain.toml)"
if ! command -v rustup > /dev/null && [ ! -x "$HOME/.cargo/bin/rustup" ]; then
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs \
    | sh -s -- -y --profile minimal --default-toolchain stable
fi
# shellcheck disable=SC1091
. "$HOME/.cargo/env"
rustc --version

step "clonage de ${REPO} (branche ${BRANCH})"
rm -rf "$WORKDIR"
git clone --depth 1 --branch "$BRANCH" "$REPO" "$WORKDIR"
cd "$WORKDIR"
step "commit $(git rev-parse --short HEAD)"

step "compilation des essais"
STATUS="echec compilation"
cargo test -p lyxal_infra --all-features --test it --no-run

step "essais réels live_scaleway (zone ${ZONE})"
STATUS="echec essais"
RUN_LOG="$(mktemp)"
set +e
LYXAL_INFRA_LIVE_SECRET_KEY="$SCW_SECRET_KEY" \
LYXAL_INFRA_LIVE_PROJECT_ID="$SCW_PROJECT_ID" \
LYXAL_INFRA_LIVE_ZONE="$ZONE" \
  cargo test -p lyxal_infra --all-features --test it live_scaleway \
    -- --ignored --nocapture --test-threads=1 2>&1 | tee "$RUN_LOG"
TEST_CODE=${PIPESTATUS[0]}
set -e

if [ "$TEST_CODE" -eq 0 ] && grep -q "test result: ok" "$RUN_LOG"; then
  STATUS="ok"
else
  FAILED="$(grep -oE '^test [^ ]+ \.\.\. FAILED' "$RUN_LOG" | tail -n 1 | awk '{print $2}' || true)"
  STATUS="echec ${FAILED:-inconnu}"
fi
rm -f "$RUN_LOG"
step "essais terminés : ${STATUS}"
