//! Seau à jetons en mémoire (décision L7) : `rate` requêtes par seconde, rafale du double. Un
//! seau par compte, connexion, application ou fournisseur, gardé par l'appelant. Le débit permis
//! par un fournisseur pour toute l'installation est divisé par l'appelant entre les nœuds
//! vivants. Un `429` reçu avec `Retry-After` met le seau en pause pour cette durée (bornée).

use std::time::{Duration, Instant};
use tokio::sync::Mutex;

/// Seau à jetons.
pub struct RateLimiter {
    state: Mutex<Bucket>,
}

impl std::fmt::Debug for RateLimiter {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RateLimiter").finish_non_exhaustive()
    }
}

struct Bucket {
    rate: f64,
    tokens: f64,
    last: Instant,
    paused_until: Option<Instant>,
}

impl RateLimiter {
    /// Seau de `rate` requêtes par seconde (1 au moins), plein (rafale du double).
    pub fn new(rate: u32) -> Self {
        let rate = f64::from(rate.max(1));
        Self {
            state: Mutex::new(Bucket {
                rate,
                tokens: rate * 2.0,
                last: Instant::now(),
                paused_until: None,
            }),
        }
    }

    /// Débit changé (réglage relu par l'appelant) ; sans effet si le seau est occupé.
    pub fn set_rate(&self, rate: u32) {
        if let Ok(mut bucket) = self.state.try_lock() {
            bucket.rate = f64::from(rate.max(1));
            bucket.tokens = bucket.tokens.min(bucket.rate * 2.0);
        }
    }

    /// Aucun jeton servi pendant `wait` (débit dépassé chez le fournisseur).
    pub async fn pause(&self, wait: Duration) {
        let mut bucket = self.state.lock().await;
        let until = Instant::now() + wait;
        if bucket.paused_until.is_none_or(|current| current < until) {
            bucket.paused_until = Some(until);
        }
    }

    /// Attend un jeton.
    pub async fn acquire(&self) {
        loop {
            let wait = {
                let mut bucket = self.state.lock().await;
                let now = Instant::now();
                match bucket.paused_until {
                    Some(until) if until > now => Some(until - now),
                    _ => {
                        bucket.paused_until = None;
                        let elapsed = now.duration_since(bucket.last).as_secs_f64();
                        bucket.tokens =
                            (bucket.tokens + elapsed * bucket.rate).min(bucket.rate * 2.0);
                        bucket.last = now;
                        if bucket.tokens >= 1.0 {
                            bucket.tokens -= 1.0;
                            None
                        } else {
                            Some(Duration::from_secs_f64((1.0 - bucket.tokens) / bucket.rate))
                        }
                    }
                }
            };
            match wait {
                None => return,
                Some(wait) => tokio::time::sleep(wait).await,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn the_bucket_allows_a_burst_then_spaces_requests() {
        let limiter = RateLimiter::new(50);
        let started = Instant::now();
        // Rafale du double (100), puis 25 jetons à 50 par seconde : 0,5 s environ
        for _ in 0..125 {
            limiter.acquire().await;
        }
        let elapsed = started.elapsed();
        assert!(elapsed >= Duration::from_millis(400), "{elapsed:?}");
        assert!(elapsed < Duration::from_secs(3), "{elapsed:?}");
    }

    #[tokio::test]
    async fn a_pause_holds_every_token() {
        let limiter = RateLimiter::new(1000);
        limiter.pause(Duration::from_millis(200)).await;
        let started = Instant::now();
        limiter.acquire().await;
        assert!(started.elapsed() >= Duration::from_millis(150));
    }
}
