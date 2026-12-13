use super::{BuildStats, PobError, PobPaths, PobProcess};
use crate::build::BuildXml;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;

type CalcReply = Result<BuildStats, PobError>;

struct Job {
    xml: BuildXml,
    reply: Sender<CalcReply>,
}

/// The one owner of the PoB process; other code sends it builds over a channel.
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
                let _ = job.reply.send(run_job(&paths, &mut process, &job.xml));
            }
        });
        Self { jobs }
    }

    /// The answer arrives on the returned channel; a dead worker sends PobError::WorkerGone.
    pub fn calc(&self, xml: BuildXml) -> Receiver<CalcReply> {
        let (reply, answer) = mpsc::channel();
        if let Err(failed) = self.jobs.send(Job { xml, reply }) {
            let _ = failed.0.reply.send(Err(PobError::WorkerGone));
        }
        answer
    }
}

fn run_job(paths: &PobPaths, process: &mut Option<PobProcess>, xml: &BuildXml) -> CalcReply {
    let running = match process {
        Some(running) => running,
        None => process.insert(PobProcess::start(paths)?),
    };
    let result = running.calc(xml);
    if result.is_err() {
        *process = None;
    }
    result
}

impl std::fmt::Debug for Job {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Job")
            .field("xml_len", &self.xml.as_str().len())
            .finish()
    }
}
