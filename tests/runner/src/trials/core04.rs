//! The trials of Convention 0.4 on the core space, 33 to 44: their files under `tests/trials/`
//! fix their criteria before any run. Each is implemented here exactly as its file says, once
//! the coordinator has committed it; until then this family holds none. Their fixture is
//! `build_core` (or `build_empty` for a setup), their reply checks are `reply_checks` (trial
//! 40), and their control arm is `<id>-control` (trial 41), which the registry gives.

use super::*;

pub fn trials() -> Vec<Trial> {
    vec![]
}
