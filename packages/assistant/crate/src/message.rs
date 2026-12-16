//! The conversation, in a form that belongs to no provider. `wire` turns it into each API's JSON.

use serde_json::Value;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    User,
    Assistant,
}

/// A tool the model asked to run.
#[derive(Clone, Debug, PartialEq)]
pub struct ToolCall {
    /// The provider's id for the call; the result must carry it back.
    pub id: String,
    pub name: String,
    pub input: Value,
}

/// A picture a tool hands the model: a rendered page, slide or sheet it can look at.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Image {
    /// `image/png` or `image/jpeg`.
    pub media_type: String,
    /// The file's bytes in base64, without line breaks.
    pub data: String,
}

impl Image {
    pub fn png(bytes: &[u8]) -> Self {
        Image {
            media_type: "image/png".into(),
            data: base64(bytes),
        }
    }
}

/// What a request is charged for a picture, in characters, when a conversation is weighed.
const IMAGE_WEIGHT: usize = 6_000;
/// Tool results that keep their pictures in a request: the newest ones. An older picture shows
/// a document that has changed since.
const IMAGES_KEPT: usize = 3;

/// Standard base64 with padding.
pub fn base64(bytes: &[u8]) -> String {
    const ABC: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let b = [
            chunk.first().copied().unwrap_or(0),
            chunk.get(1).copied().unwrap_or(0),
            chunk.get(2).copied().unwrap_or(0),
        ];
        let n = (u32::from(b[0]) << 16) | (u32::from(b[1]) << 8) | u32::from(b[2]);
        let sextet = |shift: u32| {
            ABC.get(((n >> shift) & 63) as usize)
                .copied()
                .unwrap_or(b'A') as char
        };
        out.push(sextet(18));
        out.push(sextet(12));
        out.push(if chunk.len() > 1 { sextet(6) } else { '=' });
        out.push(if chunk.len() > 2 { sextet(0) } else { '=' });
    }
    out
}

/// What a tool answered.
#[derive(Clone, Debug, PartialEq)]
pub struct ToolResult {
    pub call_id: String,
    pub content: String,
    pub is_error: bool,
    /// Pictures that go with the answer, for models that can see.
    pub images: Vec<Image>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Part {
    Text(String),
    /// The state of the document at the start of a turn. Only the newest one is sent: older ones
    /// describe a document that has changed since.
    Context(String),
    ToolUse(ToolCall),
    ToolResult(ToolResult),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Message {
    pub role: Role,
    pub parts: Vec<Part>,
}

impl Message {
    pub fn user(text: impl Into<String>, context: Option<String>) -> Self {
        let mut parts = Vec::new();
        if let Some(c) = context {
            parts.push(Part::Context(c));
        }
        parts.push(Part::Text(text.into()));
        Message {
            role: Role::User,
            parts,
        }
    }

    pub fn assistant(text: String, calls: Vec<ToolCall>) -> Self {
        let mut parts = Vec::new();
        if !text.is_empty() {
            parts.push(Part::Text(text));
        }
        parts.extend(calls.into_iter().map(Part::ToolUse));
        Message {
            role: Role::Assistant,
            parts,
        }
    }

    pub fn tool_results(results: Vec<ToolResult>) -> Self {
        Message {
            role: Role::User,
            parts: results.into_iter().map(Part::ToolResult).collect(),
        }
    }

    /// The characters this message adds to a request, for keeping a conversation within limits.
    pub fn weight(&self) -> usize {
        self.parts
            .iter()
            .map(|p| match p {
                Part::Text(t) | Part::Context(t) => t.len(),
                Part::ToolUse(c) => c.name.len() + c.input.to_string().len(),
                Part::ToolResult(r) => r.content.len() + r.images.len() * IMAGE_WEIGHT,
            })
            .sum()
    }

    fn starts_a_turn(&self) -> bool {
        self.role == Role::User
            && self
                .parts
                .iter()
                .any(|p| matches!(p, Part::Text(_) | Part::Context(_)))
    }
}

/// What the model is allowed to call.
#[derive(Clone, Debug, PartialEq)]
pub struct ToolSpec {
    pub name: String,
    pub description: String,
    /// A JSON Schema object for the input.
    pub schema: Value,
    /// Whether the tool leaves the document as it is. Only these run without being asked about.
    pub read_only: bool,
    /// Whether the tool answers with a picture. It is offered only to models that can see.
    pub visual: bool,
}

/// The conversation as a request carries it: only the newest turn keeps its document snapshot,
/// and the oldest turns are dropped, whole, when it grows past `budget` characters. A tool call
/// is never separated from its result.
pub fn for_request(messages: &[Message], budget: usize) -> Vec<Message> {
    let newest_context = messages
        .iter()
        .rposition(|m| m.parts.iter().any(|p| matches!(p, Part::Context(_))));
    let mut out: Vec<Message> = messages
        .iter()
        .enumerate()
        .map(|(i, m)| {
            let mut m = m.clone();
            if Some(i) != newest_context {
                m.parts.retain(|p| !matches!(p, Part::Context(_)));
            }
            m
        })
        .collect();
    // Only the newest pictures travel: each one is large, and older ones show a stale document.
    let mut kept = 0;
    for m in out.iter_mut().rev() {
        for p in m.parts.iter_mut().rev() {
            if let Part::ToolResult(r) = p {
                if r.images.is_empty() {
                    continue;
                }
                if kept < IMAGES_KEPT {
                    kept += 1;
                } else {
                    r.images.clear();
                    r.content.push_str(
                        "\n[The picture is no longer attached; ask for it again if you need it.]",
                    );
                }
            }
        }
    }
    let mut total: usize = out.iter().map(Message::weight).sum();
    while total > budget {
        // Drop from the start up to the next turn boundary, keeping at least the last turn.
        let next = out
            .iter()
            .enumerate()
            .skip(1)
            .find(|(_, m)| m.starts_a_turn())
            .map(|(i, _)| i);
        let Some(next) = next else { break };
        let dropped: usize = out.drain(..next).map(|m| m.weight()).sum();
        total = total.saturating_sub(dropped);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn turn(text: &str, ctx: &str) -> Message {
        Message::user(text, Some(ctx.into()))
    }

    #[test]
    fn only_the_newest_snapshot_is_sent() {
        let msgs = vec![
            turn("one", "old state"),
            Message::assistant("ok".into(), vec![]),
            turn("two", "new state"),
        ];
        let sent = for_request(&msgs, usize::MAX);
        let contexts: Vec<_> = sent
            .iter()
            .flat_map(|m| m.parts.iter())
            .filter_map(|p| match p {
                Part::Context(c) => Some(c.as_str()),
                _ => None,
            })
            .collect();
        assert_eq!(contexts, vec!["new state"]);
    }

    #[test]
    fn old_turns_go_whole_and_the_last_one_stays() {
        let call = ToolCall {
            id: "a".into(),
            name: "read".into(),
            input: json!({}),
        };
        let msgs = vec![
            Message::user("first", None),
            Message::assistant(String::new(), vec![call]),
            Message::tool_results(vec![ToolResult {
                call_id: "a".into(),
                content: "x".repeat(500),
                is_error: false,
                images: vec![],
            }]),
            Message::assistant("done".into(), vec![]),
            Message::user("second", None),
        ];
        let sent = for_request(&msgs, 100);
        assert_eq!(sent.len(), 1);
        assert!(matches!(sent[0].parts.first(), Some(Part::Text(t)) if t == "second"));
    }

    #[test]
    fn base64_matches_the_standard_vectors() {
        for (plain, coded) in [
            ("", ""),
            ("f", "Zg=="),
            ("fo", "Zm8="),
            ("foo", "Zm9v"),
            ("foobar", "Zm9vYmFy"),
        ] {
            assert_eq!(base64(plain.as_bytes()), coded);
        }
        assert_eq!(base64(&[0xff, 0xfe, 0xfd]), "//79");
    }

    #[test]
    fn only_the_newest_pictures_are_sent() {
        let shot = |id: &str| {
            Message::tool_results(vec![ToolResult {
                call_id: id.into(),
                content: "Slide".into(),
                is_error: false,
                images: vec![Image::png(b"x")],
            }])
        };
        let mut msgs = vec![Message::user("go", None)];
        for i in 0..5 {
            msgs.push(shot(&format!("c{i}")));
        }
        let sent = for_request(&msgs, usize::MAX);
        let with: Vec<bool> = sent
            .iter()
            .flat_map(|m| m.parts.iter())
            .filter_map(|p| match p {
                Part::ToolResult(r) => Some(!r.images.is_empty()),
                _ => None,
            })
            .collect();
        assert_eq!(with, vec![false, false, true, true, true]);
        let Part::ToolResult(first) = &sent[1].parts[0] else {
            panic!("a result")
        };
        assert!(first.content.contains("no longer attached"));
        // The stored conversation keeps its pictures: only the request drops them.
        assert!(matches!(&msgs[1].parts[0], Part::ToolResult(r) if r.images.len() == 1));
    }

    #[test]
    fn a_tool_result_is_never_the_first_message() {
        let call = ToolCall {
            id: "a".into(),
            name: "read".into(),
            input: json!({}),
        };
        let msgs = vec![
            Message::user("first", None),
            Message::assistant(String::new(), vec![call]),
            Message::tool_results(vec![ToolResult {
                call_id: "a".into(),
                content: "y".repeat(500),
                is_error: false,
                images: vec![],
            }]),
            Message::assistant("done".into(), vec![]),
            Message::user("second", None),
            Message::assistant("ok".into(), vec![]),
        ];
        for budget in [0, 10, 100, 600, 100_000] {
            let sent = for_request(&msgs, budget);
            assert!(
                sent.first().is_some_and(Message::starts_a_turn),
                "budget {budget}"
            );
        }
    }
}
