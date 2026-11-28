use harbor_domain::{ChangedFile, FileState, GitStatus};

/// Parses `git status --porcelain=v2 --branch`.
pub fn parse_status(text: &str) -> GitStatus {
    let mut status = GitStatus::default();
    for line in text.lines() {
        if let Some(head) = line.strip_prefix("# branch.head ") {
            status.branch = (head != "(detached)").then(|| head.to_string());
        } else if let Some(counts) = line.strip_prefix("# branch.ab ") {
            let mut parts = counts.split(' ');
            status.ahead = count(parts.next());
            status.behind = count(parts.next());
        } else if let Some(file) = changed_file(line) {
            status.files.push(file);
        }
    }
    status
}

fn count(part: Option<&str>) -> u32 {
    part.and_then(|p| p.trim_start_matches(['+', '-']).parse().ok())
        .unwrap_or(0)
}

fn changed_file(line: &str) -> Option<ChangedFile> {
    let (kind, rest) = line.split_once(' ')?;
    // The path is the last field and may contain spaces, so fields before it are counted, not split blindly.
    let (state, path) = match kind {
        "?" => (FileState::Untracked, rest),
        "u" => (FileState::Conflicted, rest.splitn(10, ' ').nth(9)?),
        "1" => (state_of(rest.get(..2)?), rest.splitn(8, ' ').nth(7)?),
        "2" => (
            FileState::Renamed,
            rest.splitn(9, ' ').nth(8)?.split('\t').next()?,
        ),
        _ => return None,
    };
    Some(ChangedFile {
        path: path.to_string(),
        state,
    })
}

fn state_of(xy: &str) -> FileState {
    if xy.contains('A') {
        FileState::Added
    } else if xy.contains('D') {
        FileState::Deleted
    } else {
        FileState::Modified
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "# branch.oid 1234abcd
# branch.head feat/SHOP-128-cart-total
# branch.upstream origin/feat/SHOP-128-cart-total
# branch.ab +2 -1
1 .M N... 100644 100644 100644 aaaa bbbb src/cart/total.ts
1 A. N... 000000 100644 100644 0000 cccc docs/my notes.md
1 .D N... 100644 100644 000000 dddd dddd old.ts
2 R. N... 100644 100644 100644 eeee ffff R100 src/new name.ts\tsrc/old.ts
u UU N... 100644 100644 100644 100644 a b c conflicted file.ts
? test/cartTotal.discount.test.ts
";

    #[test]
    fn reads_branch_and_tracking_counts() {
        let status = parse_status(SAMPLE);
        assert_eq!(status.branch.as_deref(), Some("feat/SHOP-128-cart-total"));
        assert_eq!((status.ahead, status.behind), (2, 1));
    }

    #[test]
    fn reads_every_kind_of_change_with_spaces_in_paths() {
        let files: Vec<_> = parse_status(SAMPLE)
            .files
            .into_iter()
            .map(|f| (f.path, f.state))
            .collect();
        assert_eq!(
            files,
            [
                ("src/cart/total.ts".to_string(), FileState::Modified),
                ("docs/my notes.md".to_string(), FileState::Added),
                ("old.ts".to_string(), FileState::Deleted),
                ("src/new name.ts".to_string(), FileState::Renamed),
                ("conflicted file.ts".to_string(), FileState::Conflicted),
                (
                    "test/cartTotal.discount.test.ts".to_string(),
                    FileState::Untracked
                ),
            ]
        );
    }

    #[test]
    fn a_detached_head_has_no_branch() {
        assert_eq!(parse_status("# branch.head (detached)\n").branch, None);
    }
}
