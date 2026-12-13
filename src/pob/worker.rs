use super::{BuildStats, ItemTrial, PobError, PobPaths, PobProcess};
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
        reply: Sender<Result<Option<ItemText>, PobError>>,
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
    ) -> Receiver<Result<Option<ItemText>, PobError>> {
        let (reply, answer) = mpsc::channel();
        if let Err(failed) = self.jobs.send(Job::SlotItem { xml, slot, reply })
            && let Job::SlotItem { reply, .. } = failed.0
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
    if let Err(error) = &result
        && pob_is_broken(error)
    {
        *process = None;
    }
    result
}

/// PobError::Pob is bad input to a healthy PoB, so only the other errors restart it.
fn pob_is_broken(error: &PobError) -> bool {
    !matches!(error, PobError::Pob(_))
}

impl std::fmt::Debug for Job {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let (kind, xml) = match self {
            Job::Calc { xml, .. } => ("Calc", xml),
            Job::Trial { xml, .. } => ("Trial", xml),
            Job::SlotItem { xml, .. } => ("SlotItem", xml),
        };
        f.debug_struct(kind)
            .field("xml_len", &xml.as_str().len())
            .finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pob_rejecting_an_item_keeps_pob_running() {
        assert!(!pob_is_broken(&PobError::Pob("bad item".to_owned())));
    }

    #[test]
    fn pob_exiting_restarts_pob() {
        assert!(pob_is_broken(&PobError::Exited));
    }
}
