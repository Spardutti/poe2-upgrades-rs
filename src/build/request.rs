use super::{BuildError, BuildXml, ItemText, decode_export_code, parse_item_text};

/// What to ask PoB for the two pasted boxes.
#[derive(Debug)]
pub enum Request {
    Calc(BuildXml),
    Trial(BuildXml, ItemText),
}

/// A bad code fails; a blank item box asks for the build's stats only.
pub fn read_request(code: &str, item: &str) -> Result<Request, BuildError> {
    let xml = decode_export_code(code)?;
    Ok(match parse_item_text(item) {
        Ok(item) => Request::Trial(xml, item),
        Err(_) => Request::Calc(xml),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const EMPTY_BUILD_CODE: &str = "eJyzCUgsyfBPcyrNzEnJzEs30rcDAD2QBkw=";

    #[test]
    fn empty_build_code_with_blank_item_box_is_calc() {
        let request = read_request(EMPTY_BUILD_CODE, "  ").unwrap();

        let Request::Calc(xml) = request else {
            panic!("expected Calc, got {request:?}");
        };
        assert_eq!(xml.as_str(), "<PathOfBuilding2/>");
    }

    #[test]
    fn empty_build_code_with_ring_text_is_trial_holding_that_text() {
        let request = read_request(EMPTY_BUILD_CODE, " Rarity: Rare\nRing ").unwrap();

        let Request::Trial(xml, item) = request else {
            panic!("expected Trial, got {request:?}");
        };
        assert_eq!(
            (xml.as_str(), item.as_str()),
            ("<PathOfBuilding2/>", "Rarity: Rare\nRing")
        );
    }

    #[test]
    fn blank_code_with_ring_text_fails_as_empty() {
        assert!(matches!(read_request("", "Ring"), Err(BuildError::Empty)));
    }
}
