mod diff;
mod porcelain;

use std::{
    path::{Component, Path, PathBuf},
    process::Command,
};

use harbor_app::{
    ports::{FileVersions, Git},
    AppError,
};
use harbor_domain::{FileDiff, GitStatus};

pub use diff::parse_diff;
pub use porcelain::parse_status;

const MAX_FILE_BYTES: usize = 8 * 1024 * 1024;

/// The path comes from the UI: it must stay inside the folder and must not be read as an option.
fn check_relative(file: &str) -> Result<(), AppError> {
    let inside = Path::new(file)
        .components()
        .all(|part| matches!(part, Component::Normal(_)));
    if file.is_empty() || !inside {
        return Err(AppError::InvalidReference);
    }
    Ok(())
}

/// Harbor only looks, so every call gives up git's optional locks: it must never take the index lock
/// away from a running session.
fn git_command() -> Command {
    let mut command = harbor_host::HostCommand::new("git").build();
    command.arg("--no-optional-locks");
    command
}

/// Runs the user's own `git`, so results match what they see in their terminal.
#[derive(Default)]
pub struct CliGit;

impl Git for CliGit {
    fn status(&self, folder: &Path) -> Result<Option<GitStatus>, AppError> {
        if !folder.is_dir() {
            return Ok(None);
        }
        let output = git_command()
            .arg("-C")
            .arg(folder)
            .args([
                "status",
                "--porcelain=v2",
                "--branch",
                "--untracked-files=all",
            ])
            .output()
            .map_err(|e| AppError::Git(e.to_string()))?;
        if !output.status.success() {
            return Ok(None);
        }
        Ok(Some(parse_status(&String::from_utf8_lossy(&output.stdout))))
    }

    fn diff(&self, folder: &Path, file: &str) -> Result<FileDiff, AppError> {
        check_relative(file)?;
        let run = |args: &[&str]| {
            git_command()
                .arg("-C")
                .arg(folder)
                .args(args)
                .arg("--")
                .arg(file)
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

    fn versions(&self, folder: &Path, file: &str) -> Result<FileVersions, AppError> {
        check_relative(file)?;
        let head = git_command()
            .arg("-C")
            .arg(folder)
            .arg("show")
            // `./` makes the path relative to the folder even when the folder is not the repository root.
            .arg(format!("HEAD:./{file}"))
            .output()
            .map_err(|e| AppError::Git(e.to_string()))?;
        let before = head
            .status
            .success()
            .then_some(head.stdout)
            .filter(|b| b.len() <= MAX_FILE_BYTES);

        // A symlink inside the folder could point anywhere, so the resolved path is checked as well.
        let root = folder.canonicalize().map_err(|_| AppError::NotFound)?;
        let after = root
            .join(file)
            .canonicalize()
            .ok()
            .filter(|path| path.starts_with(&root) && path.is_file())
            .and_then(|path| std::fs::read(path).ok())
            .filter(|b| b.len() <= MAX_FILE_BYTES);
        Ok(FileVersions { before, after })
    }

    fn add_worktree(&self, repository: &Path, branch: &str) -> Result<PathBuf, AppError> {
        let valid = git_command()
            .args(["check-ref-format", "--branch", branch])
            .output();
        if branch.starts_with('-') || !valid.is_ok_and(|o| o.status.success()) {
            return Err(AppError::Git(format!(
                "“{branch}” is not a valid branch name"
            )));
        }
        let name = repository
            .file_name()
            .ok_or(AppError::InvalidReference)?
            .to_string_lossy();
        let slug: String = branch
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
            .collect();
        let folder = repository.with_file_name(format!("{name}-{slug}"));
        if folder.exists() {
            return Err(AppError::Git(format!(
                "{} already exists",
                folder.display()
            )));
        }
        let output = git_command()
            .arg("-C")
            .arg(repository)
            .args(["worktree", "add", "-b", branch])
            .arg(&folder)
            .output()
            .map_err(|e| AppError::Git(e.to_string()))?;
        if !output.status.success() {
            return Err(AppError::Git(
                String::from_utf8_lossy(&output.stderr).trim().to_string(),
            ));
        }
        Ok(folder)
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use harbor_domain::FileState;

    use super::*;

    fn git(folder: &Path, args: &[&str]) {
        let ok = git_command()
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
    fn adds_a_worktree_beside_the_repository() {
        let base = std::env::temp_dir().join(format!("harbor-git-wt-{}", std::process::id()));
        let repo = base.join("app");
        fs::create_dir_all(&repo).unwrap();
        git(&repo, &["init", "-q", "-b", "trunk"]);
        git(&repo, &["config", "user.email", "t@example.com"]);
        git(&repo, &["config", "user.name", "t"]);
        fs::write(repo.join("a.txt"), "one").unwrap();
        git(&repo, &["add", "a.txt"]);
        git(&repo, &["commit", "-q", "-m", "first"]);

        let made = CliGit.add_worktree(&repo, "feat/new-task");
        let again = CliGit.add_worktree(&repo, "feat/new-task");
        let bad = CliGit.add_worktree(&repo, "--force");
        let has_file = made
            .as_ref()
            .is_ok_and(|folder| folder.join("a.txt").is_file());
        fs::remove_dir_all(&base).unwrap();

        assert_eq!(made.unwrap(), base.join("app-feat-new-task"));
        assert!(has_file);
        assert!(again.is_err() && bad.is_err());
    }

    #[test]
    fn versions_gives_committed_and_current_contents() {
        let base = std::env::temp_dir().join(format!("harbor-git-ver-{}", std::process::id()));
        let folder = base.join("repo");
        fs::create_dir_all(&folder).unwrap();
        fs::write(base.join("outside.txt"), "secret").unwrap();
        git(&folder, &["init", "-q", "-b", "trunk"]);
        git(&folder, &["config", "user.email", "t@example.com"]);
        git(&folder, &["config", "user.name", "t"]);
        fs::write(folder.join("a.bin"), [1u8, 2, 3]).unwrap();
        git(&folder, &["add", "a.bin"]);
        git(&folder, &["commit", "-q", "-m", "first"]);
        fs::write(folder.join("a.bin"), [9u8]).unwrap();
        fs::write(folder.join("new.bin"), [7u8]).unwrap();
        std::os::unix::fs::symlink(base.join("outside.txt"), folder.join("link")).unwrap();

        let changed = CliGit.versions(&folder, "a.bin").unwrap();
        let fresh = CliGit.versions(&folder, "new.bin").unwrap();
        let escaped = CliGit.versions(&folder, "link").unwrap();
        let refused = CliGit.versions(&folder, "../outside.txt");
        fs::remove_dir_all(&base).unwrap();

        assert_eq!(
            changed,
            FileVersions {
                before: Some(vec![1, 2, 3]),
                after: Some(vec![9])
            }
        );
        assert_eq!(
            fresh,
            FileVersions {
                before: None,
                after: Some(vec![7])
            }
        );
        assert_eq!(escaped.after, None);
        assert!(matches!(refused, Err(AppError::InvalidReference)));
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
