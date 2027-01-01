use super::mod_weights::{ModWeights, WeighJob, Weighed, slot_item_text};
use crate::build::ResistPenalty;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::collections::hash_map::DefaultHasher;
use std::fs;
use std::hash::{Hash, Hasher};
use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard, PoisonError};

const FORMAT: u8 = 6;

/// One set of weights per slot, saved to a file; a new build or target overwrites that slot's set.
#[derive(Debug)]
pub struct WeightCache {
    path: PathBuf,
    slots: Mutex<HashMap<String, Saved>>,
}

#[derive(Debug, Serialize, Deserialize)]
struct Saved {
    key: u64,
    weights: ModWeights,
}

impl WeightCache {
    /// A missing or unreadable file starts empty.
    pub fn load(path: PathBuf) -> Self {
        let slots = fs::read_to_string(&path)
            .ok()
            .and_then(|json| serde_json::from_str(&json).ok())
            .unwrap_or_default();
        Self {
            path,
            slots: Mutex::new(slots),
        }
    }

    /// Weighs only when the slot's key changed; never holds the lock while weighing or writing, never keeps empty or partial weights.
    pub fn get_or_weigh(&self, job: &WeighJob<'_>, weigh: impl FnOnce() -> Weighed) -> ModWeights {
        let key = key_of(job);
        if let Some(saved) = self.lock().get(job.slot).filter(|saved| saved.key == key) {
            return saved.weights.clone();
        }
        match weigh() {
            Weighed::Complete(weights) => {
                if !weights.is_empty() {
                    self.save(job.slot, key, &weights);
                }
                weights
            }
            Weighed::Partial(weights) => weights,
        }
    }

    /// A failed write only costs one more weighing after a restart.
    fn save(&self, slot: &str, key: u64, weights: &ModWeights) {
        let json = {
            let mut slots = self.lock();
            let weights = weights.clone();
            slots.insert(slot.to_owned(), Saved { key, weights });
            serde_json::to_string(&*slots)
        };
        if let (Ok(json), Some(folder)) = (json, self.path.parent()) {
            let _ = fs::create_dir_all(folder).and_then(|()| fs::write(&self.path, json));
        }
    }

    fn lock(&self) -> MutexGuard<'_, HashMap<String, Saved>> {
        self.slots.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// Bump FORMAT when the weights change meaning or lines, so old saved sets are weighed again.
fn key_of(job: &WeighJob<'_>) -> u64 {
    let mut hasher = DefaultHasher::new();
    FORMAT.hash(&mut hasher);
    job.current.as_str().hash(&mut hasher);
    job.current
        .resist_penalty()
        .map(ResistPenalty::pob_index)
        .hash(&mut hasher);
    slot_item_text(job.target).hash(&mut hasher);
    hasher.finish()
}

#[cfg(test)]
#[path = "weight_cache_tests.rs"]
mod tests;
