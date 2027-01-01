use poe2_upgrades::build::{
    BuildXml, decode_export_code, encode_export_code, parse_item_text, with_item, without_item,
};
use poe2_upgrades::gear::{WearError, wear_item};
use poe2_upgrades::pob::{PobPaths, PobWorker, SlotItem};
use std::fs;
use std::path::Path;

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

fn fixture(name: &str) -> String {
    fs::read_to_string(root().join("tests/fixtures").join(name)).unwrap()
}

fn build() -> BuildXml {
    decode_export_code(&fixture("build.txt")).unwrap()
}

fn worker() -> PobWorker {
    PobWorker::spawn(PobPaths::in_project(root()))
}

fn wear(worker: &PobWorker, slot: &str, item: &str) -> Result<BuildXml, WearError> {
    wear_item(worker, build(), slot, parse_item_text(item).unwrap())
}

fn item_in(worker: &PobWorker, xml: &BuildXml, slot: &str) -> Option<SlotItem> {
    let answer = worker.slot_item(xml.clone(), slot.to_owned());
    answer.recv().unwrap().unwrap()
}

#[test]
#[ignore = "needs scripts/setup-pob.sh; run with cargo test -- --ignored"]
fn r1_boots_copied_in_the_game_are_worn_with_259_energy_shield() {
    let worker = worker();

    let worn = wear(&worker, "Boots", &fixture("boots_copied.txt")).unwrap();

    let shared = decode_export_code(&encode_export_code(&worn)).unwrap();
    let boots = item_in(&worker, &shared, "Boots").unwrap();
    assert_eq!(
        (boots.name.as_str(), boots.defences.energy_shield),
        ("Wrath Stride", 259.0)
    );
}

#[test]
#[ignore = "needs scripts/setup-pob.sh; run with cargo test -- --ignored"]
fn r2_a_ring_pasted_on_boots_is_wrong_slot() {
    let result = wear(&worker(), "Boots", &fixture("ring.txt"));

    assert!(matches!(result, Err(WearError::WrongSlot(slot)) if slot == "Boots"));
}

#[test]
#[ignore = "needs scripts/setup-pob.sh; run with cargo test -- --ignored"]
fn r3_the_text_hello_world_is_not_an_item() {
    let result = wear(&worker(), "Boots", "hello world");

    assert!(matches!(result, Err(WearError::NotAnItem)));
}

#[test]
#[ignore = "needs scripts/setup-pob.sh; run with cargo test -- --ignored"]
fn r9_a_staff_goes_in_weapon_1_swap_and_weapon_1_stays() {
    let worker = worker();
    let staff =
        "Rarity: Rare\nViper Call\nReaping Staff\n--------\n+4 to Level of all Spell Skills";

    let worn = wear(&worker, "Weapon 1 Swap", staff).unwrap();

    assert_eq!(
        item_in(&worker, &worn, "Weapon 1 Swap").unwrap().name,
        "Viper Call"
    );
    assert_eq!(
        item_in(&worker, &worn, "Weapon 1"),
        item_in(&worker, &build(), "Weapon 1")
    );
}

/// A wand in hand and a staff on the swap, so each set takes a different off hand.
fn wand_and_swap_staff(worker: &PobWorker) -> BuildXml {
    let wand = parse_item_text("Rarity: Rare\nDoom Bite\nWithered Wand").unwrap();
    let staff = parse_item_text("Rarity: Rare\nViper Call\nReaping Staff").unwrap();
    let armed = with_item(build(), "Weapon 1", &wand).unwrap();
    let bare = without_item(armed, "Weapon 2").unwrap();
    wear_item(worker, bare, "Weapon 1 Swap", staff).unwrap()
}

const FOCUS: &str = "Rarity: Rare\nRift Ward\nTwig Focus";

#[test]
#[ignore = "needs scripts/setup-pob.sh; run with cargo test -- --ignored"]
fn r9_a_focus_goes_beside_the_wand() {
    let worker = worker();
    let focus = parse_item_text(FOCUS).unwrap();

    let worn = wear_item(&worker, wand_and_swap_staff(&worker), "Weapon 2", focus).unwrap();

    assert_eq!(
        item_in(&worker, &worn, "Weapon 2").unwrap().name,
        "Rift Ward"
    );
}

#[test]
#[ignore = "needs scripts/setup-pob.sh; run with cargo test -- --ignored"]
fn r9_a_focus_does_not_go_beside_the_swap_staff() {
    let worker = worker();
    let focus = parse_item_text(FOCUS).unwrap();

    let result = wear_item(
        &worker,
        wand_and_swap_staff(&worker),
        "Weapon 2 Swap",
        focus,
    );

    assert!(matches!(result, Err(WearError::WrongSlot(slot)) if slot == "Weapon 2 Swap"));
}
