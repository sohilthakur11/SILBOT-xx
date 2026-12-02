//! SILBOT programmable-matter simulator core.
//!
//! Two separate models live here:
//! * [`simulator`] — the original 3D gravity-driven cavity-filling demo
//!   (driven from JS through [`wasm::SilbotEngine`]). It does NOT implement CHLE.
//! * [`planar`] — the paper model of D'Angelo et al. (AAMAS 2020): planar
//!   triangular lattice, SILBOT particles, Algorithms LESC and CHLE
//!   (driven from JS through [`wasm::PlanarEngine`] and from the `silbot` CLI).

pub mod agent;
pub mod config;
pub mod lattice;
pub mod planar;
pub mod rng;
pub mod simulator;
pub mod structure;
pub mod wasm;

pub use simulator::Simulator;
