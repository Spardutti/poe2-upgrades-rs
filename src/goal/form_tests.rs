use super::*;

fn form(total: f64, slots: usize, max: Option<f64>) -> GoalForm {
    GoalForm {
        current_code: String::new(),
        resist_penalty: None,
        template: "# to Spirit".to_owned(),
        total,
        slots: vec!["Helmet".to_owned(); slots],
        league: String::new(),
        budget: max.map(|max| Budget {
            max,
            currency: Currency::Divine,
        }),
        currency: Currency::Divine,
        sellers: Sellers::All,
    }
}

#[test]
fn r4_one_and_four_slots_pass() {
    let checked = [1, 4].map(|slots| check_goal(&form(1.0, slots, Some(1.0))));

    assert_eq!(checked, [Ok(()), Ok(())]);
}

#[test]
fn r4_zero_and_five_slots_are_refused() {
    let refused = Err("pick 1 to 4 slots".to_owned());

    let checked = [0, 5].map(|slots| check_goal(&form(1.0, slots, None)));

    assert_eq!(checked, [refused.clone(), refused]);
}

#[test]
fn r1_a_total_of_0_and_not_a_number_are_refused() {
    let refused = Err("the total must be a number above 0".to_owned());

    let checked = [0.0, f64::NAN].map(|total| check_goal(&form(total, 1, None)));

    assert_eq!(checked, [refused.clone(), refused]);
}

#[test]
fn r5_a_max_spend_of_0_is_refused() {
    assert_eq!(
        check_goal(&form(1.0, 1, Some(0.0))),
        Err("the max spend must be a number above 0".to_owned())
    );
}
