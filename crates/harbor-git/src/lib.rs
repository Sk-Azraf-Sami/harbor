mod diff;
mod porcelain;

use std::{
    path::{Component, Path},
    process::Command,
};

use harbor_app::{ports::Git, AppError};
use harbor_domain::{FileDiff, GitStatus};

pub use diff::parse_diff;
pub use porcelain::parse_status;

/// Runs the user's own `git`, so results match what they see in their terminal.
#[derive(Default)]
pub struct CliGit;

impl Git for CliGit {
    fn status(&self, folder: &Path) -> Result<Option<GitStatus>, AppError> {
        if !folder.is_dir() {
            return Ok(None);
        }
        let output = Command::new("git")
            .arg("-C")
            .arg(folder)
            .args([
                "status",
                "--porcelain=v2",
                "--branch",
                "--untracked-files=all",
            ])
            // Harbor only looks; it must never take the index lock away from a running session.
            .env("GIT_OPTIONAL_LOCKS", "0")
            .output()
            .map_err(|e| AppError::Git(e.to_string()))?;
        if !output.status.success() {
            return Ok(None);
        }
        Ok(Some(parse_status(&String::from_utf8_lossy(&output.stdout))))
    }

    fn diff(&self, folder: &Path, file: &str) -> Result<FileDiff, AppError> {
        // The path comes from the UI: it must stay inside the folder and must not be read as an option.
        let inside = Path::new(file)
            .components()
            .all(|part| matches!(part, Component::Normal(_)));
        if file.is_empty() || !inside {
            return Err(AppError::InvalidReference);
        }
        let run = |args: &[&str]| {
            Command::new("git")
                .arg("-C")
                .arg(folder)
                .args(args)
                .arg("--")
                .arg(file)
                .env("GIT_OPTIONAL_LOCKS", "0")
                .output()
                .map_err(|e| AppError::Git(e.to_string()))
        };
        let tracked = run(&["diff", "--no-color", "--no-ext-diff", "HEAD"])?;
        let text = if tracked.status.success() && !tracked.stdout.is_empty() {
            tracked.stdout
        } else {
            // Untracked files, and repositories with no commit yet, are shown as all new.
            run(&[
                "diff",
                "--no-color",
                "--no-ext-diff",
                "--no-index",
                "/dev/null",
            ])?
            .stdout
        };
        Ok(parse_diff(&String::from_utf8_lossy(&text)))
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use harbor_domain::FileState;

    use super::*;

    fn git(folder: &Path, args: &[&str]) {
        let ok = Command::new("git")
            .arg("-C")
            .arg(folder)
            .args(args)
            .output()
            .unwrap()
            .status
            .success();
        assert!(ok, "git {args:?}");
    }

    #[test]
    fn a_plain_folder_has_no_status() {
        let folder = std::env::temp_dir().join(format!("harbor-git-plain-{}", std::process::id()));
        fs::create_dir_all(&folder).unwrap();
        let status = CliGit.status(&folder).unwrap();
        fs::remove_dir_all(&folder).unwrap();
        assert!(status.is_none());
    }

    #[test]
    fn diff_refuses_paths_outside_the_folder() {
        for file in ["../secret", "/etc/passwd", "", "--output=x", "a/../../b"] {
            let got = CliGit.diff(Path::new("/tmp"), file);
            let refused = matches!(got, Err(AppError::InvalidReference));
            // A leading dash is a normal file name once it follows `--`, so it is allowed through.
            assert_eq!(refused, file != "--output=x", "{file}");
        }
    }

    #[test]
    fn diffs_tracked_and_new_files() {
        let folder = std::env::temp_dir().join(format!("harbor-git-diff-{}", std::process::id()));
        fs::create_dir_all(&folder).unwrap();
        git(&folder, &["init", "-q", "-b", "trunk"]);
        git(&folder, &["config", "user.email", "t@example.com"]);
        git(&folder, &["config", "user.name", "t"]);
        fs::write(folder.join("a.txt"), "one\ntwo\n").unwrap();
        git(&folder, &["add", "a.txt"]);
        git(&folder, &["commit", "-q", "-m", "first"]);
        fs::write(folder.join("a.txt"), "one\nTWO\n").unwrap();
        fs::write(folder.join("new.txt"), "fresh\n").unwrap();

        let changed = CliGit.diff(&folder, "a.txt").unwrap();
        let fresh = CliGit.diff(&folder, "new.txt").unwrap();
        fs::remove_dir_all(&folder).unwrap();

        assert_eq!((changed.added, changed.removed), (1, 1));
        assert_eq!((fresh.added, fresh.removed), (1, 0));
    }

    #[test]
    fn reads_a_real_repository() {
        let folder = std::env::temp_dir().join(format!("harbor-git-repo-{}", std::process::id()));
        fs::create_dir_all(&folder).unwrap();
        git(&folder, &["init", "-q", "-b", "trunk"]);
        fs::write(folder.join("new file.txt"), "x").unwrap();

        let status = CliGit.status(&folder).unwrap().unwrap();
        fs::remove_dir_all(&folder).unwrap();

        assert_eq!(status.branch.as_deref(), Some("trunk"));
        assert_eq!(status.files.len(), 1);
        assert_eq!(
            (status.files[0].path.as_str(), status.files[0].state),
            ("new file.txt", FileState::Untracked)
        );
    }
}
