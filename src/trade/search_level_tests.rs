use super::*;

fn pinned(rarity: Rarity, same_base: bool, base_level: u8) -> SearchRequest {
    let mut request = request(rarity);
    request.same_base = same_base;
    request.max_level = Some(33);
    request.target.base_level = base_level;
    request
}

fn refusal(request: &SearchRequest) -> (Option<String>, usize) {
    let site = FakeSite::new(vec![found(0, 0)]);
    let error = run_search(&site, &stats(), request)
        .err()
        .map(|e| e.to_string());
    (error, site.sent.borrow().len())
}

#[test]
fn same_base_needing_45_at_level_33_fails_before_any_search() {
    assert_eq!(
        refusal(&pinned(Rarity::Rare, true, 45)),
        (
            Some(
                "Sapphire Ring needs level 45 and you are level 33, so no listing can fit"
                    .to_owned()
            ),
            0
        )
    );
}

#[test]
fn unique_base_needing_45_at_level_33_fails_before_any_search() {
    assert_eq!(refusal(&pinned(Rarity::Unique, false, 45)).1, 0);
}

#[test]
fn any_base_needing_45_at_level_33_still_searches() {
    assert_eq!(refusal(&pinned(Rarity::Rare, false, 45)), (None, 1));
}

#[test]
fn same_base_needing_33_at_level_33_searches() {
    assert_eq!(refusal(&pinned(Rarity::Rare, true, 33)), (None, 1));
}
