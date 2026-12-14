use super::*;

fn outcome(rarity: Rarity, base: BaseMode, total: u32) -> Result<u32, String> {
    let mut request = request(rarity);
    request.base = base;
    let site = FakeSite::new(vec![found(total as usize, total)]);
    run_search(&site, &stats(), &request)
        .map(|found| found.total)
        .map_err(|e| e.to_string())
}

#[test]
fn same_base_rare_with_0_listings_says_no_sapphire_ring_matches_and_try_similar() {
    assert_eq!(
        outcome(Rarity::Rare, BaseMode::Exact, 0),
        Err("no Sapphire Ring listing matches this search; try Similar bases".to_owned())
    );
}

#[test]
fn same_base_rare_with_1_listing_returns_it() {
    assert_eq!(outcome(Rarity::Rare, BaseMode::Exact, 1), Ok(1));
}

#[test]
fn similar_base_rare_with_0_listings_returns_an_empty_board() {
    assert_eq!(outcome(Rarity::Rare, BaseMode::Similar, 0), Ok(0));
}

#[test]
fn unique_with_0_listings_returns_an_empty_board() {
    assert_eq!(outcome(Rarity::Unique, BaseMode::Exact, 0), Ok(0));
}
