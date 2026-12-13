use super::*;

const SPEED: &str = "explicit.stat_2250533757";

fn stats_with_speed() -> StatIndex {
    let json = format!(
        r##"{{"result":[{{"id":"explicit","entries":[
            {{"id":"{FIRE}","text":"#% to Fire Resistance"}},
            {{"id":"{LIFE}","text":"# to maximum Life"}},
            {{"id":"{SPEED}","text":"#% increased Movement Speed"}}]}}]}}"##
    );
    StatIndex::from_json(&json).unwrap()
}

fn speed_query(target: SlotItem, min_move_speed: Option<f64>, stats: &StatIndex) -> Query {
    let request = SearchRequest {
        min_move_speed,
        ..request(target)
    };
    build_query(&request, stats, Sort::Price).unwrap()
}

fn speed_group_at(min: f64) -> Value {
    json!({
        "type": "count",
        "value": { "min": 1 },
        "filters": [{ "id": SPEED, "value": { "min": min } }]
    })
}

#[test]
fn min_move_speed_25_adds_a_speed_group_at_min_25() {
    let query = speed_query(ring(&FIRE_AND_LIFE), Some(25.0), &stats_with_speed());

    let groups = query.body["query"]["stats"].as_array().unwrap();
    assert_eq!(
        (groups.len(), groups.last()),
        (2, Some(&speed_group_at(25.0)))
    );
}

#[test]
fn no_min_move_speed_adds_no_speed_group() {
    let query = speed_query(ring(&FIRE_AND_LIFE), None, &stats_with_speed());

    assert_eq!(query.body["query"]["stats"].as_array().unwrap().len(), 1);
}

#[test]
fn min_move_speed_on_a_unique_still_adds_the_speed_group() {
    let unique = SlotItem {
        rarity: Rarity::Unique,
        ..ring(&FIRE_AND_LIFE)
    };

    let query = speed_query(unique, Some(25.0), &stats_with_speed());

    assert_eq!(query.body["query"]["stats"], json!([speed_group_at(25.0)]));
}

#[test]
fn site_without_the_speed_stat_skips_25_increased_movement_speed() {
    let query = speed_query(ring(&FIRE_AND_LIFE), Some(25.0), &stats());

    assert_eq!(query.skipped, ["25% increased Movement Speed"]);
}
