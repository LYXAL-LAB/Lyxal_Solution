# `lyxal_outbound` — client HTTP sortant commun

La seule façon, dans Lyxal OS, d'appeler un service extérieur en HTTP (décisions **L1** à **L7**
du plan [`crates/lyxal_connect/implementation_plan.md`](../lyxal_connect/implementation_plan.md),
PR 0). Bibliothèque Rust **sans base de données** : ni manifeste, ni table, ni fonction SurrealQL,
ni code d'erreur. Licence `MIT OR Apache-2.0`.

Utilisée par `lyxal_notification` (API d'e-mail et de SMS, messageries, adresses web, Web Push,
FCM, APNs), `lyxal_infra` (API Scaleway) et `lyxal_connect` (opérations des connecteurs,
autorisation, jetons, révocation).

## Place dans le noyau

```text
lyxal_crypto ──► lyxal_outbound ──► lyxal_infra, lyxal_notification, lyxal_connect
```

Dépendances : `lyxal_crypto` (TLS, RS256, SHA-256, `SecretString`) et des crates déjà dans
l'arbre (`reqwest` 0.12 sans fournisseur TLS propre, `tokio`, `tokio-util`, `base64`,
`form_urlencoded`, `rand_core`, `fastrand`, `serde_json`, `zeroize`). Ni `lyxal_secrets` ni
`lyxal_surreal` : les secrets sont remis par l'appelant en `SecretString`. Aucun paquet AGPL.

## Régimes de destination (décision L5)

| Régime | Qui choisit l'hôte | Contrôles |
| :--- | :--- | :--- |
| `Destination::Fixed(&FixedUrl)` | Le code (`FixedUrl::production`) | HTTPS, sans identifiants ; boucle locale en HTTP seulement par `FixedUrl::local` (essais) ; segments et paramètres ajoutés encodés, jamais l'hôte |
| `Destination::Declared { url, hosts }` | La définition d'un connecteur (`HostRule::Listed` : noms exacts et suffixes ; `AnyPublic` refusé) | Comme ci-dessous, sans la liste de l'installation |
| `Destination::UserChosen { url, hosts, allowed_hosts }` | Une personne ou un navigateur | HTTPS ; ni identifiants ni IP littérale ; hôte accepté par la règle du service (`Listed` ou `AnyPublic` dans la liste `allowed_hosts` de l'installation) ; nom **résolu à chaque appel**, **toutes** les adresses vérifiées par `forbidden_ip` (privées, boucle locale, lien local et métadonnées, partagées, multidiffusion, réservées, documentation, IPv4 portée par IPv6 : mappée, compatible, NAT64, 6to4, Teredo) ; connexion **à l'adresse vérifiée** (`resolve_to_addrs`), sans mandataire |

Pour tous : **aucune redirection suivie** (une redirection vers le même hôte, permise par une
définition, viendra avec `lyxal_connect`), `User-Agent` du module, délais de connexion et de
requête, réponse bornée (`max_response_bytes`, 4 Mio par défaut, 32 Mio au plus). Une réponse
compressée en `gzip` (certains services le font sans qu'on l'ait demandé ; aucun `Accept-Encoding`
n'est envoyé) est décodée dans la **même limite, comptée une fois décompressée**, CRC-32 et taille
vérifiés ; tout autre `Content-Encoding` et un flux abîmé sont refusés (`Failure::Unreadable`),
sauf hors `2xx` où le statut est rendu sans corps. Une adresse
n'apparaît jamais dans une erreur ni un journal ; `Debug` de `FixedUrl` et de `Destination` ne
montre que le schéma et l'hôte, ou le régime.

`OutboundClient::for_local_tests` (essais seulement) : noms résolus par une table
(`StaticResolver`), boucle locale permise en plus des adresses publiques, adresse `https://`
appelée en HTTP vers le faux service ; tous les autres contrôles restent appliqués.

## TLS

Toujours `lyxal_crypto::tls_client_config(WebPki)` (autorités figées de `webpki-roots`,
fournisseur `aws-lc-rs`) remis à `reqwest` par `use_preconfigured_tls` : aucune configuration TLS
n'est construite ici (§11.3 règle 10). ALPN selon `HttpSettings::version` : `Http1` (aucun ALPN,
HTTP/1.1), `Auto` (`h2`, `http/1.1`), `Http2Only` (`h2` et connaissance préalable : APNs).

## Réglages (`HttpSettings`)

| Champ | Défaut | Rôle |
| :--- | :--- | :--- |
| `connect_timeout` | 10 s | Délai de connexion |
| `request_timeout` | 30 s | Délai de la requête entière (et de la résolution d'un nom) |
| `max_response_bytes` | 4 Mio | Taille lue au plus, et taille décompressée (plafond 32 Mio) |
| `retry` | 3 essais, recul 1 s → 30 s, `Retry-After` ≤ 60 s | `RetryPolicy::NONE` : aucune reprise |
| `version` | `Http1` | Voir TLS |
| `system_proxy` | `false` | Adresses fixes de production par le mandataire du système ; jamais pour la boucle locale ni une destination vérifiée |

## Requête, réponse, reprises (décisions L6, L7)

`OutboundRequest::new(opération, méthode, destination)` puis `.auth(…)`, `.body(Body::json | form
| bytes)` (taille lue par `Body::len`, pour les mesures d'un module), `.header(…)`, `.effect(…)`, `.read(BodyRead::Strict | Lenient)`, `.classifier(fn)`,
`.limiter(&RateLimiter)`, `.cancellation(&CancellationToken)` ; `OutboundClient::send` rend la
réponse du dernier essai, **quel que soit son statut**, ou l'échec du dernier essai.

* **Lecture** (`GET`, `HEAD`, `OPTIONS` par défaut) : reprise sur `429`, `5xx` (ou toute réponse
  classée passagère par le `classifier` du service), nom introuvable, connexion impossible, délai,
  réponse interrompue.
* **Écriture** (autres méthodes) : reprise sur le seul `429` (refus certain avant exécution).
  Partie sans réponse (délai, coupure, réponse interrompue ou trop grande) ou reçue en `5xx` :
  `outcome_unknown`, **jamais rejouée**. Connexion impossible : rien n'est parti, issue certaine,
  rendue sans reprise (règle I17 de `lyxal_infra`).
* **Écriture idempotente** (`Effect::IdempotentWrite`) : la même clé (`Idempotency-Key`) est
  envoyée à chaque essai ; reprise comme une lecture.
* Attente d'un `429` : `Retry-After` (secondes ou date HTTP), à défaut l'en-tête propre au
  service remis par `.wait_header(&WaitHeader { name, unit })` (`WaitUnit::Seconds`,
  `Milliseconds`, `UnixSeconds`, `UnixMilliseconds`), borné par `max_retry_after` ; sinon recul
  exponentiel à gigue complète. Un `429` avec une attente met aussi le seau de débit en pause.
* **Débit** : `RateLimiter` (seau à jetons, rafale du double), un par compte, connexion,
  application ou fournisseur, gardé par l'appelant ; le débit d'un fournisseur pour toute
  l'installation est divisé par l'appelant entre les nœuds vivants.
* **Annulation** : vérifiée avant chaque envoi et pendant les attentes ; une lecture en cours est
  abandonnée ; une écriture partie est menée à son terme.
* **Mesures** : `OutboundClient::with_observer` reçoit chaque essai (réponse ou échec, durée).

`OutboundResponse` : `status`, `headers` (sans `Set-Cookie`), `body` (`None` en lecture tolérante
d'une réponse trop grande, interrompue ou illisible ; déjà décompressé), `retry_after`, `class` (`None` pour un `2xx`),
`outcome_unknown`, `attempts`. `Debug` ne montre ni en-têtes ni corps.

## Erreurs sans code (décision L4)

`OutboundError { failure, status, outcome_unknown, detail }` ; `failure` : `Forbidden`,
`Invalid`, `Credentials`, `Resolve`, `Connect`, `Timeout`, `Interrupted`, `TooLarge`,
`Unreadable` (classe `Permanent`), `Cancelled` ; `class()` rend l'`ErrorClass` (`Transient`, `RateLimited`, `Auth`, `Permanent`,
`Forbidden`, `Invalid`, `TooLarge`, `Cancelled`). `ErrorClass::of_status` classe un statut. Chaque
module traduit en ses codes : `NOTIFICATION_*` (`provider/mod.rs`), `INFRA_*`
(`provider/scaleway/mod.rs`), `CONNECT_*` (`lyxal_connect`, `src/client.rs` et `src/endpoints.rs`).

## Authentification sans état (§5.5 du plan)

| Mécanisme | API |
| :--- | :--- |
| Clé d'API en en-tête, en paramètre ou en champs du corps, formulaire ou objet JSON (ajoutés au premier niveau à chaque essai, jamais dans l'adresse ; corps d'une autre forme ou nom déjà pris : refusé avant l'envoi), Basic, Bearer | `Auth::ApiKeyHeader`, `ApiKeyQuery`, `BodyFields`, `Basic`, `Bearer` (appliquée au dernier moment, en-tête marqué sensible) |
| En-têtes composés (clé en plusieurs parties, PR A7 de `lyxal_connect`) | `Auth::Headers` : plusieurs en-têtes sensibles remplis par l'appelant |
| Signature AWS Signature Version 4 (PR A7) | `Auth::AwsSigV4` (`SigV4Credentials` : clé d'accès, clé secrète, jeton de session facultatif, région, service) ; `auth::sigv4::sign` appelé à **chaque essai** par `OutboundClient` (date et signature neuves) : requête canonique (chemin encodé deux fois, une fois pour `s3` ; paramètres triés), chaîne de clés HMAC-SHA256 par `lyxal_crypto::sign_external_hmac_sha256`, empreintes par `sha256_hex` ; en-têtes `x-amz-date`, `x-amz-security-token`, `x-amz-content-sha256` (`s3`), `authorization` (sensibles) ; adresse réécrite sous sa forme canonique avant l'envoi (envoyée = signée) ; corps entier signé |
| Signature HTTP de chaque requête (lot M3 de `lyxal_connect`) | `OutboundRequest::signature(HttpSignature)`, **en plus** de `Auth` (un jeton et une signature vont ensemble) ; `HttpSignature::rsa_sha256(clé, identifiant de clé, en-tête de l'identifiant de requête)` ; `auth::http_signature` signe à **chaque essai** dans `OutboundClient` : `Date` de l'essai, `Digest: SHA-256=<Base64>` des octets envoyés quand il y a un corps, identifiant de requête (UUID v4 par `OsRng`, le même pour les essais d'un envoi), `Signature: keyId, algorithm="rsa-sha256", headers, signature` sur `(request-target)` (méthode en minuscules, chemin et paramètres de l'adresse envoyée), `date`, `digest`, identifiant ; brouillon « HTTP Signatures », RSASSA-PKCS1-v1_5 SHA-256 par `lyxal_crypto::RsaSigningKey::sign_rs256` et `sha256` (aucune primitive propre) ; identifiant de clé hors ASCII visible refusé (`Credentials`) |
| Application GitHub (PR A7) | `auth::github_app::app_jwt` (JWS RS256 signé par `lyxal_crypto::RsaSigningKey::sign_rs256`, `iss` = identifiant de l'application, `iat` une minute dans le passé, `exp` neuf minutes après) puis `installation_token` (`POST` au point de jeton de l'installation, réponse `{ token, expires_at }` lue en `TokenResponse`, refus en `TokenError::Refused`) |
| Jeton de session (lot M1 de `lyxal_connect`) | `auth::session::login` (`SessionLogin` : corps JSON `SecretBytes`, formulaire, ou `GET` sans corps à valeurs en en-têtes, en-têtes sensibles, pointeurs JSON du jeton et de sa durée `expires_in` en secondes ou de son échéance `expires_at`, date RFC 3339 ou secondes Unix ; `POST` repris sur `429` seulement et jamais rejoué sur une issue inconnue, réponse bornée lue en `TokenResponse`, refus en `TokenError::Refused`, jeton absent en `InvalidResponse`) et `auth::session::logout` (`POST` ou `DELETE` avec le jeton appliqué par `Auth`) ; aucun état gardé |
| `client_credentials` | `auth::oauth2::client_credentials` (`ClientAuth::Basic` ou `Post`) ; paramètre `extra` : champs de formulaire **non secrets** qu'un fournisseur exige en plus (Fintecture : `app_id`, égal à l'identifiant du client ; lot CM3 de `lyxal_connect`), `TOKEN_PARAMS_MAX` (4) au plus, noms distincts acceptés par `token_param_name` (minuscules, chiffres, `_` ; jamais `grant_type`, `scope`, `client_id`, `client_secret`, `assertion` ni un autre champ d'une demande de jeton), sinon demande refusée avant tout envoi (`Failure::Invalid`) ; l'authentification du client est inchangée |
| Assertion JWT RS256 d'un compte de service (RFC 7523) | `jwt_bearer_assertion` (signée par `lyxal_crypto::RsaSigningKey::sign_rs256`) puis `jwt_bearer` ; jeton d'accès FCM de `lyxal_notification` |
| Code d'autorisation avec PKCE S256 (RFC 7636) | `Pkce::generate` (32 octets de `OsRng`, 43 caractères), `Pkce::challenge` (SHA-256 de `lyxal_crypto`, Base64url), `random_state` (256 bits), `authorization_url` (séparateur des portées de l'appelant : une espace, ou la virgule de Slack), `exchange_code` (champs `extra` non secrets, comme `client_credentials` : `expiring=1` de Shopify) ; `TokenResponse::extra` rend les autres champs de la réponse (compte extérieur), jetons retirés |
| En-têtes secrets d'une demande de jeton | `OAuthClient::headers` : en-têtes sensibles posés sur l'échange, le renouvellement, la révocation et `client_credentials` (jeton de bac à sable de Qonto), jamais `Accept`, `Authorization` ni `Content-Type` (`Failure::Invalid`) |
| Renouvellement, révocation (RFC 7009) | `refresh_token`, `revoke` ; `TokenError::is_invalid_grant` : `INVALID_GRANTS` (`invalid_grant` et ses équivalents documentés de GitHub, Slack et Zoho) ; un refus rendu dans un `200` (`error` sans jeton d'accès) est lu comme un refus |
| Jetons gardés en mémoire | `TokenCache` (clé et horloge de l'appelant, en-tête sensible) |
| Jeton compact JWS | `jws_compact` (signature remise par l'appelant : RS256 et ES256 de VAPID ici, ES256 d'APNs dans `lyxal_notification`) |
| VAPID, services Web Push (RFC 8030, 8292) | `auth::vapid` : `authorization` (en-tête `vapid t=…, k=…`, sensible ; `aud` : origine de l'adresse, `exp` : 12 h, `sub` : contact), `public_key`, `PUSH_SERVICES` (services connus de Google, Mozilla, Apple et Microsoft) ; employé par `lyxal_notification` et par le JMAP du courrier. Le corps chiffré vient de `lyxal_crypto::webpush_encrypt` |
| Adresse permise, avant de la ranger | `HostRule::check` : mêmes contrôles qu'à l'envoi, sans résolution ni requête ; l'erreur ne dit pas l'adresse |

**Destination des demandes de jeton.** `client_credentials`, `jwt_bearer`, `exchange_code`,
`refresh_token` et `revoke` prennent une `Destination`, comme toute requête, et passent par le
même chemin que `OutboundClient::send` : adresse fixe du code (`Destination::Fixed` : FCM,
Google, Microsoft), déclarée par un connecteur, ou **saisie par une personne**
(`Destination::UserChosen` : points de jeton et de révocation du connecteur HTTP générique de
`lyxal_connect`, avec le contrôle SSRF complet — résolution vérifiée et épinglée, réseaux internes
et adresses de métadonnées refusés, IP littérale refusée, HTTPS seulement, aucune redirection
suivie). `authorization_url` complète une `Url` quelconque : l'adresse d'autorisation n'est
jamais appelée par `lyxal_outbound` (le navigateur y est envoyé), son contrôle reste à l'appelant.

Les secrets restent en `SecretString` ; corps et en-têtes construits sont effacés à la
libération (`Zeroizing`) ; `Debug` de `Auth` (`Headers` et `AwsSigV4` compris), `HttpSignature`, `SigV4Credentials`, `TokenResponse`, `Pkce`, `OAuthClient`,
`OutboundResponse` masqué ; un refus du point de jeton ne rend que le code OAuth réduit
(`invalid_grant`), jamais sa description.

## Essais

`cargo test -p lyxal_outbound` : adresses interdites, règles d'hôte, contrôle des adresses dans
l'ordre, `FixedUrl`, débit et pause, recul et `Retry-After` (secondes et date), en-tête d'attente propre, `gzip` (membres, bombe, flux abîmés, encodage inconnu), en-têtes sensibles, JWS, PKCE
(vecteur RFC 7636 annexe B), lecture des jetons, signature SigV4 (vecteurs de la suite d'essais
d'AWS, `s3` et jeton de session, portée mal formée refusée), JWT et réponse d'une application
GitHub, jeton de session (pointeurs, durée, échéance, jeton absent), signature HTTP (vecteur `Digest` et chaîne signée du brouillon, cible et paramètres, identifiant de clé refusé, `Debug` masqué), horodatages (date HTTP) ; contre un faux serveur de la boucle locale :
authentifications, reprises en lecture, écriture et écriture idempotente, `outcome_unknown`,
délai, port fermé, réponses trop grandes, annulation, destinations choisies et déclarées
(épinglage, adresses privées, liste de l'installation), clients de production construits avec la
configuration TLS de `lyxal_crypto`, formulaires des subventions OAuth, demandes de jeton et de
révocation vers une adresse saisie (réseau interne, adresse de métadonnées, IP littérale et HTTP
refusés sans envoi, adresse jamais dans l'erreur ; adresse publique épinglée ; redirection du
point de jeton jamais suivie), signature HTTP de chaque essai vérifiée par la clé publique
(`RsaPublicKey::verify_rs256` : date et signature neuves à chaque essai, même identifiant de
requête).
