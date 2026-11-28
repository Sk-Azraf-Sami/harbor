mod porcelain;

use std::{path::Path, process::Command};

use harbor_app::{ports::Git, AppError};
use harbor_domain::GitStatus;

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
