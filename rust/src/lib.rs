//! Olm from vodozemac, the Matrix.org Foundation's audited Rust implementation,
//! bound for Flutter (Dart), Swift and the web (WebAssembly).
//!
//! [`olm`] is the whole API. Every call passes through to vodozemac; this crate
//! holds no cryptography of its own. The other modules only carry that API
//! across a language boundary, each behind its own feature.

pub mod olm;

#[cfg(feature = "dart")]
mod frb_generated;

#[cfg(feature = "swift")]
pub mod swift;

#[cfg(feature = "wasm")]
pub mod wasm;
