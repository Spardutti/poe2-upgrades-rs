use super::*;

#[test]
fn the_rings_cold_res_implicit_is_not_searched_again_as_a_rollable_explicit() {
    let mut target = ring(&[]);
    target.implicits = vec!["+20% to Cold Resistance".to_owned()];
    let weights = weights(&[("+20% to Cold Resistance", 0.2)]);

    let mods = search_mods(&target, &stats(), &weights).mods;

    let ids: Vec<Vec<String>> = mods.into_iter().map(|m| m.ids).collect();
    assert_eq!(ids, [vec!["implicit.cold".to_owned()]]);
}
