use std::{fs, path::Path};

use harbor_domain::{MemoryFile, MemoryScope, Session};

const MAX_BYTES: u64 = 256 * 1024;
const BYTES_PER_TOKEN: usize = 4;

/// `claude_dir` is `~/.claude`.
pub fn read_memory(claude_dir: &Path, session: Option<&Session>) -> Vec<MemoryFile> {
    let mut files = Vec::new();
    add(
        &mut files,
        MemoryScope::Central,
        &claude_dir.join("CLAUDE.md"),
    );
    add_folder(&mut files, MemoryScope::Central, &claude_dir.join("rules"));

    if let Some(session) = session {
        if let Some(cwd) = session.details.cwd.as_deref().map(Path::new) {
            for name in ["CLAUDE.md", "CLAUDE.local.md", ".claude/CLAUDE.md"] {
                add(&mut files, MemoryScope::Local, &cwd.join(name));
            }
            add_folder(&mut files, MemoryScope::Local, &cwd.join(".claude/rules"));
        }
        add_folder(
            &mut files,
            MemoryScope::Local,
            &claude_dir
                .join("projects")
                .join(&session.project)
                .join("memory"),
        );
    }
    files
}

fn add_folder(files: &mut Vec<MemoryFile>, scope: MemoryScope, folder: &Path) {
    let Ok(entries) = fs::read_dir(folder) else {
        return;
    };
    let mut paths: Vec<_> = entries.flatten().map(|e| e.path()).collect();
    paths.sort();
    for path in paths
        .iter()
        .filter(|p| p.extension().is_some_and(|e| e == "md"))
    {
        add(files, scope, path);
    }
}

fn add(files: &mut Vec<MemoryFile>, scope: MemoryScope, path: &Path) {
    let small = fs::metadata(path).is_ok_and(|m| m.is_file() && m.len() <= MAX_BYTES);
    let Some(content) = small.then(|| fs::read_to_string(path).ok()).flatten() else {
        return;
    };
    files.push(MemoryFile {
        scope,
        name: path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned(),
        path: path.to_string_lossy().into_owned(),
        tokens: content.len().div_ceil(BYTES_PER_TOKEN) as u32,
        content,
    });
}

#[cfg(test)]
mod tests {
    use harbor_domain::{SessionDetails, SessionId};

    use super::*;

    #[test]
    fn finds_central_and_local_files_in_a_stable_order() {
        let base = std::env::temp_dir().join(format!("harbor-memory-{}", std::process::id()));
        let claude = base.join(".claude");
        let project = base.join("app");
        for (path, text) in [
            (claude.join("CLAUDE.md"), "global rules"),
            (claude.join("rules/b.md"), "b"),
            (claude.join("rules/a.md"), "a"),
            (claude.join("rules/skip.txt"), "no"),
            (claude.join("projects/-app/memory/note.md"), "remembered"),
            (project.join("CLAUDE.md"), "project guide"),
            (project.join(".claude/rules/testing.md"), "tests"),
        ] {
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, text).unwrap();
        }
        let session = Session {
            id: SessionId("s".into()),
            project: "-app".into(),
            updated_unix: None,
            pinned: false,
            archived: false,
            renamed: false,
            folder_id: None,
            details: SessionDetails {
                cwd: Some(project.to_string_lossy().into_owned()),
                ..Default::default()
            },
        };

        let central: Vec<_> = read_memory(&claude, None)
            .into_iter()
            .map(|f| f.name)
            .collect();
        let all = read_memory(&claude, Some(&session));
        fs::remove_dir_all(&base).unwrap();

        assert_eq!(central, ["CLAUDE.md", "a.md", "b.md"]);
        let local: Vec<_> = all
            .iter()
            .filter(|f| f.scope == MemoryScope::Local)
            .map(|f| f.name.as_str())
            .collect();
        assert_eq!(local, ["CLAUDE.md", "testing.md", "note.md"]);
        assert_eq!(all[0].tokens, 3);
    }
}
