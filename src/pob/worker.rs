use super::{BuildStats, GearSlot, ItemTrial, PobError, PobPaths, PobProcess, SlotItem};
use crate::build::{BuildXml, ItemText};
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;

enum Job {
    Calc {
        xml: BuildXml,
        reply: Sender<Result<BuildStats, PobError>>,
    },
    Trial {
        xml: BuildXml,
        item: ItemText,
        reply: Sender<Result<ItemTrial, PobError>>,
    },
    SlotItem {
        xml: BuildXml,
        slot: String,
        reply: Sender<Result<Option<SlotItem>, PobError>>,
    },
    PlainItem {
        xml: BuildXml,
        slot: String,
        reply: Sender<Result<Option<SlotItem>, PobError>>,
    },
    Gear {
        xml: BuildXml,
        reply: Sender<Result<Vec<GearSlot>, PobError>>,
    },
    SlotMods {
        item: ItemText,
        reply: Sender<Result<Vec<String>, PobError>>,
    },
}

#[derive(Debug)]
pub struct PobWorker {
    jobs: Sender<Job>,
}

impl PobWorker {
    /// Starts the worker thread. PoB itself starts on the first job, and again after it dies.
    pub fn spawn(paths: PobPaths) -> Self {
        let (jobs, inbox) = mpsc::channel::<Job>();
        thread::spawn(move || {
            let mut process = None;
            for job in inbox {
                run_job(&paths, &mut process, job);
            }
        });
        Self { jobs }
    }

    /// The answer arrives on the returned channel; a dead worker sends PobError::WorkerGone.
    pub fn calc(&self, xml: BuildXml) -> Receiver<Result<BuildStats, PobError>> {
        let (reply, answer) = mpsc::channel();
        if let Err(failed) = self.jobs.send(Job::Calc { xml, reply })
            && let Job::Calc { reply, .. } = failed.0
        {
            let _ = reply.send(Err(PobError::WorkerGone));
        }
        answer
    }

    /// Like calc, for PobProcess::try_item.
    pub fn try_item(&self, xml: BuildXml, item: ItemText) -> Receiver<Result<ItemTrial, PobError>> {
        let (reply, answer) = mpsc::channel();
        if let Err(failed) = self.jobs.send(Job::Trial { xml, item, reply })
            && let Job::Trial { reply, .. } = failed.0
        {
            let _ = reply.send(Err(PobError::WorkerGone));
        }
        answer
    }

    /// Like calc, for PobProcess::slot_item.
    pub fn slot_item(
        &self,
        xml: BuildXml,
        slot: String,
    ) -> Receiver<Result<Option<SlotItem>, PobError>> {
        let (reply, answer) = mpsc::channel();
        if let Err(failed) = self.jobs.send(Job::SlotItem { xml, slot, reply })
            && let Job::SlotItem { reply, .. } = failed.0
        {
            let _ = reply.send(Err(PobError::WorkerGone));
        }
        answer
    }

    /// Like calc, for PobProcess::plain_item.
    pub fn plain_item(
        &self,
        xml: BuildXml,
        slot: String,
    ) -> Receiver<Result<Option<SlotItem>, PobError>> {
        let (reply, answer) = mpsc::channel();
        if let Err(failed) = self.jobs.send(Job::PlainItem { xml, slot, reply })
            && let Job::PlainItem { reply, .. } = failed.0
        {
            let _ = reply.send(Err(PobError::WorkerGone));
        }
        answer
    }

    /// Like calc, for PobProcess::gear.
    pub fn gear(&self, xml: BuildXml) -> Receiver<Result<Vec<GearSlot>, PobError>> {
        let (reply, answer) = mpsc::channel();
        if let Err(failed) = self.jobs.send(Job::Gear { xml, reply })
            && let Job::Gear { reply, .. } = failed.0
        {
            let _ = reply.send(Err(PobError::WorkerGone));
        }
        answer
    }

    /// Like calc, for PobProcess::slot_mods.
    pub fn slot_mods(&self, item: ItemText) -> Receiver<Result<Vec<String>, PobError>> {
        let (reply, answer) = mpsc::channel();
        if let Err(failed) = self.jobs.send(Job::SlotMods { item, reply })
            && let Job::SlotMods { reply, .. } = failed.0
        {
            let _ = reply.send(Err(PobError::WorkerGone));
        }
        answer
    }
}

fn run_job(paths: &PobPaths, process: &mut Option<PobProcess>, job: Job) {
    match job {
        Job::Calc { xml, reply } => {
            let _ = reply.send(with_pob(paths, process, |pob| pob.calc(&xml)));
        }
        Job::Trial { xml, item, reply } => {
            let _ = reply.send(with_pob(paths, process, |pob| pob.try_item(&xml, &item)));
        }
        Job::SlotItem { xml, slot, reply } => {
            let _ = reply.send(with_pob(paths, process, |pob| pob.slot_item(&xml, &slot)));
        }
        Job::PlainItem { xml, slot, reply } => {
            let _ = reply.send(with_pob(paths, process, |pob| pob.plain_item(&xml, &slot)));
        }
        Job::Gear { xml, reply } => {
            let _ = reply.send(with_pob(paths, process, |pob| pob.gear(&xml)));
        }
        Job::SlotMods { item, reply } => {
            let _ = reply.send(with_pob(paths, process, |pob| pob.slot_mods(&item)));
        }
    }
}

fn with_pob<T>(
    paths: &PobPaths,
    process: &mut Option<PobProcess>,
    ask: impl FnOnce(&mut PobProcess) -> Result<T, PobError>,
) -> Result<T, PobError> {
    let running = match process {
        Some(running) => running,
        None => process.insert(PobProcess::start(paths)?),
    };
    let result = ask(running);
    // Parsing an unreadable item leaves PoB's state unchanged, so the process stays usable.
    if result
        .as_ref()
        .is_err_and(|error| !matches!(error, PobError::UnreadableItem))
    {
        *process = None;
    }
    result
}

impl std::fmt::Debug for Job {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let (kind, xml) = match self {
            Job::Calc { xml, .. } => ("Calc", xml),
            Job::Trial { xml, .. } => ("Trial", xml),
            Job::SlotItem { xml, .. } => ("SlotItem", xml),
            Job::PlainItem { xml, .. } => ("PlainItem", xml),
            Job::Gear { xml, .. } => ("Gear", xml),
            Job::SlotMods { .. } => return f.debug_struct("SlotMods").finish(),
        };
        f.debug_struct(kind)
            .field("xml_len", &xml.as_str().len())
            .finish()
    }
}
