use harbor_domain::{DiffKind, DiffLine, FileDiff};

const MAX_LINES: usize = 4000;

/// Parses the unified diff `git diff` prints for a single file.
pub fn parse_diff(text: &str) -> FileDiff {
    let mut diff = FileDiff::default();
    let (mut old, mut new) = (0u32, 0u32);
    let mut in_hunk = false;

    for line in text.lines() {
        if line.starts_with("Binary files ") || line == "GIT binary patch" {
            diff.binary = true;
            break;
        }
        if let Some(header) = line.strip_prefix("@@ ") {
            (old, new) = hunk_start(header).unwrap_or((old, new));
            in_hunk = true;
            push(&mut diff, DiffKind::Hunk, None, None, line);
            continue;
        }
        // Everything before the first hunk is file headers.
        if !in_hunk || line.starts_with('\\') {
            continue;
        }
        match line.split_at_checked(1) {
            Some(("+", rest)) => {
                push(&mut diff, DiffKind::Added, None, Some(new), rest);
                diff.added += 1;
                new += 1;
            }
            Some(("-", rest)) => {
                push(&mut diff, DiffKind::Removed, Some(old), None, rest);
                diff.removed += 1;
                old += 1;
            }
            Some((_, rest)) => {
                push(&mut diff, DiffKind::Context, Some(old), Some(new), rest);
                old += 1;
                new += 1;
            }
            None => {
                push(&mut diff, DiffKind::Context, Some(old), Some(new), "");
                old += 1;
                new += 1;
            }
        }
    }
    diff
}

fn push(diff: &mut FileDiff, kind: DiffKind, old: Option<u32>, new: Option<u32>, text: &str) {
    if diff.lines.len() >= MAX_LINES {
        diff.truncated = true;
        return;
    }
    diff.lines.push(DiffLine {
        kind,
        old,
        new,
        text: text.to_string(),
    });
}

/// `-12,5 +14,7 @@ fn name` → (12, 14)
fn hunk_start(header: &str) -> Option<(u32, u32)> {
    let mut parts = header.split(' ');
    let start = |part: &str| part[1..].split(',').next()?.parse().ok();
    Some((start(parts.next()?)?, start(parts.next()?)?))
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "diff --git a/src/a.ts b/src/a.ts
index 111..222 100644
--- a/src/a.ts
+++ b/src/a.ts
@@ -7,4 +7,5 @@ export function f() {
   const hits = search();
-  return hits;
+  if (hits.length) return hits;
+  return fallback();
 }
\\ No newline at end of file
";

    #[test]
    fn numbers_lines_on_both_sides() {
        let diff = parse_diff(SAMPLE);
        let rows: Vec<_> = diff
            .lines
            .iter()
            .map(|l| (l.kind, l.old, l.new, l.text.as_str()))
            .collect();
        assert_eq!(
            rows,
            [
                (
                    DiffKind::Hunk,
                    None,
                    None,
                    "@@ -7,4 +7,5 @@ export function f() {"
                ),
                (
                    DiffKind::Context,
                    Some(7),
                    Some(7),
                    "  const hits = search();"
                ),
                (DiffKind::Removed, Some(8), None, "  return hits;"),
                (
                    DiffKind::Added,
                    None,
                    Some(8),
                    "  if (hits.length) return hits;"
                ),
                (DiffKind::Added, None, Some(9), "  return fallback();"),
                (DiffKind::Context, Some(9), Some(10), "}"),
            ]
        );
        assert_eq!((diff.added, diff.removed), (2, 1));
    }

    #[test]
    fn binary_files_have_no_lines() {
        let diff =
            parse_diff("diff --git a/x.png b/x.png\nBinary files a/x.png and b/x.png differ\n");
        assert!(diff.binary && diff.lines.is_empty());
    }

    #[test]
    fn very_long_diffs_are_cut() {
        let body: String = (0..MAX_LINES + 10)
            .map(|i| format!("+line {i}\n"))
            .collect();
        let diff = parse_diff(&format!("@@ -0,0 +1,{} @@\n{body}", MAX_LINES + 10));
        assert!(diff.truncated);
        assert_eq!(diff.lines.len(), MAX_LINES);
        assert_eq!(diff.added as usize, MAX_LINES + 10);
    }
}
