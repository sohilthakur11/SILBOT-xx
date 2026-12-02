//! Paper-model mode: the SILBOT model of D'Angelo, D'Emidio, Das, Navarra and
//! Prencipe (AAMAS 2020) on the planar triangular lattice, with Algorithm 1
//! (LESC) and Algorithm 2 (CHLE).
//!
//! This is a separate model from the 3D gravity-driven cavity demo in
//! `crate::simulator`; the 3D demo does NOT implement CHLE.

pub mod json;
pub mod lattice;
pub mod oracle;
pub mod rules;
pub mod sim;
pub mod spec;
pub mod view;

#[cfg(test)]
mod tests;

pub use rules::{Algo, ContractRule};
pub use oracle::Walls;
pub use sim::{Finish, Options, PlanarSim, RoundStat, Sched, Status};
