//! Starts programs that live on the user's system, such as `claude`, `git` and editors.
//! Inside a Flatpak sandbox those are out of reach, so they are started through `flatpak-spawn --host`.

use std::{
    path::{Path, PathBuf},
    process::Command,
};

const SPAWN: &str = "flatpak-spawn";

/// True inside a Flatpak sandbox, which always has this file.
pub fn sandboxed() -> bool {
    Path::new("/.flatpak-info").exists()
}

#[derive(Debug, Clone)]
pub struct HostCommand {
    program: String,
    args: Vec<String>,
    env: Vec<(String, String)>,
    cwd: Option<PathBuf>,
    sandboxed: bool,
}

impl HostCommand {
    pub fn new(program: impl Into<String>) -> Self {
        Self::with_mode(program, sandboxed())
    }

    pub fn with_mode(program: impl Into<String>, sandboxed: bool) -> Self {
        Self {
            program: program.into(),
            args: Vec::new(),
            env: Vec::new(),
            cwd: None,
            sandboxed,
        }
    }

    pub fn arg(mut self, arg: impl Into<String>) -> Self {
        self.args.push(arg.into());
        self
    }

    pub fn args<S: Into<String>>(mut self, args: impl IntoIterator<Item = S>) -> Self {
        self.args.extend(args.into_iter().map(Into::into));
        self
    }

    pub fn env(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.env.push((key.into(), value.into()));
        self
    }

    pub fn cwd(mut self, cwd: impl Into<PathBuf>) -> Self {
        self.cwd = Some(cwd.into());
        self
    }

    /// The program and arguments to start. In a sandbox the folder and environment travel as
    /// `flatpak-spawn` options, because the host process inherits neither from this one.
    pub fn argv(&self) -> (String, Vec<String>) {
        if !self.sandboxed {
            return (self.program.clone(), self.args.clone());
        }
        // `--watch-bus` ends the host program when Harbor goes away, so nothing is left running unseen.
        let mut args = vec!["--host".to_string(), "--watch-bus".to_string()];
        if let Some(cwd) = &self.cwd {
            args.push(format!("--directory={}", cwd.display()));
        }
        for (key, value) in &self.env {
            args.push(format!("--env={key}={value}"));
        }
        args.push(self.program.clone());
        args.extend(self.args.iter().cloned());
        (SPAWN.to_string(), args)
    }

    /// Environment to set on the process itself; empty in a sandbox, where `argv` carries it.
    pub fn local_env(&self) -> &[(String, String)] {
        if self.sandboxed {
            &[]
        } else {
            &self.env
        }
    }

    /// Folder to start the process in; none in a sandbox, where `argv` carries it.
    pub fn local_cwd(&self) -> Option<&Path> {
        self.cwd.as_deref().filter(|_| !self.sandboxed)
    }

    pub fn build(&self) -> Command {
        let (program, args) = self.argv();
        let mut command = Command::new(program);
        command.args(args);
        for (key, value) in self.local_env() {
            command.env(key, value);
        }
        if let Some(cwd) = self.local_cwd() {
            command.current_dir(cwd);
        }
        command
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample(sandboxed: bool) -> HostCommand {
        HostCommand::with_mode("claude", sandboxed)
            .args(["--resume", "abc"])
            .env("TERM", "xterm-256color")
            .cwd("/home/me/app")
    }

    #[test]
    fn outside_a_sandbox_the_program_runs_as_it_is() {
        let command = sample(false);
        assert_eq!(
            command.argv(),
            (
                "claude".to_string(),
                vec!["--resume".to_string(), "abc".to_string()]
            )
        );
        assert_eq!(command.local_env().len(), 1);
        assert_eq!(command.local_cwd(), Some(Path::new("/home/me/app")));
    }

    #[test]
    fn inside_a_sandbox_everything_travels_through_flatpak_spawn() {
        let command = sample(true);
        let (program, args) = command.argv();
        assert_eq!(program, "flatpak-spawn");
        assert_eq!(
            args,
            [
                "--host",
                "--watch-bus",
                "--directory=/home/me/app",
                "--env=TERM=xterm-256color",
                "claude",
                "--resume",
                "abc"
            ]
        );
        assert!(command.local_env().is_empty());
        assert_eq!(command.local_cwd(), None);
    }
}
