use super::protocol::{Reply, encode_request, parse_reply};
use super::{BuildStats, PobError, PobPaths};
use crate::build::BuildXml;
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
            Reply::Stats(_) => Err(PobError::Pob("sent stats before it was ready".to_owned())),
        }
    }

    pub fn calc(&mut self, xml: &BuildXml) -> Result<BuildStats, PobError> {
        self.stdin.write_all(encode_request(xml).as_bytes())?;
        self.stdin.flush()?;
        match self.next_reply("the build", CALC_TIMEOUT)? {
            Reply::Stats(stats) => Ok(stats),
            Reply::Error(message) => Err(PobError::Pob(message)),
            Reply::Ready => Err(PobError::Pob("said ready twice".to_owned())),
        }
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

fn spawn(paths: &PobPaths) -> Result<Child, PobError> {
    let utf8_dir = paths.lua_utf8.parent().unwrap_or(&paths.pob_root);
    Command::new(absolute(&paths.luajit)?)
        .arg(absolute(&paths.bridge)?)
        .current_dir(paths.pob_root.join("src"))
        .env("LUA_PATH", LUA_PATH)
        .env("LUA_CPATH", absolute(utf8_dir)?.join("?.so"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .spawn()
        .map_err(PobError::Spawn)
}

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
