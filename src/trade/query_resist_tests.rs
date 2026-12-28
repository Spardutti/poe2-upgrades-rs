use super::*;
use crate::trade::ResistNeeds;

const NEEDS_23_FIRE: ResistNeeds = ResistNeeds::for_test(Some(23.0), None, None);

fn needing(target: SlotItem) -> SearchRequest {
    SearchRequest {
        resist_needs: NEEDS_23_FIRE,
        ..request(target)
    }
}

fn groups(request: &SearchRequest, sort: Sort) -> Value {
    build_query(request, &stats(), sort).unwrap().body["query"]["stats"].clone()
}

fn needed_fire() -> Value {
    json!({ "type": "and", "filters": [
        { "id": "pseudo.pseudo_total_fire_resistance", "value": { "min": 23.0 } }
    ] })
}

#[test]
fn needed_fire_res_is_a_minimum_and_only_life_is_weighed() {
    let request = needing(ring(&["+30% to Fire Resistance", "+40 to maximum Life"]));

    assert_eq!(
        groups(&request, Sort::Likeness),
        json!([
            { "type": "weight", "filters": [{ "id": LIFE, "value": { "weight": 1.0 / 40.0 } }] },
            needed_fire(),
        ])
    );
}

#[test]
fn a_rollable_fire_res_line_is_not_weighed_once_fire_is_capped() {
    let request = SearchRequest {
        weights: serde_json::from_str(
            r#"{"+40 to maximum Life":0.1,"+45% to Fire Resistance":0.6}"#,
        )
        .unwrap(),
        ..needing(ring(&["+40 to maximum Life"]))
    };

    assert_eq!(
        groups(&request, Sort::Likeness)[0],
        json!({ "type": "weight", "filters": [{ "id": LIFE, "value": { "weight": 0.1 } }] })
    );
}

#[test]
fn a_target_with_only_the_capped_resist_still_weighs_it() {
    let request = needing(ring(&["+30% to Fire Resistance"]));

    assert_eq!(
        groups(&request, Sort::Likeness),
        json!([
            { "type": "weight", "filters": [{ "id": FIRE, "value": { "weight": 1.0 / 30.0 } }] },
            needed_fire(),
        ])
    );
}

#[test]
fn price_search_also_asks_for_the_needed_fire_res() {
    let request = needing(ring(&["+30% to Fire Resistance", "+40 to maximum Life"]));

    assert_eq!(groups(&request, Sort::Price)[1], needed_fire());
}
