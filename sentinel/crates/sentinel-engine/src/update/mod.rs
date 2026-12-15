//! Signatur-Updates und externe Feeds.
//!
//! * [`crypto`] – Ed25519-Signaturen und die Liste vertrauenswürdiger Schlüssel
//! * [`manifest`] – das signierte Manifest eines Pakets
//! * [`source`] – Update-Quellen (Ordner, HTTPS) mit Größen- und Prüfsummenkontrolle
//! * [`store`] – Ablage im Datenordner (aktiv, vorherig, Staging) mit atomarem Austausch
//! * [`updater`] – Prüfen, Herunterladen, Testen und Installieren eines Pakets
//! * [`pack`] – Veröffentlichen: Pakete bauen, signieren und prüfen
//! * [`feeds`] – externe, nicht signierte Hash-Feeds (z. B. MalwareBazaar)
//! * [`refresh`] – beides zusammen aktualisieren (CLI, GUI, Hintergrunddienst)
pub mod crypto;
pub mod error;
pub mod feeds;
pub mod manifest;
pub mod pack;
pub mod refresh;
pub mod source;
pub mod store;
pub mod updater;

#[cfg(test)]
mod tests;

pub use error::{UpdateError, UpdateResult};
pub use refresh::{RefreshOptions, RefreshReport, next_due, refresh_all};
pub use updater::{UpdateEvent, UpdateOptions, UpdateOutcome, UpdateStatus};
