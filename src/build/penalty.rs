use serde::Deserialize;

/// The act whose elemental resistance penalty PoB applies, in the order of PoB's config list.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum ResistPenalty {
    Act1,
    Act2,
    Act3,
    Act4,
    Act5,
    Act6,
    Endgame,
}

impl ResistPenalty {
    /// Position in PoB's "Elemental Resistance penalty" list: 1 for Act 1 up to 7 for Endgame.
    pub(crate) fn pob_index(self) -> u8 {
        self as u8 + 1
    }
}

#[cfg(test)]
mod tests {
    use super::ResistPenalty;

    #[test]
    fn act3_is_pob_list_index_3() {
        assert_eq!(ResistPenalty::Act3.pob_index(), 3);
    }

    #[test]
    fn endgame_is_pob_list_index_7() {
        assert_eq!(ResistPenalty::Endgame.pob_index(), 7);
    }

    #[test]
    fn json_string_act2_reads_as_act2() {
        let penalty: ResistPenalty = serde_json::from_str("\"Act2\"").unwrap();

        assert_eq!(penalty, ResistPenalty::Act2);
    }

    #[test]
    fn json_string_act7_is_refused() {
        assert!(serde_json::from_str::<ResistPenalty>("\"Act7\"").is_err());
    }
}
