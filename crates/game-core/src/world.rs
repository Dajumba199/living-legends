//! World identity and generation parameters. Regions, locations, factions and
//! history are future systems; MVP persists the seed plus a stable generation
//! revision so the world can be regenerated deterministically.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct World {
    pub name: String,
    pub seed: u64,
    pub generation_version: u32,
}

impl World {
    pub fn new(name: impl Into<String>, seed: u64) -> Self {
        Self {
            name: name.into(),
            seed,
            generation_version: 1,
        }
    }
}
