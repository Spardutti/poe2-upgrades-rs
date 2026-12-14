use super::*;

fn weigh_partial(cache: &WeightCache, calls: &Cell<usize>) -> ModWeights {
    let (xml, target) = (BuildXml::for_test("a"), item("+40 to maximum Life"));
    let job = WeighJob {
        current: &xml,
        slot: "Boots",
        target: &target,
    };
    cache.get_or_weigh(&job, || {
        calls.set(calls.get() + 1);
        Weighed::Partial(weights(1.0))
    })
}

#[test]
fn a_partial_weighing_in_boots_is_not_saved_so_2_calls_weigh_twice() {
    let (cache, calls) = (cache(&temp_file("partial-twice")), Cell::new(0));

    weigh_partial(&cache, &calls);
    weigh_partial(&cache, &calls);

    assert_eq!(calls.get(), 2);
}

#[test]
fn a_partial_weighing_returns_its_target_only_weights() {
    let (cache, calls) = (cache(&temp_file("partial-returns")), Cell::new(0));

    assert_eq!(weigh_partial(&cache, &calls), weights(1.0));
}

#[test]
fn a_partial_weighing_leaves_the_weights_file_unwritten() {
    let path = temp_file("partial-file");

    weigh_partial(&cache(&path), &Cell::new(0));

    assert!(!path.exists());
}
