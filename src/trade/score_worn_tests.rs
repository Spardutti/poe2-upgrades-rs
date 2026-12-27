use super::*;

fn with_spirit(total: f64, free: f64) -> BuildStats {
    BuildStats {
        spirit: total,
        spirit_unreserved: free,
        ..stats(1551.0)
    }
}

/// Worn: 100 spirit, 0 free, from a +50 amulet. Emptied: 50 spirit, 50 short.
fn emptied_then(listing_spirit: f64) -> ItemTrial {
    let mut trial = trial("Amulet", 1586.0);
    trial.before = with_spirit(50.0, -50.0);
    trial.slots[0].stats.spirit = 50.0 + listing_spirit;
    trial.slots[0].stats.spirit_unreserved = listing_spirit - 50.0;
    trial
}

#[test]
fn a_10_spirit_amulet_in_place_of_a_worn_50_is_hidden_as_spirit_short() {
    let worn = with_spirit(100.0, 0.0);

    assert_eq!(
        score_of(Ok(emptied_then(10.0)), "Amulet", Some(&worn)),
        Score::NotUpgrade {
            reason: HideReason::SpiritShort
        }
    );
}

#[test]
fn a_70_spirit_amulet_in_place_of_a_worn_50_adds_20_to_your_total() {
    let worn = with_spirit(100.0, 0.0);

    let Score::Upgrade { totals, .. } = score_of(Ok(emptied_then(70.0)), "Amulet", Some(&worn))
    else {
        panic!("expected an upgrade");
    };

    let spirit = totals.iter().find(|row| row.stat == Stat::Spirit).unwrap();
    assert_eq!(
        (spirit.before, spirit.after, spirit.change),
        (100.0, 120.0, 20.0)
    );
}

#[test]
fn a_unique_copys_losses_are_measured_from_the_worn_item() {
    let mut trial = trial("Belt", 1551.0);
    trial.before.fire_res = 45.0;
    trial.slots[0].stats.fire_res = 45.0;

    let Score::Upgrade { losses, .. } = copy_score_of(Ok(trial), "Belt", Some(&stats(1551.0)))
    else {
        panic!("expected the copy shown");
    };

    let lost: Vec<(Stat, f64)> = losses.iter().map(|row| (row.stat, row.change)).collect();
    assert_eq!(lost, [(Stat::FireRes, -30.0)]);
}
