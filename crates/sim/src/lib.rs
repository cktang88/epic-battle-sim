//! battlesim — high-fidelity aggregate land battle simulation (antiquity–1815).
//!
//! Atoms are *elements* (company/battalion/squadron/battery-sized blocks drawn
//! as rectangles). Above them is a command tree of named historical leaders.
//! See docs/ARCHITECTURE.md.

pub mod combat;
pub mod command;
pub mod data;
pub mod dots;
pub mod env;
pub mod geom;
pub mod morale;
pub mod movement;
pub mod physio;
pub mod rng;
pub mod scenario;
pub mod sim;
pub mod spatial;
pub mod tactics;
pub mod terrain;
pub mod tuning;
pub mod world;

pub use sim::{CheckResult, RunSummary, RENDER_STRIDE};
pub use world::World;
