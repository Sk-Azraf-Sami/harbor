use std::{path::PathBuf, process::ExitCode};

use clap::{Parser, Subcommand};
use harbor_app::SessionService;
use harbor_store::SqliteStore;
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
    /// Token totals by day, repository and model
    Usage,
    /// Find text inside every session
    Search {
        text: String,
        /// Treat the text as a regular expression
        #[arg(long)]
        regex: bool,
    },
}

fn projects_dir() -> PathBuf {
    PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".claude/projects")
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let marks = match SqliteStore::open(&harbor_store::default_path()) {
        Ok(marks) => marks,
        Err(err) => {
            eprintln!("harbor: {err}");
            return ExitCode::FAILURE;
        }
    };
    let sessions = SessionService::new(FsSessionStore::new(projects_dir()), marks);

    let result = match cli.command {
        Command::Ls { json } => sessions.recent().map(|list| {
            if json {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&list).unwrap_or_default()
                );
                return;
            }
            for s in &list {
                let place = s.details.cwd.as_deref().unwrap_or(&s.project);
                let title = s.details.title.as_deref().unwrap_or("(untitled)");
                let pin = if s.pinned { "*" } else { " " };
                println!("{pin} {}\t{}\t{}", s.id.0, place, title);
            }
        }),
        Command::Usage => sessions.usage().map(|report| {
            println!(
                "{} sessions, {} new tokens, {} cached reads",
                report.sessions,
                report.total.fresh(),
                report.total.cache_read
            );
            for (label, list) in [
                ("By repository", &report.by_repo),
                ("By model", &report.by_model),
            ] {
                println!("\n{label}");
                for bucket in list.iter().take(8) {
                    println!("  {:>12}  {}", bucket.usage.fresh(), bucket.name);
                }
            }
            println!("\nLast days");
            for day in report.days.iter().rev().take(7).rev() {
                println!("  {:>12}  {}", day.usage.fresh(), day.day);
            }
        }),
        Command::Search { text, regex } => sessions.search(&text, regex).map(|hits| {
            for hit in &hits {
                println!(
                    "{}  {}  ({} matches)",
                    hit.session_id.0,
                    hit.title.as_deref().unwrap_or("(untitled)"),
                    hit.total
                );
                for m in &hit.matches {
                    println!("    {}[{}]{}", m.before, m.hit, m.after);
                }
            }
        }),
    };
    if let Err(err) = result {
        eprintln!("harbor: {err}");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}
