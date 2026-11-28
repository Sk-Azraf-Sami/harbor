use std::{path::PathBuf, process::ExitCode};

use clap::{Parser, Subcommand};
use harbor_app::SessionService;
use harbor_transcript::FsSessionStore;

#[derive(Parser)]
#[command(
    name = "harbor",
    version,
    about = "Organise and resume Claude Code sessions"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// List sessions, newest first
    Ls {
        #[arg(long)]
        json: bool,
    },
}

fn projects_dir() -> PathBuf {
    PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".claude/projects")
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let sessions = SessionService::new(FsSessionStore::new(projects_dir()));

    match cli.command {
        Command::Ls { json } => match sessions.recent() {
            Ok(list) if json => println!(
                "{}",
                serde_json::to_string_pretty(&list).unwrap_or_default()
            ),
            Ok(list) => list
                .iter()
                .for_each(|s| println!("{}\t{}", s.id.0, s.project)),
            Err(err) => {
                eprintln!("harbor: {err}");
                return ExitCode::FAILURE;
            }
        },
    }
    ExitCode::SUCCESS
}
