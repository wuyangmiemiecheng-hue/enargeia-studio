//! One private process per request. Never forward raw API output or stderr into logs.
use serde_json::Value;
use std::{
    io::{BufRead, BufReader, Read, Write},
    process::{Child, ChildStdin, Command, Stdio},
    sync::mpsc::{self, Receiver, RecvTimeoutError},
    thread,
    time::Duration,
};

pub fn hidden(cmd: &mut Command) -> &mut Command {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000);
    }
    cmd.stderr(Stdio::null())
        .stdout(Stdio::piped())
        .stdin(Stdio::piped())
}

pub struct Process {
    child: Child,
    input: Option<ChildStdin>,
    graceful: bool,
    messages: Receiver<Value>,
}

impl Process {
    pub fn start(cmd: &mut Command) -> Result<Self, String> {
        let mut child = hidden(cmd)
            .spawn()
            .map_err(|_| "Local agent could not start")?;
        let input = child.stdin.take().ok_or("Missing input")?;
        let out = child.stdout.take().ok_or("Missing output")?;
        let (send, messages) = mpsc::sync_channel(256);
        thread::spawn(move || {
            let mut reader = BufReader::new(out);
            let mut line = vec![];
            loop {
                line.clear();
                if reader
                    .by_ref()
                    .take(16 * 1024 * 1024)
                    .read_until(b'\n', &mut line)
                    .unwrap_or(0)
                    == 0
                    || line.len() >= 16 * 1024 * 1024
                {
                    break;
                }
                if let Ok(item) = serde_json::from_slice(&line) {
                    if send.send(item).is_err() {
                        break;
                    }
                }
            }
        });
        Ok(Self {
            child,
            input: Some(input),
            graceful: false,
            messages,
        })
    }
    pub fn send(&mut self, item: Value) -> Result<(), String> {
        writeln!(self.input.as_mut().ok_or("Agent input closed")?, "{item}")
            .map_err(|_| "Agent input disconnected".into())
    }
    pub fn graceful_on_drop(&mut self) {
        self.graceful = true;
    }
    pub fn receive(&self, timeout: Duration) -> Result<Option<Value>, String> {
        match self.messages.recv_timeout(timeout) {
            Ok(v) => Ok(Some(v)),
            Err(RecvTimeoutError::Timeout) => Ok(None),
            Err(_) => Err("Agent disconnected".into()),
        }
    }
    pub fn wait(&self, seconds: u64) -> Result<Value, String> {
        self.receive(Duration::from_secs(seconds))?
            .ok_or_else(|| "Agent timeout".into())
    }
}
impl Drop for Process {
    fn drop(&mut self) {
        drop(self.input.take());
        // An App Server owning a thread must be allowed to flush its journal
        // and release the writer. Never signal other clients or wait forever.
        if self.graceful {
            for _ in 0..90 {
                match self.child.try_wait() {
                    Ok(Some(_)) => return,
                    Ok(None) => thread::sleep(Duration::from_millis(20)),
                    Err(_) => break,
                }
            }
        }
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
