use super::*;

fn upgrade_at(dps_after: f64) -> Score {
    score_of(Ok(trial("Boots", dps_after)), "Boots", hide_all)
}

fn boots_at(speed: &str) -> Listing {
    Listing {
        explicits: vec![format!("{speed}% increased Movement Speed")],
        ..crate::trade::test_listing::listing("a")
    }
}

#[test]
fn boots_listing_at_20_against_your_25_scores_slower() {
    let mut score = upgrade_at(1586.0);

    mark_slower(&mut score, &boots_at("20"), Some(25.0));

    let Score::Upgrade { slower, .. } = score else {
        panic!("expected an upgrade");
    };
    assert_eq!(
        slower,
        Some(SpeedDrop {
            listing: 20.0,
            yours: 25.0
        })
    );
}

#[test]
fn no_your_speed_leaves_slower_none() {
    let mut score = upgrade_at(1586.0);

    mark_slower(&mut score, &boots_at("20"), None);

    let Score::Upgrade { slower, .. } = score else {
        panic!("expected an upgrade");
    };
    assert_eq!(slower, None);
}
