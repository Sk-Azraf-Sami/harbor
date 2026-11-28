use std::io::BufRead;

use harbor_domain::{Activity, BackgroundTask, FileOp, FileTouch, TaskKind};

use crate::line::{self, Content};

pub fn read_activity(reader: impl BufRead, cwd: Option<&str>) -> Activity {
    let mut activity = Activity::default();

    for text in reader.lines().map_while(Result::ok) {
        let Some(line) = line::parse(&text) else {
            continue;
        };
        if line.is_sidechain || line.is_meta {
            continue;
        }
        let Some(message) = line.message else {
            continue;
        };
        match (line.kind.as_str(), message.content) {
            ("user", Content::Text(prompt)) if !prompt.trim_start().starts_with('<') => {
                activity.prompts.push(prompt.trim().to_string());
            }
            ("assistant", Content::Blocks(blocks)) => {
                for block in blocks.iter().filter(|b| b.kind == "tool_use") {
                    let arg =
                        |key: &str| block.input.as_ref()?.get(key)?.as_str().map(str::to_string);
                    match block.name.as_deref() {
                        Some("Bash") => {
                            let background = block
                                .input
                                .as_ref()
                                .and_then(|i| i.get("run_in_background")?.as_bool())
                                .unwrap_or(false);
                            if let Some(command) = arg("command").filter(|_| background) {
                                activity.tasks.push(BackgroundTask {
                                    kind: TaskKind::Shell,
                                    label: command,
                                });
                            }
                            activity.commands.extend(arg("command"));
                        }
                        Some("Task" | "Agent") => {
                            if let Some(label) = arg("description").or_else(|| arg("subagent_type"))
                            {
                                activity.tasks.push(BackgroundTask {
                                    kind: TaskKind::Agent,
                                    label,
                                });
                            }
                        }
                        Some("Read") => {
                            touch(&mut activity.files, arg("file_path"), FileOp::Read, cwd)
                        }
                        Some("Edit" | "MultiEdit") => {
                            touch(&mut activity.files, arg("file_path"), FileOp::Edited, cwd)
                        }
                        Some("NotebookEdit") => touch(
                            &mut activity.files,
                            arg("notebook_path"),
                            FileOp::Edited,
                            cwd,
                        ),
                        Some("Write") => {
                            touch(&mut activity.files, arg("file_path"), FileOp::Written, cwd)
                        }
                        _ => {}
                    }
                }
            }
            _ => {}
        }
    }
    // Changed files first, since they are what someone reviewing the session looks for.
    activity
        .files
        .sort_by(|a, b| b.op.cmp(&a.op).then_with(|| a.path.cmp(&b.path)));
    activity
}

fn touch(files: &mut Vec<FileTouch>, path: Option<String>, op: FileOp, cwd: Option<&str>) {
    let Some(path) = path else { return };
    let path = relative(&path, cwd);
    match files.iter_mut().find(|f| f.path == path) {
        Some(file) => {
            file.op = file.op.max(op);
            file.times += 1;
        }
        None => files.push(FileTouch { path, op, times: 1 }),
    }
}

fn relative(path: &str, cwd: Option<&str>) -> String {
    let inside = cwd
        .and_then(|cwd| path.strip_prefix(cwd))
        .and_then(|rest| rest.strip_prefix('/'));
    inside.unwrap_or(path).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = r#"{"type":"user","message":{"content":"Fix the login bug"}}
{"type":"assistant","message":{"id":"a","content":[{"type":"tool_use","name":"Read","input":{"file_path":"/home/me/app/src/login.ts"}}]}}
{"type":"assistant","message":{"id":"b","content":[{"type":"tool_use","name":"Edit","input":{"file_path":"/home/me/app/src/login.ts"}}]}}
{"type":"assistant","message":{"id":"c","content":[{"type":"tool_use","name":"Read","input":{"file_path":"/etc/hosts"}}]}}
{"type":"assistant","message":{"id":"d","content":[{"type":"tool_use","name":"Write","input":{"file_path":"/home/me/app/test/login.test.ts"}}]}}
{"type":"assistant","message":{"id":"e","content":[{"type":"tool_use","name":"Bash","input":{"command":"npm test"}}]}}
{"type":"assistant","isSidechain":true,"message":{"id":"f","content":[{"type":"tool_use","name":"Bash","input":{"command":"hidden"}}]}}
{"type":"user","message":{"content":"<system-reminder>skip</system-reminder>"}}
"#;

    #[test]
    fn collects_prompts_files_and_commands() {
        let activity = read_activity(SAMPLE.as_bytes(), Some("/home/me/app"));
        assert_eq!(activity.prompts, ["Fix the login bug"]);
        assert_eq!(activity.commands, ["npm test"]);
        let files: Vec<_> = activity
            .files
            .iter()
            .map(|f| (f.path.as_str(), f.op, f.times))
            .collect();
        assert_eq!(
            files,
            [
                ("test/login.test.ts", FileOp::Written, 1),
                ("src/login.ts", FileOp::Edited, 2),
                ("/etc/hosts", FileOp::Read, 1),
            ]
        );
    }

    #[test]
    fn a_sibling_folder_is_not_mistaken_for_the_project() {
        assert_eq!(
            relative("/home/me/app-old/a.ts", Some("/home/me/app")),
            "/home/me/app-old/a.ts"
        );
    }

    #[test]
    fn lists_background_shells_and_subagents() {
        let lines = r#"{"type":"assistant","message":{"id":"a","content":[{"type":"tool_use","name":"Bash","input":{"command":"npm run dev","run_in_background":true}}]}}
{"type":"assistant","message":{"id":"b","content":[{"type":"tool_use","name":"Bash","input":{"command":"ls"}}]}}
{"type":"assistant","message":{"id":"c","content":[{"type":"tool_use","name":"Agent","input":{"description":"Find the callers","prompt":"..."}}]}}
"#;
        let activity = read_activity(lines.as_bytes(), None);
        let tasks: Vec<_> = activity
            .tasks
            .iter()
            .map(|t| (t.kind, t.label.as_str()))
            .collect();
        assert_eq!(
            tasks,
            [
                (TaskKind::Shell, "npm run dev"),
                (TaskKind::Agent, "Find the callers")
            ]
        );
        assert_eq!(activity.commands, ["npm run dev", "ls"]);
    }
}
