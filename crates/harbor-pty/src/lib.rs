use std::{
    collections::HashMap,
    io::{Read, Write},
    path::PathBuf,
    sync::{
        atomic::{AtomicU64, Ordering},
        Mutex,
    },
    thread,
};

use harbor_host::HostCommand;
use portable_pty::{native_pty_system, Child, CommandBuilder, MasterPty, PtySize};

#[derive(Debug, thiserror::Error)]
pub enum PtyError {
    #[error("could not start the terminal: {0}")]
    Spawn(String),
    #[error("terminal is no longer open")]
    Closed,
    #[error("terminal I/O failed: {0}")]
    Io(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TerminalId(pub u64);

pub struct Spawn {
    pub program: String,
    pub args: Vec<String>,
    pub cwd: Option<PathBuf>,
    pub cols: u16,
    pub rows: u16,
}

pub enum Event {
    Output(Vec<u8>),
    Exit,
}

struct Terminal {
    master: Box<dyn MasterPty + Send>,
    writer: Box<dyn Write + Send>,
    child: Box<dyn Child + Send + Sync>,
}

#[derive(Default)]
pub struct Terminals {
    next: AtomicU64,
    open: Mutex<HashMap<TerminalId, Terminal>>,
}

fn size(cols: u16, rows: u16) -> PtySize {
    PtySize {
        cols: cols.max(2),
        rows: rows.max(2),
        pixel_width: 0,
        pixel_height: 0,
    }
}

impl Terminals {
    pub fn spawn(
        &self,
        spawn: Spawn,
        on_event: impl Fn(Event) + Send + 'static,
    ) -> Result<TerminalId, PtyError> {
        let fail = |e: &dyn std::fmt::Display| PtyError::Spawn(e.to_string());
        let pair = native_pty_system()
            .openpty(size(spawn.cols, spawn.rows))
            .map_err(|e| fail(&e))?;

        let mut host = HostCommand::new(&spawn.program)
            .args(spawn.args)
            .env("TERM", "xterm-256color");
        if let Some(cwd) = spawn.cwd {
            host = host.cwd(cwd);
        }
        let (program, args) = host.argv();
        let mut command = CommandBuilder::new(program);
        command.args(args);
        for (key, value) in host.local_env() {
            command.env(key, value);
        }
        if let Some(cwd) = host.local_cwd() {
            command.cwd(cwd);
        }
        let child = pair.slave.spawn_command(command).map_err(|e| fail(&e))?;
        // The child keeps its own handle; holding ours open would stop the reader ever seeing end-of-file.
        drop(pair.slave);

        let mut reader = pair.master.try_clone_reader().map_err(|e| fail(&e))?;
        let writer = pair.master.take_writer().map_err(|e| fail(&e))?;

        thread::spawn(move || {
            let mut buffer = [0u8; 8192];
            loop {
                match reader.read(&mut buffer) {
                    Ok(0) | Err(_) => break,
                    Ok(n) => on_event(Event::Output(buffer[..n].to_vec())),
                }
            }
            on_event(Event::Exit);
        });

        let id = TerminalId(self.next.fetch_add(1, Ordering::Relaxed) + 1);
        self.lock().insert(
            id,
            Terminal {
                master: pair.master,
                writer,
                child,
            },
        );
        Ok(id)
    }

    pub fn write(&self, id: TerminalId, data: &[u8]) -> Result<(), PtyError> {
        let mut open = self.lock();
        let terminal = open.get_mut(&id).ok_or(PtyError::Closed)?;
        terminal
            .writer
            .write_all(data)
            .and_then(|()| terminal.writer.flush())
            .map_err(|e| PtyError::Io(e.to_string()))
    }

    pub fn resize(&self, id: TerminalId, cols: u16, rows: u16) -> Result<(), PtyError> {
        let open = self.lock();
        let terminal = open.get(&id).ok_or(PtyError::Closed)?;
        terminal
            .master
            .resize(size(cols, rows))
            .map_err(|e| PtyError::Io(e.to_string()))
    }

    pub fn close(&self, id: TerminalId) {
        if let Some(mut terminal) = self.lock().remove(&id) {
            let _ = terminal.child.kill();
        }
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, HashMap<TerminalId, Terminal>> {
        self.open
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

impl Drop for Terminals {
    fn drop(&mut self) {
        for (_, mut terminal) in self.lock().drain() {
            let _ = terminal.child.kill();
        }
    }
}

/// Finds a program the way the user's terminal would. Apps started from the desktop get a short `PATH`
/// that misses tools installed by version managers, so the login shell is asked as a fallback.
pub fn locate(program: &str) -> Option<PathBuf> {
    // In a sandbox this process's own PATH says nothing about the host, so only the host's shell is asked.
    let on_path = std::env::var_os("PATH")
        .filter(|_| !harbor_host::sandboxed())
        .and_then(|paths| {
            std::env::split_paths(&paths)
                .map(|dir| dir.join(program))
                .find(|candidate| candidate.is_file())
        });
    on_path.or_else(|| {
        let shell = std::env::var("SHELL").unwrap_or_else(|_| "sh".into());
        let found = HostCommand::new(shell)
            .args(["-lic".to_string(), format!("command -v {program}")])
            .build()
            .stdin(std::process::Stdio::null())
            .output()
            .ok()?;
        let path = String::from_utf8_lossy(&found.stdout)
            .lines()
            .last()?
            .trim()
            .to_string();
        path.starts_with('/').then(|| PathBuf::from(path))
    })
}

#[cfg(test)]
mod tests {
    use std::{sync::mpsc, time::Duration};

    use super::*;

    fn run(script: &str) -> (Terminals, TerminalId, mpsc::Receiver<Event>) {
        let (tx, rx) = mpsc::channel();
        let terminals = Terminals::default();
        let spawn = Spawn {
            program: "sh".into(),
            args: vec!["-c".into(), script.into()],
            cwd: None,
            cols: 80,
            rows: 24,
        };
        let id = terminals
            .spawn(spawn, move |event| drop(tx.send(event)))
            .unwrap();
        (terminals, id, rx)
    }

    fn output_until_exit(rx: &mpsc::Receiver<Event>) -> String {
        let mut bytes = Vec::new();
        while let Ok(Event::Output(chunk)) = rx.recv_timeout(Duration::from_secs(5)) {
            bytes.extend(chunk);
        }
        String::from_utf8_lossy(&bytes).into_owned()
    }

    #[test]
    fn locate_finds_a_standard_program() {
        assert!(locate("sh").is_some_and(|p| p.is_absolute()));
    }

    #[test]
    fn reports_output_then_exit() {
        let (_terminals, _id, rx) = run("printf harbor-ok");
        assert!(output_until_exit(&rx).contains("harbor-ok"));
    }

    #[test]
    fn input_reaches_the_program() {
        let (terminals, id, rx) = run("read line; printf 'got:%s' \"$line\"");
        terminals.write(id, b"ping\n").unwrap();
        assert!(output_until_exit(&rx).contains("got:ping"));
    }

    #[test]
    fn closed_terminals_reject_input() {
        let (terminals, id, _rx) = run("sleep 30");
        terminals.close(id);
        assert!(matches!(terminals.write(id, b"x"), Err(PtyError::Closed)));
    }
}
