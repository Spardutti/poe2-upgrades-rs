use super::*;

#[track_caller]
fn assert_weighed_again(format: &str, key: u64) {
    let path = temp_file(format);
    let saved = format!(r#"{{"Boots":{{"key":{key},"weights":{{"+40 to maximum Life":9.0}}}}}}"#);
    fs::write(&path, saved).unwrap();
    let weigher = Weigher::new(&path);

    let found = weigher.run(
        &BuildXml::for_test("a"),
        "Boots",
        &item("+40 to maximum Life"),
    );

    assert_eq!((weigher.calls.get(), found), (1, weights(1.0)));
}

#[test]
fn weights_saved_by_format_2_are_weighed_again() {
    assert_weighed_again("format-2", 2864439582457249846);
}

#[test]
fn r1_weights_saved_by_format_5_are_weighed_again() {
    assert_weighed_again("format-5", 5015370878070057404);
}

#[test]
fn r2_weights_saved_by_format_4_are_weighed_again() {
    assert_weighed_again("format-4", 10666500811807917191);
}
