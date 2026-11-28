use std::io::BufRead;

use harbor_domain::{Role, Turn};

use crate::line::{self, Block, Content};

const ARG_MAX: usize = 80;
const ARG_KEYS: [&str; 6] = [
    "file_path",
    "command",
    "pattern",
    "query",
    "url",
    "description",
];

pub fn read_turns(reader: impl BufRead) -> Vec<Turn> {
    let mut turns: Vec<Turn> = Vec::new();
    let mut last_reply: Option<String> = None;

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
                turns.push(Turn {
                    role: Role::User,
                    text: prompt.trim().to_string(),
                    tools: Vec::new(),
                });
                last_reply = None;
            }
            ("assistant", Content::Blocks(blocks)) => {
                // A reply is stored as several lines sharing one message id; they belong to one turn.
                let same = message.id.is_some() && message.id == last_reply;
                if !same {
                    turns.push(Turn {
                        role: Role::Assistant,
                        text: String::new(),
                        tools: Vec::new(),
                    });
                    last_reply = message.id;
                }
                let turn = turns
                    .last_mut()
                    .expect("a turn was just pushed or already exists");
                blocks.iter().for_each(|b| add_block(turn, b));
            }
            _ => {}
        }
    }
    turns.retain(|t| !t.text.is_empty() || !t.tools.is_empty());
    turns
}

fn add_block(turn: &mut Turn, block: &Block) {
    match block.kind.as_str() {
        "text" => {
            if let Some(text) = block
                .text
                .as_deref()
                .map(str::trim)
                .filter(|t| !t.is_empty())
            {
                if !turn.text.is_empty() {
                    turn.text.push_str("\n\n");
                }
                turn.text.push_str(text);
            }
        }
        "tool_use" => turn.tools.push(tool_label(block)),
        _ => {}
    }
}

fn tool_label(block: &Block) -> String {
    let name = block.name.as_deref().unwrap_or("Tool");
    let arg = block
        .input
        .as_ref()
        .and_then(|input| ARG_KEYS.iter().find_map(|k| input.get(k)?.as_str()));
    match arg {
        Some(arg) => {
            let first = arg.lines().next().unwrap_or_default();
            let short: String = first.chars().take(ARG_MAX).collect();
            let more = if first.chars().count() > ARG_MAX || arg.lines().count() > 1 {
                "…"
            } else {
                ""
            };
            format!("{name}  {short}{more}")
        }
        None => name.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = r#"{"type":"user","message":{"content":"<command-name>/model</command-name>"}}
{"type":"user","message":{"content":"Fix the login bug"}}
{"type":"assistant","message":{"id":"m1","content":[{"type":"thinking","thinking":"hmm"}]}}
{"type":"assistant","message":{"id":"m1","content":[{"type":"text","text":"Looking at it."}]}}
{"type":"assistant","message":{"id":"m1","content":[{"type":"tool_use","name":"Read","input":{"file_path":"src/login.ts"}}]}}
{"type":"user","message":{"content":[{"type":"tool_result","content":"file text"}]}}
{"type":"assistant","isSidechain":true,"message":{"id":"s","content":[{"type":"text","text":"subagent"}]}}
{"type":"assistant","message":{"id":"m2","content":[{"type":"tool_use","name":"Bash","input":{"command":"npm test\nsecond line"}}]}}
"#;

    #[test]
    fn builds_turns_from_prompts_and_replies() {
        let turns = read_turns(SAMPLE.as_bytes());
        assert_eq!(turns.len(), 3);
        assert_eq!(
            (turns[0].role, turns[0].text.as_str()),
            (Role::User, "Fix the login bug")
        );
        assert_eq!(turns[1].text, "Looking at it.");
        assert_eq!(turns[1].tools, ["Read  src/login.ts"]);
        assert_eq!(turns[2].tools, ["Bash  npm test…"]);
    }
}
