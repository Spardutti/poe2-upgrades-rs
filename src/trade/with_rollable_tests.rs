use super::*;

fn worths(pairs: &[(&str, f64)]) -> HashMap<String, f64> {
    pairs
        .iter()
        .map(|(line, worth)| ((*line).to_owned(), *worth))
        .collect()
}

const LIFE: &str = "+40 to maximum Life";
const CRIT: &str = "+20% to Critical Hit Chance";

#[test]
fn no_rollable_set_with_life_0_25_gives_partial_life_0_25() {
    let weighed = with_rollable(worths(&[(LIFE, 0.25)]), None);

    assert_eq!(
        weighed,
        Weighed::Partial(ModWeights(worths(&[(LIFE, 0.25)])))
    );
}

#[test]
fn a_rollable_crit_0_5_beside_life_0_25_gives_complete_with_both() {
    let weighed = with_rollable(worths(&[(LIFE, 0.25)]), Some(worths(&[(CRIT, 0.5)])));

    let both = worths(&[(LIFE, 0.25), (CRIT, 0.5)]);
    assert_eq!(weighed, Weighed::Complete(ModWeights(both)));
}

#[test]
fn a_rollable_life_line_keeps_the_target_life_worth() {
    let weighed = with_rollable(worths(&[(LIFE, 0.25)]), Some(worths(&[(LIFE, 9.0)])));

    assert_eq!(
        weighed,
        Weighed::Complete(ModWeights(worths(&[(LIFE, 0.25)])))
    );
}

#[test]
fn all_zero_worth_with_no_rollable_set_gives_partial_empty() {
    let weighed = with_rollable(worths(&[(LIFE, 0.0)]), None);

    assert_eq!(weighed, Weighed::Partial(ModWeights::default()));
}
