use super::*;
use crate::pob::BaseChoice;

fn pinned(rarity: Rarity, base: BaseMode, base_level: u8) -> SearchRequest {
    let mut request = request(rarity);
    request.base = base;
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
        refusal(&pinned(Rarity::Rare, BaseMode::Exact, 45)),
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
    assert_eq!(refusal(&pinned(Rarity::Unique, BaseMode::Any, 45)).1, 0);
}

#[test]
fn any_base_needing_45_at_level_33_still_searches() {
    assert_eq!(refusal(&pinned(Rarity::Rare, BaseMode::Any, 45)), (None, 1));
}

#[test]
fn same_base_needing_33_at_level_33_searches() {
    assert_eq!(
        refusal(&pinned(Rarity::Rare, BaseMode::Exact, 33)),
        (None, 1)
    );
}

fn lower_offered(rarity: Rarity) -> Option<BaseChoice> {
    let mut request = pinned(rarity, BaseMode::Exact, 45);
    request.target.same_kind_bases = vec![
        BaseChoice {
            name: "Iron Greaves".to_owned(),
            level: 11,
        },
        BaseChoice {
            name: "Stone Greaves".to_owned(),
            level: 33,
        },
        BaseChoice {
            name: "Ironclad Greaves".to_owned(),
            level: 45,
        },
    ];
    match run_search(&FakeSite::new(Vec::new()), &stats(), &request) {
        Err(TradeError::BaseAboveLevel { lower, .. }) => lower,
        other => panic!("expected BaseAboveLevel, got {other:?}"),
    }
}

#[test]
fn same_base_rare_needing_45_at_level_33_carries_the_level_33_base() {
    assert_eq!(
        lower_offered(Rarity::Rare),
        Some(BaseChoice {
            name: "Stone Greaves".to_owned(),
            level: 33
        })
    );
}

#[test]
fn unique_needing_45_at_level_33_carries_no_lower_base() {
    assert_eq!(lower_offered(Rarity::Unique), None);
}

#[test]
fn similar_rare_needing_45_at_level_33_searches_without_a_lower_base_offer() {
    assert_eq!(
        refusal(&pinned(Rarity::Rare, BaseMode::Similar, 45)),
        (None, 1)
    );
}
