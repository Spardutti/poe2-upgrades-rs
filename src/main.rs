#![forbid(unsafe_code)]

use poe2_upgrades::pob::PobPaths;
use std::path::Path;

fn main() -> anyhow::Result<()> {
    poe2_upgrades::ui::run(PobPaths::in_project(Path::new(env!("CARGO_MANIFEST_DIR"))))
}
