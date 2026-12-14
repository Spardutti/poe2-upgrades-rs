use super::*;
use crate::trade::ModWeights;

fn base_type(base: BaseMode) -> Value {
    let request = SearchRequest {
        base,
        ..request(ring(&FIRE_AND_LIFE))
    };
    let body = build_query(&request, &stats(), Sort::Likeness)
        .unwrap()
        .body;
    body["query"]["type"].clone()
}

#[test]
fn same_base_searches_type_sapphire_ring() {
    assert_eq!(base_type(BaseMode::Exact), json!("Sapphire Ring"));
}

#[test]
fn any_base_sends_no_type() {
    assert_eq!(base_type(BaseMode::Any), Value::Null);
}

fn similar_filters(sub_type: Option<&str>) -> (Value, Value) {
    let mut target = ring(&FIRE_AND_LIFE);
    target.sub_type = sub_type.map(str::to_owned);
    let request = SearchRequest {
        base: BaseMode::Similar,
        weights: ModWeights::default(),
        ..request(target)
    };
    let body = build_query(&request, &stats(), Sort::Likeness)
        .unwrap()
        .body;
    (
        body["query"]["type"].clone(),
        body["query"]["filters"]["equipment_filters"].clone(),
    )
}

#[test]
fn similar_on_energy_shield_robe_sends_no_type_and_es_min_1_ar_max_0_ev_max_0() {
    assert_eq!(
        similar_filters(Some("Energy Shield")),
        (
            Value::Null,
            json!({ "filters": { "ar": { "max": 0 }, "ev": { "max": 0 }, "es": { "min": 1 } } })
        )
    );
}

#[test]
fn similar_on_ring_without_sub_type_sends_no_type_and_no_equipment_filters() {
    assert_eq!(similar_filters(None), (Value::Null, Value::Null));
}

#[test]
fn similar_on_unique_energy_shield_robe_sends_no_equipment_filters() {
    let mut target = ring(&FIRE_AND_LIFE);
    target.rarity = Rarity::Unique;
    target.sub_type = Some("Energy Shield".to_owned());
    let request = SearchRequest {
        base: BaseMode::Similar,
        weights: ModWeights::default(),
        ..request(target)
    };
    let body = build_query(&request, &stats(), Sort::Likeness)
        .unwrap()
        .body;
    assert_eq!(body["query"]["filters"]["equipment_filters"], Value::Null);
}
