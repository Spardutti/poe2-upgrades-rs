use super::protocol::{
    Reply, encode_gear_request, encode_plain_item_request, encode_request,
    encode_slot_item_request, encode_slot_mods_request, encode_trial_request, parse_reply,
};
use super::{BuildStats, GearSlot, ItemTrial, PobError, PobPaths, SlotItem};
use crate::build::{BuildXml, ItemText};
use std::env::consts::DLL_EXTENSION;
use std::io::{BufRead, BufReader, Write};
use std::path::absolute;
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::thread;
use std::time::Duration;

const STARTUP_TIMEOUT: Duration = Duration::from_secs(90);
const CALC_TIMEOUT: Duration = Duration::from_secs(30);
const LUA_PATH: &str = "./?.lua;../runtime/lua/?.lua;../runtime/lua/?/init.lua";

/// A running LuaJIT child with PoB loaded. Killed on drop.
#[derive(Debug)]
pub struct PobProcess {
    child: Child,
    stdin: ChildStdin,
    lines: Receiver<String>,
}

impl PobProcess {
    /// Spawns LuaJIT on the bridge from PoB's src dir and waits for its ready line.
    pub fn start(paths: &PobPaths) -> Result<Self, PobError> {
        paths.check()?;
        let mut child = spawn(paths)?;
        let stdin = child.stdin.take().expect("stdin is piped in spawn");
        let stdout = child.stdout.take().expect("stdout is piped in spawn");
        let mut process = Self {
            child,
            stdin,
            lines: read_lines(stdout),
        };
        match process.next_reply("startup", STARTUP_TIMEOUT)? {
            Reply::Ready => Ok(process),
            Reply::Error(message) => Err(PobError::Pob(message)),
            Reply::Stats(_)
            | Reply::Trial(_)
            | Reply::SlotItem(_)
            | Reply::Gear(_)
            | Reply::SlotMods(_)
            | Reply::UnreadableItem => {
                Err(PobError::Pob("answered before it was ready".to_owned()))
            }
        }
    }

    pub fn calc(&mut self, xml: &BuildXml) -> Result<BuildStats, PobError> {
        match self.ask(&encode_request(xml), "the build")? {
            Reply::Stats(stats) => Ok(stats),
            other => Err(unexpected(other)),
        }
    }

    /// Stats before, and with the item in each slot it fits; the build itself never changes.
    pub fn try_item(&mut self, xml: &BuildXml, item: &ItemText) -> Result<ItemTrial, PobError> {
        match self.ask(&encode_trial_request(xml, item), "the item trial")? {
            Reply::Trial(trial) => Ok(trial),
            Reply::UnreadableItem => Err(PobError::UnreadableItem),
            other => Err(unexpected(other)),
        }
    }

    /// The item the build wears in slot, e.g. "Ring 1"; None when the slot is empty.
    pub fn slot_item(&mut self, xml: &BuildXml, slot: &str) -> Result<Option<SlotItem>, PobError> {
        match self.ask(&encode_slot_item_request(xml, slot), "the slot item")? {
            Reply::SlotItem(item) => Ok(item),
            other => Err(unexpected(other)),
        }
    }

    /// A blank rare on the best base this character can wear in slot; None for weapons, flasks and charms.
    pub fn plain_item(&mut self, xml: &BuildXml, slot: &str) -> Result<Option<SlotItem>, PobError> {
        match self.ask(&encode_plain_item_request(xml, slot), "the plain item")? {
            Reply::SlotItem(item) => Ok(item),
            other => Err(unexpected(other)),
        }
    }

    /// Every slot the build has, filled or empty, from one load of the build.
    pub fn gear(&mut self, xml: &BuildXml) -> Result<Vec<GearSlot>, PobError> {
        match self.ask(&encode_gear_request(xml), "the gear")? {
            Reply::Gear(gear) => Ok(gear),
            other => Err(unexpected(other)),
        }
    }

    /// The mod lines that can roll on item's base, one per mod group.
    pub fn slot_mods(&mut self, item: &ItemText) -> Result<Vec<String>, PobError> {
        match self.ask(&encode_slot_mods_request(item), "the slot mods")? {
            Reply::SlotMods(lines) => Ok(lines),
            other => Err(unexpected(other)),
        }
    }

    fn ask(&mut self, request: &str, what: &'static str) -> Result<Reply, PobError> {
        self.stdin.write_all(request.as_bytes())?;
        self.stdin.flush()?;
        self.next_reply(what, CALC_TIMEOUT)
    }

    fn next_reply(&mut self, what: &'static str, after: Duration) -> Result<Reply, PobError> {
        match self.lines.recv_timeout(after) {
            Ok(line) => parse_reply(&line),
            Err(RecvTimeoutError::Timeout) => {
                let _ = self.child.kill();
                Err(PobError::Timeout { what, after })
            }
            Err(RecvTimeoutError::Disconnected) => Err(PobError::Exited),
        }
    }
}

impl Drop for PobProcess {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn unexpected(reply: Reply) -> PobError {
    match reply {
        Reply::Error(message) => PobError::Pob(message),
        Reply::Ready => PobError::Pob("said ready twice".to_owned()),
        Reply::Stats(_)
        | Reply::Trial(_)
        | Reply::SlotItem(_)
        | Reply::Gear(_)
        | Reply::SlotMods(_)
        | Reply::UnreadableItem => PobError::Pob("answered a different request".to_owned()),
    }
}

fn spawn(paths: &PobPaths) -> Result<Child, PobError> {
    let utf8_dir = paths.lua_utf8.parent().unwrap_or(&paths.pob_root);
    let mut command = Command::new(absolute(&paths.luajit)?);
    command
        .arg(absolute(&paths.bridge)?)
        .current_dir(paths.pob_root.join("src"))
        .env("LUA_PATH", LUA_PATH)
        .env(
            "LUA_CPATH",
            absolute(utf8_dir)?.join(format!("?.{DLL_EXTENSION}")),
        )
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit());
    hide_console(&mut command);
    command.spawn().map_err(PobError::Spawn)
}

#[cfg(windows)]
fn hide_console(command: &mut Command) {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    command.creation_flags(CREATE_NO_WINDOW);
}

#[cfg(not(windows))]
fn hide_console(_command: &mut Command) {}

fn read_lines(stdout: ChildStdout) -> Receiver<String> {
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || {
        for line in BufReader::new(stdout).lines().map_while(Result::ok) {
            if sender.send(line).is_err() {
                return;
            }
        }
    });
    receiver
}
