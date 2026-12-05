//! Fichiers de la chaîne de génération (plan §6, PR G1) rangés dans le répertoire d'un connecteur
//! sans faire partie du paquet : réglages du générateur (`generate.toml`) et rapport de couverture
//! (`coverage.md`), écrits et lus par `scripts/connect/generate.py` et la CI. Ni la liasse
//! embarquée (`build.rs`, qui inclut ce fichier), ni le binaire de contrôle
//! (`lyxal-connect-check`), ni l'empreinte ne les comptent ; une publication à chaud qui les
//! envoie est refusée par la disposition des fichiers (`layout`).

/// Noms des fichiers de génération, à la racine du répertoire d'un connecteur.
pub const GENERATION_FILES: &[&str] = &["generate.toml", "coverage.md"];
