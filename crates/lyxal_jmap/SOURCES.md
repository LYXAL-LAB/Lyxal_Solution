# `lyxal_jmap` — provenance des sources

Registre exigé par les décisions F4 et P2 du programme courrier, agendas et contacts : tout élément
porté d'un projet extérieur est inscrit ici, dans le même changement que le code. Sources figées et
tri du code propriétaire de Stalwart : [`crates/lyxal_mail/SOURCES.md`](../lyxal_mail/SOURCES.md).

| Élément | Projet | Commit | Licence | Chemin d'origine | Nature |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `src/memory.rs` (`MemoryBudget`, `MemoryReservation`, `ReservationScope`) | Stalwart | `3adead9` | `AGPL-3.0-only OR LicenseRef-SEL`, option AGPL retenue | `crates/common/src/network/memory.rs` | porté (plafond global porté par le budget ; somme réservée jamais au-delà du budget ; seuil souple non repris) |

**Tout le reste est écrit pour Lyxal OS** d'après les RFC 8620, 8887, 9749 et 6901. Aucun fichier de
Stalwart `jmap-proto` n'a été ouvert ni porté, les fichiers `LicenseRef-SEL` pas davantage, et la
bibliothèque `jmap-tools` de Stalwart n'est pas reprise. Les essais rejouent les exemples de ces RFC.
