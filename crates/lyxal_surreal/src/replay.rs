//! Rejeu d'un appel après un conflit de transaction de SurrealDB (contrôle de concurrence
//! optimiste). La boucle existe ici seulement : les stores des modules choisissent le nombre de
//! rejeux ([`ConflictReplay::new`]) et passent par [`ConflictReplay::run`] ou par
//! [`LyxalSurrealCall::call_fn_replayed`](crate::LyxalSurrealCall::call_fn_replayed).

use std::future::Future;
use std::time::Duration;

use crate::error::LyxalSurrealError;

/// Plafond de l'attente entre deux essais, en millisecondes.
const MAX_PAUSE_MS: u64 = 200;

/// Politique de rejeu après un conflit de transaction transitoire
/// ([`LyxalSurrealError::is_transient_conflict`]).
///
/// La transaction en conflit n'a rien validé (ni ligne, ni journal, ni événement) : la rejouer
/// telle quelle est sûr, et le nouvel essai relit l'état écrit par l'autre transaction. Seul le
/// conflit est rejoué ; toute autre erreur est rendue telle quelle dès le premier essai, et le
/// conflit qui dure est rendu après `max_replays` rejeux (`max_replays + 1` essais en tout).
///
/// Entre deux essais, attente croissante (plafond de 10, 20, 40, 80, 160 puis 200 ms) tirée au
/// hasard entre la moitié du plafond et le plafond : deux transactions en conflit ne se rejouent
/// pas au même instant. Le hasard vient de `fastrand` : il ne sert qu'à étaler les essais, ce
/// n'est pas une donnée cryptographique.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConflictReplay {
    max_replays: u32,
}

impl ConflictReplay {
    /// Politique de `max_replays` rejeux au plus après le premier essai.
    pub const fn new(max_replays: u32) -> Self {
        Self { max_replays }
    }

    /// Nombre de rejeux au plus après le premier essai.
    pub const fn max_replays(&self) -> u32 {
        self.max_replays
    }

    /// Exécute `attempt`, rejoué après un conflit de transaction transitoire selon la politique.
    /// `attempt` construit un nouvel essai à chaque appel (requête refaite, paramètres recopiés).
    pub async fn run<T, F, Fut>(&self, mut attempt: F) -> Result<T, LyxalSurrealError>
    where
        F: FnMut() -> Fut,
        Fut: Future<Output = Result<T, LyxalSurrealError>>,
    {
        let mut replays = 0;
        loop {
            match attempt().await {
                Err(error) if error.is_transient_conflict() && replays < self.max_replays => {
                    replays += 1;
                    tokio::time::sleep(pause(replays)).await;
                }
                other => return other,
            }
        }
    }
}

/// Attente avant le rejeu numéro `replay` (à partir de 1) : tirée entre la moitié du plafond et
/// le plafond, plafond doublé à chaque rejeu depuis 10 ms et borné à 200 ms.
fn pause(replay: u32) -> Duration {
    let ceiling = (5u64 << replay.min(6)).min(MAX_PAUSE_MS);
    Duration::from_millis(fastrand::u64(ceiling / 2..=ceiling))
}

#[cfg(test)]
mod tests {
    use super::{pause, ConflictReplay};
    use crate::LyxalSurrealError;
    use std::sync::atomic::{AtomicU32, Ordering};
    use std::time::Duration;

    /// Erreur dont le texte est celui d'un conflit de SurrealDB (`is_transient_conflict`).
    fn conflict() -> LyxalSurrealError {
        LyxalSurrealError::InvalidFunctionName {
            function: "Transaction conflict: Resource busy".into(),
        }
    }

    #[tokio::test(start_paused = true)]
    async fn a_conflict_is_replayed_until_success() {
        let attempts = AtomicU32::new(0);
        let result = ConflictReplay::new(8)
            .run(|| async {
                if attempts.fetch_add(1, Ordering::SeqCst) < 3 {
                    Err(conflict())
                } else {
                    Ok(7)
                }
            })
            .await;
        assert_eq!(result.expect("rejoué"), 7);
        assert_eq!(attempts.load(Ordering::SeqCst), 4);
    }

    #[tokio::test(start_paused = true)]
    async fn a_lasting_conflict_is_returned_after_the_replays() {
        for max_replays in [0, 8, 12] {
            let attempts = AtomicU32::new(0);
            let result: Result<(), _> = ConflictReplay::new(max_replays)
                .run(|| async {
                    attempts.fetch_add(1, Ordering::SeqCst);
                    Err(conflict())
                })
                .await;
            assert!(result.expect_err("conflit rendu").is_transient_conflict());
            assert_eq!(attempts.load(Ordering::SeqCst), max_replays + 1);
        }
    }

    #[tokio::test(start_paused = true)]
    async fn another_error_is_never_replayed() {
        let attempts = AtomicU32::new(0);
        let result: Result<(), _> = ConflictReplay::new(8)
            .run(|| async {
                attempts.fetch_add(1, Ordering::SeqCst);
                Err(LyxalSurrealError::InvalidFunctionName {
                    function: "module_inconnue".into(),
                })
            })
            .await;
        assert!(matches!(
            result.expect_err("erreur rendue"),
            LyxalSurrealError::InvalidFunctionName { .. }
        ));
        assert_eq!(attempts.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn the_pause_grows_from_10_to_200_ms() {
        for (replay, ceiling) in [(1, 10), (2, 20), (3, 40), (4, 80), (5, 160), (6, 200)] {
            for _ in 0..50 {
                let drawn = pause(replay);
                assert!(drawn >= Duration::from_millis(ceiling / 2), "{replay}");
                assert!(drawn <= Duration::from_millis(ceiling), "{replay}");
            }
        }
        for replay in [7, 12, 63, 64, u32::MAX] {
            assert!(pause(replay) <= Duration::from_millis(200), "{replay}");
        }
    }
}
