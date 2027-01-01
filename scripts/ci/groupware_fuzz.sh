#!/usr/bin/env bash
# Campagne de fuzzing d'un crate de formats du courrier et des agendas : toutes ses cibles, quatre à
# la fois. Outillage épinglé, installé s'il manque. Graines : fichiers d'essai du crate, en lecture.
# Usage : scripts/ci/groupware_fuzz.sh <lyxal_dav|lyxal_jmap|lyxal_mail_proto> [secondes par cible, défaut 30]
set -euo pipefail

# Outillage épinglé (mêmes versions que scripts/ci/crypto_fuzz.sh).
NIGHTLY="nightly-2026-10-20"
CARGO_FUZZ_VERSION="0.13.2"

case "${1:-}" in
    lyxal_dav | lyxal_jmap | lyxal_mail_proto) ;;
    *)
        echo "Usage : $0 <lyxal_dav|lyxal_jmap|lyxal_mail_proto> [secondes par cible]" >&2
        exit 2
        ;;
esac
SECONDS_PER_TARGET="${2:-30}"
cd "$(dirname "$0")/../../crates/$1"

rustup toolchain list | grep -q "^${NIGHTLY}" || rustup toolchain install "${NIGHTLY}" --profile minimal
if [ "$(cargo fuzz --version 2>/dev/null || true)" != "cargo-fuzz ${CARGO_FUZZ_VERSION}" ]; then
    cargo install cargo-fuzz --version "${CARGO_FUZZ_VERSION}" --locked --force
fi

export CARGO_TARGET_DIR="$PWD/fuzz/target"
cargo "+${NIGHTLY}" fuzz build

SEEDS=""
for folder in tests/fixtures tests/corpus; do
    [ -d "$folder" ] && SEEDS="$SEEDS $folder"
done
LOGS="fuzz/target/campaigns"
rm -rf "$LOGS"
mkdir -p "$LOGS"
export SEEDS LOGS SECONDS_PER_TARGET

# Une entrée de plus de 5 secondes est un échec, comme un arrêt du programme.
campaign() {
    local target="$1" dictionary=()
    case "$target" in
        ical_* | recur_* | tz_* | js*) [ -f fuzz/ical.dict ] && dictionary=(-dict=fuzz/ical.dict) ;;
        jmap_*) dictionary=(-dict=fuzz/jmap.dict) ;;
    esac
    mkdir -p "fuzz/corpus/$target" "fuzz/artifacts/$target"
    # shellcheck disable=SC2086 # les dossiers de graines sont une liste
    if "fuzz/target/x86_64-unknown-linux-gnu/release/$target" "fuzz/corpus/$target" $SEEDS \
        "-max_total_time=$SECONDS_PER_TARGET" -timeout=5 -rss_limit_mb=2048 -max_len=65536 \
        -print_final_stats=1 "-artifact_prefix=fuzz/artifacts/$target/" "${dictionary[@]}" \
        >"$LOGS/$target.log" 2>&1; then
        echo "$target : aucun défaut, $(sed -n 's/^stat::number_of_executed_units: *//p' "$LOGS/$target.log") essais"
    else
        echo "::error::$target : défaut trouvé"
        tail -n 40 "$LOGS/$target.log"
        return 1
    fi
}
export -f campaign
cargo "+${NIGHTLY}" fuzz list | xargs -P 4 -I{} bash -c 'campaign "$1"' _ {}
