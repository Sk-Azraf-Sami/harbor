use std::{
    io::{Read, Write},
    path::PathBuf,
    process::ExitCode,
};

use clap::{Parser, Subcommand};
use harbor_app::{AppError, ExportFormat, SessionService};
use harbor_store::SqliteStore;
use harbor_transcript::FsSessionStore;

/// `println!` that ends the program quietly when the reader has gone away, as in `harbor ls | head`.
macro_rules! say {
    ($($arg:tt)*) => {
        if writeln!(std::io::stdout(), $($arg)*).is_err() {
            std::process::exit(0);
        }
    };
}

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
    /// Print a session as Markdown, JSON or HTML
    Export {
        /// Session id, or the first characters of one
        id: String,
        /// markdown, json or html
        #[arg(long, default_value = "markdown", value_parser = parse_format)]
        format: ExportFormat,
    },
    /// Record a Claude Code hook event read from standard input (run by Harbor's plugin)
    #[command(hide = true)]
    Hook { event: String },
    /// Save plan limits from Claude Code's status line input, then run the user's own status line
    #[command(hide = true)]
    Statusline {
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        rest: Vec<String>,
    },
    /// Find text inside every session
    Search {
        text: String,
        /// Treat the text as a regular expression
        #[arg(long)]
        regex: bool,
    },
}

fn parse_format(text: &str) -> Result<ExportFormat, String> {
    match text {
        "markdown" | "md" => Ok(ExportFormat::Markdown),
        "json" => Ok(ExportFormat::Json),
        "html" => Ok(ExportFormat::Html),
        _ => Err("use markdown, json or html".into()),
    }
}

fn now_unix() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

/// Never fails and never prints: a hook that did either would get in Claude Code's way.
fn hook(event: &str) -> ExitCode {
    const MAX_INPUT_BYTES: u64 = 1 << 20;
    let mut input = String::new();
    let _ = std::io::stdin()
        .take(MAX_INPUT_BYTES)
        .read_to_string(&mut input);
    let _ = harbor_hooks::record(&harbor_hooks::default_dir(), event, &input, now_unix());
    ExitCode::SUCCESS
}

fn projects_dir() -> PathBuf {
    PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".claude/projects")
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    if let Command::Hook { event } = &cli.command {
        return hook(event);
    }
    if let Command::Statusline { rest } = &cli.command {
        let code = harbor_hooks::run_statusline(rest, now_unix());
        return ExitCode::from(u8::try_from(code).unwrap_or(1));
    }
    // Listing, searching and exporting do not need the database; without it they only lose pins and names.
    let marks = SqliteStore::open(&harbor_store::default_path()).or_else(|err| {
        eprintln!("harbor: {err}; carrying on without pins, folders and names");
        SqliteStore::in_memory()
    });
    let marks = match marks {
        Ok(marks) => marks,
        Err(err) => {
            eprintln!("harbor: {err}");
            return ExitCode::FAILURE;
        }
    };
    let sessions = SessionService::new(FsSessionStore::new(projects_dir()), marks);

    let result = match cli.command {
        Command::Hook { .. } | Command::Statusline { .. } => Ok(()),
        Command::Ls { json } => sessions.recent().map(|list| {
            if json {
                say!(
                    "{}",
                    serde_json::to_string_pretty(&list).unwrap_or_default()
                );
                return;
            }
            for s in &list {
                let place = s.details.cwd.as_deref().unwrap_or(&s.project);
                let title = s.details.title.as_deref().unwrap_or("(untitled)");
                let pin = if s.pinned { "*" } else { " " };
                say!("{pin} {}\t{}\t{}", s.id.0, place, title);
            }
        }),
        Command::Usage => sessions.usage().map(|report| {
            say!(
                "{} sessions, {} new tokens, {} cached reads",
                report.sessions,
                report.total.fresh(),
                report.total.cache_read
            );
            for (label, list) in [
                ("By repository", &report.by_repo),
                ("By model", &report.by_model),
            ] {
                say!("\n{label}");
                for bucket in list.iter().take(8) {
                    say!("  {:>12}  {}", bucket.usage.fresh(), bucket.name);
                }
            }
            say!("\nLast days");
            for day in report.days.iter().rev().take(7).rev() {
                say!("  {:>12}  {}", day.usage.fresh(), day.day);
            }
        }),
        Command::Export { id, format } => sessions.recent().and_then(|list| {
            if id.trim().is_empty() {
                return Err(AppError::InvalidReference);
            }
            let mut found = list.iter().filter(|s| s.id.0.starts_with(&id));
            match (found.next(), found.next()) {
                (Some(s), None) => {
                    let text = sessions.export(format, &s.project, &s.id)?;
                    let _ = std::io::stdout().write_all(text.as_bytes());
                    Ok(())
                }
                (None, _) => Err(AppError::NotFound),
                _ => Err(AppError::Ambiguous),
            }
        }),
        Command::Search { text, regex } => sessions.search(&text, regex).map(|hits| {
            for hit in &hits {
                say!(
                    "{}  {}  ({} matches)",
                    hit.session_id.0,
                    hit.title.as_deref().unwrap_or("(untitled)"),
                    hit.total
                );
                for m in &hit.matches {
                    say!("    {}[{}]{}", m.before, m.hit, m.after);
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
