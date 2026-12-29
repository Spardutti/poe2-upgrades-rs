use super::*;

const LIFE: &str = "+40 to maximum Life";

fn ten_lines_worth_2() -> Vec<(String, f64)> {
    WORDS[..10]
        .iter()
        .map(|word| (format!("+1 to {word}"), 2.0))
        .collect()
}

fn found_with(own: &str, per_point: f64) -> Vec<String> {
    let mut pairs = ten_lines_worth_2();
    pairs.push((own.to_owned(), per_point));
    let borrowed: Vec<(&str, f64)> = pairs.iter().map(|(l, w)| (l.as_str(), *w)).collect();
    lines(&ring(&[own]), &weights(&borrowed))
}

#[test]
fn r2_own_life_worth_1_is_left_out_by_10_rollable_lines_worth_2() {
    let found = found_with(LIFE, 1.0 / 40.0);

    assert_eq!((found.len(), found.contains(&LIFE.to_owned())), (10, false));
}

#[test]
fn r2_own_life_worth_20_comes_first_and_pushes_out_the_last_rollable_line() {
    let found = found_with(LIFE, 0.5);

    assert_eq!(
        (found[0].as_str(), found[9].as_str(), found.len()),
        (LIFE, "+1 to India", 10)
    );
}

#[test]
fn r2_spell_levels_worth_0_are_left_out_by_10_better_lines() {
    let levels = "+3 to Level of all Spell Skills";

    let found = found_with(levels, 0.0);

    assert_eq!(
        (found.len(), found.contains(&levels.to_owned())),
        (10, false)
    );
}

#[test]
fn spell_levels_with_no_known_worth_stay_required() {
    let levels = "+3 to Level of all Spell Skills";

    let mods = search_mods(&ring(&[levels]), &stats(), &weights(&[(LIFE, 0.5)])).mods;

    assert_eq!((mods[0].line.as_str(), mods[0].required), (levels, true));
}
