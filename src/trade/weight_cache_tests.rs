use super::*;
use crate::build::BuildXml;
use crate::pob::{Rarity, SlotItem};
use std::cell::Cell;
use std::path::Path;

fn temp_file(name: &str) -> PathBuf {
    let path =
        std::env::temp_dir().join(format!("poe2-weights-{name}-{}.json", std::process::id()));
    let _ = fs::remove_file(&path);
    path
}

fn item(life_line: &str) -> SlotItem {
    SlotItem {
        rarity: Rarity::Rare,
        name: "Gale Loop".to_owned(),
        base: "Sapphire Ring".to_owned(),
        base_level: 0,
        item_type: "Ring".to_owned(),
        enchants: Vec::new(),
        runes: Vec::new(),
        implicits: Vec::new(),
        explicits: vec![life_line.to_owned()],
        same_kind_bases: Vec::new(),
        sub_type: None,
    }
}

fn weights(worth: f64) -> ModWeights {
    serde_json::from_str(&format!(r#"{{"+40 to maximum Life":{worth}}}"#)).unwrap()
}

struct Weigher {
    calls: Cell<usize>,
}

impl Weigher {
    fn new() -> Self {
        Self {
            calls: Cell::new(0),
        }
    }

    fn run(
        &self,
        cache: &WeightCache,
        xml: &BuildXml,
        slot: &str,
        target: &SlotItem,
    ) -> ModWeights {
        let job = WeighJob {
            current: xml,
            slot,
            target,
        };
        cache.get_or_weigh(&job, || {
            self.calls.set(self.calls.get() + 1);
            weights(self.calls.get() as f64)
        })
    }
}

fn cache(path: &Path) -> WeightCache {
    WeightCache::load(path.to_owned())
}

#[test]
fn same_build_and_target_in_boots_weighs_once_over_2_calls() {
    let cache = cache(&temp_file("once"));
    let (xml, target, weigher) = (
        BuildXml::for_test("a"),
        item("+40 to maximum Life"),
        Weigher::new(),
    );

    weigher.run(&cache, &xml, "Boots", &target);
    let second = weigher.run(&cache, &xml, "Boots", &target);

    assert_eq!((weigher.calls.get(), second), (1, weights(1.0)));
}

#[test]
fn boots_then_ring_then_boots_weighs_boots_only_once() {
    let cache = cache(&temp_file("slots"));
    let (xml, target, weigher) = (
        BuildXml::for_test("a"),
        item("+40 to maximum Life"),
        Weigher::new(),
    );

    weigher.run(&cache, &xml, "Boots", &target);
    weigher.run(&cache, &xml, "Ring 1", &target);
    let boots = weigher.run(&cache, &xml, "Boots", &target);

    assert_eq!((weigher.calls.get(), boots), (2, weights(1.0)));
}

#[test]
fn a_new_target_in_boots_overwrites_the_boots_weights() {
    let cache = cache(&temp_file("target"));
    let xml = BuildXml::for_test("a");
    let weigher = Weigher::new();

    weigher.run(&cache, &xml, "Boots", &item("+40 to maximum Life"));
    weigher.run(&cache, &xml, "Boots", &item("+50 to maximum Life"));
    let again = weigher.run(&cache, &xml, "Boots", &item("+50 to maximum Life"));

    assert_eq!((weigher.calls.get(), again), (2, weights(2.0)));
}

#[test]
fn a_changed_build_weighs_again() {
    let cache = cache(&temp_file("build"));
    let (target, weigher) = (item("+40 to maximum Life"), Weigher::new());

    weigher.run(&cache, &BuildXml::for_test("a"), "Boots", &target);
    let changed = weigher.run(&cache, &BuildXml::for_test("b"), "Boots", &target);

    assert_eq!((weigher.calls.get(), changed), (2, weights(2.0)));
}

#[test]
fn weights_saved_by_one_cache_load_in_a_new_cache_from_the_same_file() {
    let path = temp_file("reload");
    let (xml, target) = (BuildXml::for_test("a"), item("+40 to maximum Life"));
    Weigher::new().run(&cache(&path), &xml, "Boots", &target);

    let weigher = Weigher::new();
    let loaded = weigher.run(&cache(&path), &xml, "Boots", &target);

    assert_eq!((weigher.calls.get(), loaded), (0, weights(1.0)));
}

#[test]
fn a_missing_file_loads_an_empty_cache() {
    let cache = cache(&temp_file("missing"));

    assert!(cache.lock().is_empty());
}

#[test]
fn empty_weights_are_not_kept_so_the_next_call_weighs_again() {
    let cache = cache(&temp_file("empty"));
    let (xml, target) = (BuildXml::for_test("a"), item("+40 to maximum Life"));
    let job = WeighJob {
        current: &xml,
        slot: "Boots",
        target: &target,
    };
    let calls = Cell::new(0);

    for _ in 0..2 {
        cache.get_or_weigh(&job, || {
            calls.set(calls.get() + 1);
            ModWeights::default()
        });
    }

    assert_eq!(calls.get(), 2);
}
