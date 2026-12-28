use crate::commands::wait;
use poe2_upgrades::build::{
    BuildXml, ItemSetChoice, ResistPenalty, decode_export_code, item_sets, with_item_set,
};
use poe2_upgrades::gear::{Gap, GapJob, SlotGap, SlotPair, pair_gear, slot_gaps};
use poe2_upgrades::pob::{CharacterStats, PobWorker};
use serde::{Deserialize, Serialize};
use tauri::ipc::Channel;
use tauri::{AppHandle, Manager, State};

/// What the screen hears while comparing: every pair, your totals, then each slot's gap as it is known.
#[derive(Debug, Clone, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum GearEvent {
    Pairs { pairs: Vec<SlotPair> },
    Stats { stats: CharacterStats },
    Gap { index: usize, gap: Gap },
}

/// One character's inputs; the target is read with its chosen item set.
#[derive(Debug, Deserialize)]
pub struct GearForm {
    pub current_code: String,
    pub target_code: String,
    pub target_item_set: Option<String>,
    pub resist_penalty: Option<ResistPenalty>,
}

#[tauri::command]
pub fn target_variants(code: String) -> Result<Vec<ItemSetChoice>, String> {
    let xml = decode_export_code(&code).map_err(|e| e.to_string())?;
    Ok(item_sets(&xml))
}

/// Both builds' gear paired slot by slot, each with its gap; on_event hears the pairs, then each gap.
#[tauri::command]
pub async fn compare_gear(
    form: GearForm,
    on_event: Channel<GearEvent>,
    app: AppHandle,
    worker: State<'_, PobWorker>,
) -> Result<Vec<SlotGap>, String> {
    let current = decode_export_code(&form.current_code)
        .map_err(|e| format!("your build: {e}"))?
        .with_resist_penalty(form.resist_penalty);
    let target = read_optional_target(&form.target_code, form.target_item_set.as_deref())?;
    let yours = wait(worker.gear(current.clone()))
        .await
        .map_err(|e| format!("your build: {e}"))?;
    let theirs = match target {
        Some(target) => wait(worker.gear(target))
            .await
            .map_err(|e| format!("target build: {e}"))?,
        None => Vec::new(),
    };
    let pairs = pair_gear(yours, theirs);
    let _ = on_event.send(GearEvent::Pairs {
        pairs: pairs.clone(),
    });
    let stats = wait(worker.calc(current.clone()))
        .await
        .map_err(|e| format!("your build: {e}"))?;
    let _ = on_event.send(GearEvent::Stats {
        stats: CharacterStats::from(&stats),
    });
    tauri::async_runtime::spawn_blocking(move || {
        slot_gaps(
            &app.state::<PobWorker>(),
            GapJob {
                current: &current,
                pairs,
            },
            |index, gap| {
                let gap = gap.clone();
                let _ = on_event.send(GearEvent::Gap { index, gap });
            },
        )
    })
    .await
    .map_err(|_| "the gear compare stopped".to_owned())
}

/// The target build switched to its chosen item set, when one is chosen.
fn read_target(code: &str, item_set: Option<&str>) -> Result<BuildXml, String> {
    let xml = decode_export_code(code).map_err(|e| format!("target build: {e}"))?;
    match item_set {
        Some(id) => with_item_set(xml, id).map_err(|e| e.to_string()),
        None => Ok(xml),
    }
}

/// read_target, or None when the character has no target code.
pub(crate) fn read_optional_target(
    code: &str,
    item_set: Option<&str>,
) -> Result<Option<BuildXml>, String> {
    if code.trim().is_empty() {
        return Ok(None);
    }
    read_target(code, item_set).map(Some)
}
