use poe2_upgrades::build::decode_export_code;
use poe2_upgrades::pob::{PobError, PobPaths, PobProcess, PobWorker};
use std::fs;
use std::path::Path;
use std::time::{Duration, Instant};

const BROKEN_XML_CODE: &str = "eJyzCUgsyfBPcyrNzEnJzEs3srMBMxVyUstSc2wBpnoKvg==";
const BROKEN_WRAPPER: &str = "__mainObject__ = { promptMsg = 'boom' }\nprint(__mainObject__.promptMsg)\nio.read('*l')\nreturn\n";

fn project_root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

#[test]
#[ignore = "needs scripts/setup-pob.sh; run with cargo test -- --ignored"]
fn build_pob_cannot_parse_is_an_error_not_the_last_stats() {
    let fixture = fs::read_to_string(project_root().join("tests/fixtures/build.txt")).unwrap();
    let mut pob = PobProcess::start(&PobPaths::in_project(project_root())).unwrap();
    pob.calc(&decode_export_code(&fixture).unwrap()).unwrap();

    let result = pob.calc(&decode_export_code(BROKEN_XML_CODE).unwrap());

    assert!(matches!(result, Err(PobError::Pob(_))), "got {result:?}");
}

#[test]
#[ignore = "needs scripts/setup-pob.sh; run with cargo test -- --ignored"]
fn pob_startup_error_is_reported_at_once() {
    let fake = std::env::temp_dir().join(format!("pob-broken-{}", std::process::id()));
    let real = PobPaths::in_project(project_root());
    fs::create_dir_all(fake.join("src")).unwrap();
    fs::write(fake.join("src/HeadlessWrapper.lua"), BROKEN_WRAPPER).unwrap();
    std::os::unix::fs::symlink(real.pob_root.join("runtime"), fake.join("runtime")).unwrap();
    let paths = PobPaths {
        pob_root: fake.clone(),
        ..real
    };
    let started = Instant::now();

    let result = PobProcess::start(&paths);

    fs::remove_dir_all(&fake).unwrap();
    assert!(
        matches!(&result, Err(PobError::Pob(m)) if m == "PoB did not start: boom"),
        "got {result:?}"
    );
    assert!(started.elapsed() < Duration::from_secs(10));
}

#[test]
#[ignore = "needs scripts/setup-pob.sh; run with cargo test -- --ignored"]
fn worker_calculates_a_good_build_after_a_cut_off_one() {
    use base64::Engine;
    use flate2::{Compression, write::ZlibEncoder};
    use std::io::Write;
    let fixture = fs::read_to_string(project_root().join("tests/fixtures/build.txt")).unwrap();
    let xml = decode_export_code(&fixture).unwrap();
    let half = &xml.as_str()[..xml.as_str().len() / 2];
    let mut packed = ZlibEncoder::new(Vec::new(), Compression::default());
    packed.write_all(half.as_bytes()).unwrap();
    let cut_code = base64::engine::general_purpose::URL_SAFE.encode(packed.finish().unwrap());
    let worker = PobWorker::spawn(PobPaths::in_project(project_root()));
    worker
        .calc(decode_export_code(&fixture).unwrap())
        .recv()
        .unwrap()
        .unwrap();
    let cut = worker
        .calc(decode_export_code(&cut_code).unwrap())
        .recv()
        .unwrap();

    let stats = worker.calc(xml).recv().unwrap();

    assert!(matches!(cut, Err(PobError::Pob(_))), "got {cut:?}");
    assert_eq!(stats.unwrap().life, 591.0);
}
