#!/usr/bin/env bash
# Rejoue en local toutes les vérifications de la CI, dans le même ordre.
# --fuzz : ajoute la campagne courte de fuzzing de lyxal_crypto (workflow crypto-fuzz.yml),
# qui installe au besoin Rust nightly et cargo-fuzz épinglés.
set -euo pipefail

FUZZ=0
for arg in "$@"; do
    case "${arg}" in
        --fuzz) FUZZ=1 ;;
        *) echo "option inconnue : ${arg}" >&2; exit 2 ;;
    esac
done

cd "$(dirname "$0")/../.."
step() { printf '\n========== %s ==========\n' "$1"; }

step "Formatage";            cargo fmt --all -- --check
step "Clippy";               scripts/ci/clippy.sh
step "Licences des dépendances"; scripts/ci/install_cargo_deny.sh; cargo deny check licenses
step "Isolement des paquets AGPL"; python3 -I scripts/ci/check_agpl_isolation.py
step "Test du tri des sources"; python3 -I scripts/sources/tests/test_strip_sel.py
step "SurrealQL";            scripts/ci/validate_surql.sh
step "Auto-test du banc lyxal_core"; python3 -I scripts/ci/test_lyxal_core_selftest.py
step "Bibliothèque lyxal_core"; python3 -I scripts/ci/test_lyxal_core.py
step "Tests SurrealQL des modules"; python3 -I scripts/ci/test_lyxal_modules.py
step "Cryptographie";        scripts/ci/crypto_checks.sh
step "Générateur de connecteurs"; for essai in generate graphql discovery stone coverage spec_watch; do python3 -I "scripts/connect/tests/test_$essai.py"; done
step "Fichiers de connecteurs"; python3 -I scripts/ci/check_connectors.py
step "Tests";                scripts/ci/test_all.sh
if [ "${FUZZ}" = 1 ]; then
    step "Fuzzing de lyxal_crypto"; scripts/ci/crypto_fuzz.sh 60
fi

printf '\nToutes les vérifications sont passées.\n'
