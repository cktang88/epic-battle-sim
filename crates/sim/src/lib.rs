//! battlesim — high-fidelity aggregate land battle simulation (antiquity–1815).
//!
//! Atoms are *elements* (company/battalion/squadron/battery-sized blocks drawn
//! as rectangles). Above them is a command tree of named historical leaders.
//! See docs/ARCHITECTURE.md.

pub mod prof;
pub mod combat;
pub mod command;
pub mod data;
pub mod dots;
pub mod env;
pub mod fidelity;
pub mod firegeo;
pub mod fmath;
pub mod geom;
pub mod graze;
pub mod lattice;
pub mod morale;
pub mod movement;
pub mod path;
pub mod phys;
pub mod physio;
pub mod relation;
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

/// Debug switches read from the environment once (reading env vars in the inner loops cost ~7% of run time).
pub fn dbg_env(name: &'static str) -> Option<&'static str> {
    use std::collections::HashMap;
    use std::sync::OnceLock;
    // (None when no debug switch is set at all: the usual case, and then no hashing per call --
    // several of these sit in per-neighbour loops)
    static CACHE: OnceLock<Option<HashMap<&'static str, Option<String>>>> = OnceLock::new();
    let m = CACHE.get_or_init(|| {
        let m: HashMap<&'static str, Option<String>> = ["BSIM_DEBUG_FIRE", "BSIM_DEBUG_CHARGE", "BSIM_DEBUG_MELEE", "BSIM_DEBUG_SURRENDER", "BSIM_DEBUG_EL", "BSIM_DEBUG_CONTACT", "BSIM_DEBUG_MOR", "BSIM_DEBUG_COLLAPSE", "BSIM_DEBUG_LETH", "BSIM_DEBUG_LEADER", "BSIM_DEBUG_ARMY", "BSIM_DEBUG_RESERVE", "BSIM_DEBUG_COVER", "BSIM_DEBUG_PRESS", "BSIM_DEBUG_CAS", "BSIM_DEBUG_MV", "BSIM_DEBUG_NEAR", "BSIM_DEBUG_FACE", "BSIM_DEBUG_COF", "BSIM_DEBUG_CAVDEC", "BSIM_DEBUG_RECALL", "BSIM_DEBUG_GIVE", "BSIM_DEBUG_OCC", "BSIM_DEBUG_MTERMS", "BSIM_DEBUG_COHROUT", "BSIM_DEBUG_LULL", "BSIM_DEBUG_ROUTLOSS", "BSIM_DEBUG_AXISKEEP", "BSIM_DEBUG_ROUTPASS", "BSIM_DEBUG_IDLE", "BSIM_DEBUG_JIT", "BSIM_DEBUG_DIMS", "BSIM_DEBUG_LAP"]
            .iter()
            .map(|k| (*k, std::env::var(k).ok()))
            .collect();
        if m.values().any(|v| v.is_some()) { Some(m) } else { None }
    });
    m.as_ref()?.get(name).and_then(|v| v.as_deref())
}
