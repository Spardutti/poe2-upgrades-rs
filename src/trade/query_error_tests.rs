use super::*;

#[test]
fn prosperos_coin_target_is_unknown_item_type() {
    let target = SlotItem {
        item_type: "Prospero's Coin".to_owned(),
        ..ring(&FIRE_AND_LIFE)
    };

    let result = build_query(&request(target), &stats(), Sort::Price);

    assert!(matches!(result, Err(TradeError::UnknownItemType(kind)) if kind == "Prospero's Coin"));
}

#[test]
fn rare_with_no_matching_mod_is_no_searchable_mods() {
    let result = build_query(
        &request(ring(&["Bonded: +5 to Spirit"])),
        &stats(),
        Sort::Price,
    );

    assert!(matches!(result, Err(TradeError::NoSearchableMods)));
}
