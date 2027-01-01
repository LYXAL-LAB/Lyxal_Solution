#!/usr/bin/env bash
# Lance tous les tests du workspace, y compris ceux qui exigent un vrai serveur SurrealDB 3.3.4.
#
# Démarre deux serveurs en mémoire, avec des identifiants générés pour cette exécution :
#   - serveur de recette sur 127.0.0.1:8001 (tests « serveur réel » de lyxal_pipeline_ingestion) ;
#   - serveur ws:// pour les tests de connexion distante de lyxal_surreal et lyxal_auth, et
#     les essais de deux hôtes sur une même base de lyxal_runtime et de lyxal-groupware.
#
# Argument facultatif, pour que la CI partage la suite entre deux travaux parallèles :
#   connecteurs : lyxal_connect seul (près de la moitié du temps total) ; reste : tout le reste.
# Sans argument : tout.
set -euo pipefail

PART="${1:-tout}"
case "${PART}" in
    tout) SELECTION=(--workspace) ;;
    connecteurs) SELECTION=(-p lyxal_connect) ;;
    reste) SELECTION=(--workspace --exclude lyxal_connect) ;;
    *) echo "Usage : $0 [connecteurs|reste]" >&2; exit 2 ;;
esac

cd "$(dirname "$0")/../.."
SURREAL="${LYXAL_SURREAL_BIN:-$(command -v surreal)}"
export LYXAL_SURREAL_BIN="${SURREAL}"

# Préfixe « ci » : un secret tiré au hasard peut commencer par « - » et serait alors lu par
# `surreal start` comme une option (même règle que scripts/ci/test_lyxal_core.py).
random_secret() { python3 -I -c 'import secrets; print("ci" + secrets.token_urlsafe(24))'; }

STAGING_PORT=8001
WS_PORT="${LYXAL_TEST_WS_PORT:-8765}"
export LYXAL_STAGING_USER="stg_$(random_secret | tr -dc 'a-z0-9' | head -c 8)"
export LYXAL_STAGING_PASS="$(random_secret)"
export LYXAL_SURREAL_USER="root"
export LYXAL_SURREAL_PASS="$(random_secret)"
export LYXAL_SURREAL_WS_URL="ws://127.0.0.1:${WS_PORT}"
# Réglage de production (apps/*/docs/PRODUCTION-CHECKLIST.md)
export SURREAL_WEBSOCKET_RESPONSE_CHANNEL_SIZE=15000

pids=()
cleanup() { for pid in "${pids[@]}"; do kill "${pid}" 2>/dev/null || true; done; }
trap cleanup EXIT

start_server() { # port utilisateur mot_de_passe
    # Jusqu'à trois essais, comme le banc SurrealQL (scripts/ci/test_lyxal_core.py) : un serveur
    # qui ne répond pas dans le délai est arrêté et relancé. Sa sortie d'erreur est gardée et
    # affichée en cas d'échec, au lieu d'être perdue.
    local log
    log="$(mktemp)"
    for attempt in 1 2 3; do
        "${SURREAL}" start --log error --user "$2" --pass "$3" --bind "127.0.0.1:$1" memory >/dev/null 2>"${log}" &
        local pid=$!
        # Échéance en secondes, pas en tentatives : chaque appel à `surreal` passe par le lanceur de l'installateur.
        local deadline=$((SECONDS + 30))
        while (( SECONDS < deadline )) && kill -0 "${pid}" 2>/dev/null; do
            if "${SURREAL}" is-ready --endpoint "http://127.0.0.1:$1" >/dev/null 2>&1; then
                pids+=("${pid}")
                rm -f "${log}"
                return 0
            fi
            sleep 0.2
        done
        kill "${pid}" 2>/dev/null || true
        wait "${pid}" 2>/dev/null || true
        echo "Le serveur SurrealDB du port $1 n'a pas démarré (essai ${attempt}/3) :" >&2
        cat "${log}" >&2
    done
    rm -f "${log}"
    echo "Le serveur SurrealDB du port $1 n'a pas démarré en trois essais." >&2
    return 1
}

# lyxal_connect n'emploie aucun des deux serveurs et n'a pas de test ignoré à lancer.
if [ "${PART}" = "connecteurs" ]; then
    cargo test "${SELECTION[@]}" --no-fail-fast
    exit 0
fi

start_server "${STAGING_PORT}" "${LYXAL_STAGING_USER}" "${LYXAL_STAGING_PASS}"
start_server "${WS_PORT}" "${LYXAL_SURREAL_USER}" "${LYXAL_SURREAL_PASS}"

cargo test "${SELECTION[@]}" --no-fail-fast

# Tests ignorés par défaut parce qu'ils exigent un serveur ou sont longs, désignés par leur nom exact.
# Même sélection de paquets que ci-dessus : pas de recompilation de SurrealDB avec d'autres fonctionnalités.
# (Les tests ignorés de lyxal_crypto sont des sous-processus lancés par d'autres tests : ils ne sont pas visés.)
cargo test "${SELECTION[@]}" -- --ignored --exact \
    call_tests::test_remote_ws_root_signin_and_call_fn \
    access::real_server_refuses_a_revoked_token_on_an_open_connection \
    two_hosts_shared_database_tests::two_hosts_lifecycle_with_events_on_a_remote_server \
    two_hosts::groupware_beside_lyxal_server_on_a_remote_server \
    jmap::the_largest_batch_keeps_the_live_query
