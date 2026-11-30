use std::path::Path;

use serde::Deserialize;

use crate::{AppError, Launch};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Editor {
    VsCode,
    Zed,
    Antigravity,
}

impl Launch {
    /// Opens a folder or a file in an editor. Only absolute paths, so nothing can be read as a flag.
    pub fn editor(editor: Editor, path: &Path) -> Result<Self, AppError> {
        if !path.is_absolute() {
            return Err(AppError::InvalidReference);
        }
        let program = match editor {
            Editor::VsCode => "code",
            Editor::Zed => "zed",
            Editor::Antigravity => "antigravity",
        };
        Ok(Self {
            program: program.into(),
            args: vec![path.to_string_lossy().into_owned()],
            cwd: None,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opens_absolute_paths_only() {
        let launch = Launch::editor(Editor::Zed, Path::new("/work/api/src/main.rs")).unwrap();
        assert_eq!(
            (launch.program.as_str(), launch.args.as_slice()),
            ("zed", ["/work/api/src/main.rs".to_string()].as_slice())
        );
        assert_eq!(
            Launch::editor(Editor::VsCode, Path::new("/x"))
                .unwrap()
                .program,
            "code"
        );
        assert_eq!(
            Launch::editor(Editor::Antigravity, Path::new("/x"))
                .unwrap()
                .program,
            "antigravity"
        );
        assert!(Launch::editor(Editor::VsCode, Path::new("--help")).is_err());
    }
}
