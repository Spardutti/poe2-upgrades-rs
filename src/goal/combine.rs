use super::Candidate;

/// What the changed slots must bring together, after the gear you keep.
#[derive(Debug, Clone, PartialEq)]
pub struct Needs {
    pub total: f64,
    /// Fire, cold and lightning up to the cap.
    pub resists: [f64; 3],
    /// For the whole set, in divines.
    pub max_price: Option<f64>,
}

/// The likeliest sets, one candidate per pool, by summed gain; each meets needs and uses no listing twice.
pub fn combine<'a>(
    _pools: &'a [Vec<Candidate>],
    _needs: &Needs,
    _keep: usize,
) -> Vec<Vec<&'a Candidate>> {
    unimplemented!("stub: walk every mix, skip those short of needs, keep the best few")
}

#[cfg(test)]
mod tests {
    #[test]
    #[ignore = "stub"]
    fn r1_rings_with_37_and_helmets_with_35_reach_72_and_37_with_30_does_not() {}

    #[test]
    #[ignore = "stub"]
    fn r2_a_ring_with_0_fire_pairs_only_with_a_helmet_that_has_the_19_fire_needed() {}

    #[test]
    #[ignore = "stub"]
    fn r3_the_set_that_loses_5_comes_before_the_set_that_loses_11() {}

    #[test]
    #[ignore = "stub"]
    fn r5_a_ring_for_6_and_a_helmet_for_5_is_over_a_max_spend_of_10() {}

    #[test]
    #[ignore = "stub"]
    fn r5_a_listing_without_a_known_price_is_left_out_only_when_a_max_spend_is_set() {}

    #[test]
    #[ignore = "stub"]
    fn r6_one_ring_listing_is_not_put_on_both_hands() {}
}
