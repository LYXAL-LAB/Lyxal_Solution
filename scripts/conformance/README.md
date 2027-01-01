# Conformité face à des logiciels extérieurs

Chaque script lance l'hôte `lyxal-groupware` complet sur une base neuve, puis un logiciel écrit par
d'autres contre lui. Ces outils sont téléchargés dans un dossier de travail (`.sources/`, ignoré par
Git), jamais liés à notre code, recopiés ni distribués avec lui. Tous hors CI : ils ont besoin du
réseau pour être préparés (entrée en CI au lot 21 du programme courrier).

| Script | Outils et versions | Bilan |
| :--- | :--- | :--- |
| `imaptest.sh` | `imaptest` de Dovecot, commits figés dans le script | [`lyxal_mail`](../../crates/lyxal_mail/README.md) |
| `pop3.sh` | `poplib` de Python, `fetchmail` du système | [`lyxal_mail`](../../crates/lyxal_mail/README.md) |
| `managesieve.sh` | `sievelib` 1.6.0, `sieve-connect` du système | [`lyxal_mail`](../../crates/lyxal_mail/README.md) |
| `caldav.sh` | `caldav-server-tester` 1.8.0, `caldav` 3.7.0, `vobject` 0.9.13 | [`lyxal_calendar`](../../crates/lyxal_calendar/README.md) |
| `jmap.sh` | ci-dessous | [`lyxal_mail`](../../crates/lyxal_mail/README.md), « Lot 12 » |

## JMAP

`jmap.sh` joue deux suites publiques. Serveur et suites tournent dans un espace de noms sans réseau
extérieur, sur des comptes d'essai qui disparaissent avec le serveur : aucun compte à créer, aucun
secret donné, rien ne sort.

| Outil | Version figée | Licence |
| :--- | :--- | :--- |
| `fastmail/JMAP-TestSuite` (Perl) | commit `52161b5` | MIT-0 |
| `jmapio/jmap-test-suite` (Node) | commit `0f2c117` | aucune publiée : lancée, jamais recopiée |
| `App-cpanminus` | 1.7048, empreinte SHA-256 dans le script | Perl |
| `JMAP::Tester` | 0.113 ; ses dépendances et celles de la suite suivent CPAN | Perl |
| `typescript`, `@types/node` | 5.9.3, 22.19.9, sans script d'installation | Apache-2.0, MIT |

`jmap.sh run <commande…>` lance un autre logiciel face au même serveur : `JMAP_URL` donne son adresse,
`JMAP_CA` son autorité d'essai, et chaque connexion au port local `JMAP_ACCOUNTS` rend un compte neuf
(une ligne JSON : `username`, `password`, `accountId`). Logiciels examinés au sous-lot 12j :

| Logiciel | Version | Licence | Essai |
| :--- | :--- | :--- | :--- |
| `aerc` | commit `e1e2c42` | MIT | lancé dans un terminal simulé |
| `meli` | commit `04c9ce5` | GPL-3.0 | lancé dans un terminal simulé |
| `jmapc` | commit `e1b65ab` | GPL-3.0 | lancé |
| `jmap-client` (Stalwart) | commit `54f0fce` | Apache-2.0 ou MIT | lancé |
| Bulwark | commit `9b731bb` | AGPL-3.0 | code lu, requêtes rejouées |
| Twake Mail (`tmail-flutter`) | commit `809e997` | AGPL-3.0 | code lu, requêtes rejouées |

Leurs suites de requêtes sont rejouées en CI par
`apps/lyxal-groupware/tests/it/jmap_software.rs`, sans ces logiciels.
