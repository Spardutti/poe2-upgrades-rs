use super::{Listing, Price};

/// A rare Topaz Ring listed for 1 alch; tests override what they check.
pub(crate) fn listing(id: &str) -> Listing {
    Listing {
        id: id.to_owned(),
        query_id: "q1".to_owned(),
        rarity: "Rare".to_owned(),
        name: "Dusk Finger".to_owned(),
        base: "Topaz Ring".to_owned(),
        properties: Vec::new(),
        enchants: Vec::new(),
        runes: Vec::new(),
        your_runes: None,
        sockets: 0,
        implicits: Vec::new(),
        explicits: Vec::new(),
        price: Some(Price {
            amount: 1.0,
            currency: "alch".to_owned(),
        }),
        seller: "seller#0001".to_owned(),
        hideout_token: None,
        icon: None,
        item_level: None,
        required_level: None,
        item_text: String::new(),
    }
}
