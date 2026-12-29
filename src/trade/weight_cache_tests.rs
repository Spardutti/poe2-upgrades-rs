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
        item_level: None,
        defences: Default::default(),
        requirements: Default::default(),
        rarity: Rarity::Rare,
        name: "Gale Loop".to_owned(),
        base: "Sapphire Ring".to_owned(),
        base_level: 0,
        item_type: "Ring".to_owned(),
        enchants: Vec::new(),
        runes: Vec::new(),
        sockets: 0,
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
    cache: WeightCache,
    calls: Cell<usize>,
}

impl Weigher {
    fn new(path: &Path) -> Self {
        Self {
            cache: WeightCache::load(path.to_owned()),
            calls: Cell::new(0),
        }
    }

    fn run(&self, xml: &BuildXml, slot: &str, target: &SlotItem) -> ModWeights {
        let job = WeighJob {
            current: xml,
            slot,
            target,
        };
        self.cache.get_or_weigh(&job, || {
            self.calls.set(self.calls.get() + 1);
            Weighed::Complete(weights(self.calls.get() as f64))
        })
    }
}

fn cache(path: &Path) -> WeightCache {
    WeightCache::load(path.to_owned())
}

#[test]
fn same_build_and_target_in_boots_weighs_once_over_2_calls() {
    let path = temp_file("once");
    let (xml, target, weigher) = (
        BuildXml::for_test("a"),
        item("+40 to maximum Life"),
        Weigher::new(&path),
    );

    weigher.run(&xml, "Boots", &target);
    let second = weigher.run(&xml, "Boots", &target);

    assert_eq!((weigher.calls.get(), second), (1, weights(1.0)));
}

#[test]
fn boots_then_ring_then_boots_weighs_boots_only_once() {
    let path = temp_file("slots");
    let (xml, target, weigher) = (
        BuildXml::for_test("a"),
        item("+40 to maximum Life"),
        Weigher::new(&path),
    );

    weigher.run(&xml, "Boots", &target);
    weigher.run(&xml, "Ring 1", &target);
    let boots = weigher.run(&xml, "Boots", &target);

    assert_eq!((weigher.calls.get(), boots), (2, weights(1.0)));
}

#[test]
fn a_new_target_in_boots_overwrites_the_boots_weights() {
    let path = temp_file("target");
    let xml = BuildXml::for_test("a");
    let weigher = Weigher::new(&path);

    weigher.run(&xml, "Boots", &item("+40 to maximum Life"));
    weigher.run(&xml, "Boots", &item("+50 to maximum Life"));
    let again = weigher.run(&xml, "Boots", &item("+50 to maximum Life"));

    assert_eq!((weigher.calls.get(), again), (2, weights(2.0)));
}

#[test]
fn a_changed_build_weighs_again() {
    let path = temp_file("build");
    let (target, weigher) = (item("+40 to maximum Life"), Weigher::new(&path));

    weigher.run(&BuildXml::for_test("a"), "Boots", &target);
    let changed = weigher.run(&BuildXml::for_test("b"), "Boots", &target);

    assert_eq!((weigher.calls.get(), changed), (2, weights(2.0)));
}

#[test]
fn weights_saved_by_one_cache_load_in_a_new_cache_from_the_same_file() {
    let path = temp_file("reload");
    let (xml, target) = (BuildXml::for_test("a"), item("+40 to maximum Life"));
    Weigher::new(&path).run(&xml, "Boots", &target);

    let weigher = Weigher::new(&path);
    let loaded = weigher.run(&xml, "Boots", &target);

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
            Weighed::Complete(ModWeights::default())
        });
    }

    assert_eq!(calls.get(), 2);
}

#[test]
fn a_target_with_a_different_rune_weighs_again() {
    let path = temp_file("rune");
    let (xml, weigher) = (BuildXml::for_test("a"), Weigher::new(&path));
    let mut runed = item("+40 to maximum Life");
    runed.runes = vec!["+12% to Fire Resistance".to_owned()];

    weigher.run(&xml, "Boots", &item("+40 to maximum Life"));
    weigher.run(&xml, "Boots", &runed);

    assert_eq!(weigher.calls.get(), 2);
}

#[path = "weight_cache_partial_tests.rs"]
mod partial;

#[test]
fn weights_saved_by_format_2_are_weighed_again() {
    let path = temp_file("format-2");
    let saved = r#"{"Boots":{"key":2864439582457249846,"weights":{"+40 to maximum Life":9.0}}}"#;
    fs::write(&path, saved).unwrap();
    let weigher = Weigher::new(&path);

    let found = weigher.run(
        &BuildXml::for_test("a"),
        "Boots",
        &item("+40 to maximum Life"),
    );

    assert_eq!((weigher.calls.get(), found), (1, weights(1.0)));
}
