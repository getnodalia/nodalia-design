//! The tools every app with a command registry gives the assistant: find a command, run one, run
//! many as one.
//!
//! In the Nodalia apps everything a person can do is a command with JSON parameters. An app
//! implements [`Commands`] over its registry and adds [`tools`] to its own, so the model reaches
//! the whole app the same way in each one, and spends its own tools on what is special to it.
//!
//! A batch is all or nothing: when a step fails, the steps before it are undone and the answer
//! says which one failed and why. A step can use what an earlier one returned, so a sketch and
//! the solid made from it fit in one call: `{"$ref": "1.handles.0"}` stands for the first of the
//! `handles` that step 1 answered.

use serde_json::{json, Map, Value};

use crate::host::ToolSpec;

/// Most commands `list_commands` answers with.
pub const MAX_LISTED: usize = 60;
/// Most steps one `run_commands` takes.
pub const MAX_STEPS: usize = 400;
/// The longest result one step of a batch keeps in the answer, in characters.
const STEP_RESULT: usize = 600;
/// How deep parameters are searched for references.
const MAX_DEPTH: usize = 32;

/// A command as the model finds it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Command {
    pub id: String,
    pub label: String,
    /// Where a person finds it: the ribbon tab or the menu.
    pub place: String,
    /// The parameters, in the registry's own words.
    pub params: String,
    /// Other names it is known by.
    pub aliases: Vec<String>,
}

/// An app's command registry over the open document.
pub trait Commands {
    /// Every command the assistant may run. What it may not (files, windows, quitting) is left
    /// out here and refused by [`Commands::allowed`].
    fn commands(&mut self) -> Vec<Command>;

    /// Why the assistant may not run `id`, or `Ok` when it may.
    fn allowed(&self, id: &str) -> Result<(), String>;

    /// Runs one command without dialogs.
    fn run(&mut self, id: &str, params: &Value) -> Result<Value, String>;

    /// How many steps the undo history holds now.
    fn undo_depth(&mut self) -> usize;

    /// Undoes the last `steps` steps, leaving no redo behind if the app can.
    fn undo(&mut self, steps: usize) -> Result<(), String>;

    /// Joins the undo steps made since the history held `depth` into one, where the app can.
    fn join_undo(&mut self, _depth: usize) {}
}

/// The three tools. `example` shows a batch in the app's own commands, which teaches the model
/// more than a description does.
pub fn tools(app: &str, example: &str) -> Vec<ToolSpec> {
    let tool = |name: &str, description: String, schema: Value, read_only: bool| ToolSpec {
        name: name.into(),
        description,
        schema,
        read_only,
        visual: false,
    };
    vec![
        tool(
            "list_commands",
            format!("Find {app} commands by what they do. Every word of `query` must appear in the command's id, name, aliases, place or parameters. Returns up to {MAX_LISTED} with their parameters; read those before running a command you have not used."),
            json!({"type": "object", "properties": {
                "query": {"type": "string", "description": "Words to look for; leave it out for the start of the list"},
            }}),
            true,
        ),
        tool(
            "run_command",
            format!("Run one {app} command with its JSON parameters. For more than one, use run_commands."),
            json!({"type": "object", "properties": {
                "command": {"type": "string", "description": "The command's id"},
                "params": {"type": "object", "description": "Its parameters, as list_commands describes them"},
            }, "required": ["command"]}),
            false,
        ),
        tool(
            "run_commands",
            format!("Run up to {MAX_STEPS} {app} commands in order, as one change: if a step fails, everything is put back and you are told which step and why. This is how to build something. A parameter can use an earlier step's result: {{\"$ref\": \"1.handles.0\"}} is the first of the `handles` step 1 returned (steps count from 1). Example: {example}"),
            json!({"type": "object", "properties": {
                "steps": {"type": "array", "minItems": 1, "maxItems": MAX_STEPS, "items": {
                    "type": "object",
                    "properties": {
                        "command": {"type": "string"},
                        "params": {"type": "object"},
                    },
                    "required": ["command"],
                }},
            }, "required": ["steps"]}),
            false,
        ),
    ]
}

/// Runs `tool` when it is one of [`tools`]; `None` when it is the app's own.
pub fn call(app: &mut dyn Commands, tool: &str, input: &Value) -> Option<Result<Value, String>> {
    match tool {
        "list_commands" => {
            let query = input.get("query").and_then(Value::as_str).unwrap_or("");
            Some(Ok(list(&app.commands(), query)))
        }
        "run_command" => Some(run_one(app, input)),
        "run_commands" => Some(run_many(app, input)),
        _ => None,
    }
}

/// The commands that match every word of `query`, those that match by name first.
pub fn list(all: &[Command], query: &str) -> Value {
    let words: Vec<String> = query.split_whitespace().map(|w| w.to_lowercase()).collect();
    let named = |c: &Command| {
        let mut s = format!("{} {}", c.id, c.label).to_lowercase();
        for a in &c.aliases {
            s.push(' ');
            s.push_str(&a.to_lowercase());
        }
        s
    };
    // 0: the id or an alias is the query; 1: every word is in the name; 2: somewhere else.
    let mut found: Vec<(u8, &Command)> = all
        .iter()
        .filter_map(|c| {
            let name = named(c);
            let whole = query.trim();
            let exact = !whole.is_empty()
                && (c.id.eq_ignore_ascii_case(whole)
                    || c.aliases.iter().any(|a| a.eq_ignore_ascii_case(whole)));
            if exact {
                return Some((0, c));
            }
            if words.iter().all(|w| name.contains(w.as_str())) {
                return Some((1, c));
            }
            let rest = format!("{name} {} {}", c.place, c.params).to_lowercase();
            words
                .iter()
                .all(|w| rest.contains(w.as_str()))
                .then_some((2, c))
        })
        .collect();
    found.sort_by_key(|(rank, _)| *rank);
    let total = found.len();
    let shown: Vec<Value> = found
        .into_iter()
        .take(MAX_LISTED)
        .map(|(_, c)| {
            let mut o = json!({"id": c.id, "label": c.label});
            for (key, value) in [("where", &c.place), ("params", &c.params)] {
                if !value.is_empty() {
                    o[key] = json!(value);
                }
            }
            if !c.aliases.is_empty() {
                o["aliases"] = json!(c.aliases);
            }
            o
        })
        .collect();
    let mut out = json!({"commands": shown, "found": total});
    if total > MAX_LISTED {
        out["note"] = json!("Only the first are listed: add a word to the query.");
    }
    out
}

fn step(value: &Value) -> Result<(&str, Value), String> {
    let id = value
        .get("command")
        .and_then(Value::as_str)
        .filter(|s| !s.trim().is_empty())
        .ok_or("`command` is missing; it must be a command's id")?;
    let params = match value.get("params") {
        None | Some(Value::Null) => json!({}),
        Some(p @ Value::Object(_)) => p.clone(),
        Some(_) => return Err("`params` must be an object".into()),
    };
    Ok((id, params))
}

fn run_one(app: &mut dyn Commands, input: &Value) -> Result<Value, String> {
    let (id, params) = step(input)?;
    app.allowed(id)?;
    let before = app.undo_depth();
    match app.run(id, &params) {
        Ok(v) => {
            app.join_undo(before);
            Ok(v)
        }
        Err(e) => Err(put_back(app, before, format!("`{id}`: {e}"))),
    }
}

fn run_many(app: &mut dyn Commands, input: &Value) -> Result<Value, String> {
    let steps = input
        .get("steps")
        .and_then(Value::as_array)
        .filter(|s| !s.is_empty())
        .ok_or("`steps` is missing; give a list of {command, params}")?;
    if steps.len() > MAX_STEPS {
        return Err(format!(
            "{} steps are too many for one call; the most is {MAX_STEPS}",
            steps.len()
        ));
    }
    // What can be refused without touching the document is refused first.
    let mut parsed = Vec::with_capacity(steps.len());
    for (i, s) in steps.iter().enumerate() {
        let (id, params) = step(s).map_err(|e| format!("Step {}: {e}", i + 1))?;
        app.allowed(id)
            .map_err(|e| format!("Step {}: {e}", i + 1))?;
        parsed.push((id, params));
    }
    let before = app.undo_depth();
    let mut results: Vec<Value> = Vec::with_capacity(parsed.len());
    for (i, (id, params)) in parsed.into_iter().enumerate() {
        let done = resolve(&params, &results, 0).and_then(|p| app.run(id, &p));
        match done {
            Ok(v) => results.push(v),
            Err(e) => {
                let message = format!("Step {} (`{id}`): {e}", i + 1);
                return Err(put_back(app, before, message));
            }
        }
    }
    app.join_undo(before);
    let shown: Vec<Value> = results.iter().map(shorten).collect();
    Ok(json!({"done": shown.len(), "results": shown}))
}

/// Takes the document back to `depth` and says so, or says plainly that it could not.
fn put_back(app: &mut dyn Commands, depth: usize, message: String) -> String {
    let steps = app.undo_depth().saturating_sub(depth);
    if steps == 0 {
        return format!("{message}. Nothing was changed.");
    }
    match app.undo(steps) {
        Ok(()) => format!("{message}. Everything was put back: nothing was changed."),
        Err(e) => format!(
            "{message}. The steps before it could not be undone ({e}): read the document before going on."
        ),
    }
}

/// `value` with each `{"$ref": "step.path"}` replaced by what that step returned.
fn resolve(value: &Value, results: &[Value], depth: usize) -> Result<Value, String> {
    if depth > MAX_DEPTH {
        return Err("the parameters are nested too deeply".into());
    }
    match value {
        Value::Object(o) => {
            if let (1, Some(path)) = (o.len(), o.get("$ref")) {
                let path = path
                    .as_str()
                    .ok_or("`$ref` must be text such as \"1.handles.0\"")?;
                return reference(path, results);
            }
            let mut out = Map::new();
            for (k, v) in o {
                out.insert(k.clone(), resolve(v, results, depth + 1)?);
            }
            Ok(Value::Object(out))
        }
        Value::Array(a) => a
            .iter()
            .map(|v| resolve(v, results, depth + 1))
            .collect::<Result<Vec<_>, _>>()
            .map(Value::Array),
        other => Ok(other.clone()),
    }
}

fn reference(path: &str, results: &[Value]) -> Result<Value, String> {
    let mut parts = path.split('.');
    let number = parts.next().and_then(|n| n.parse::<usize>().ok());
    let mut at = number
        .and_then(|n| n.checked_sub(1))
        .and_then(|n| results.get(n))
        .ok_or_else(|| {
            format!("`$ref` \"{path}\" must start with the number of an earlier step, from 1")
        })?;
    for key in parts {
        let next = match at {
            Value::Object(o) => o.get(key),
            Value::Array(a) => key.parse::<usize>().ok().and_then(|i| a.get(i)),
            _ => None,
        };
        at = next.ok_or_else(|| {
            let has = match at {
                Value::Object(o) => format!(
                    "it has {}",
                    o.keys().cloned().collect::<Vec<_>>().join(", ")
                ),
                Value::Array(a) => format!("the list has {} items", a.len()),
                _ => "it is a single value".into(),
            };
            format!("`$ref` \"{path}\": there is no `{key}` there; {has}")
        })?;
    }
    Ok(at.clone())
}

fn shorten(v: &Value) -> Value {
    let text = v.to_string();
    if text.chars().count() <= STEP_RESULT {
        return v.clone();
    }
    json!(crate::wire::truncate(&text, STEP_RESULT))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A document that is a list of words; `add` returns the new item's place.
    #[derive(Default)]
    struct App {
        words: Vec<String>,
        joined: Vec<usize>,
        stuck: bool,
    }

    impl Commands for App {
        fn commands(&mut self) -> Vec<Command> {
            let c = |id: &str, label: &str, params: &str, alias: &str| Command {
                id: id.into(),
                label: label.into(),
                place: "Home > Words".into(),
                params: params.into(),
                aliases: vec![alias.into()],
            };
            vec![
                c("words.note", "Note", "{line: text}", "N"),
                c("words.add", "Add Line", "{text}", "L"),
            ]
        }
        fn allowed(&self, id: &str) -> Result<(), String> {
            if id.starts_with("file.") {
                return Err(format!("`{id}` is the person's to run"));
            }
            Ok(())
        }
        fn run(&mut self, id: &str, params: &Value) -> Result<Value, String> {
            if id != "words.add" {
                return Err("no such command".into());
            }
            let text = params
                .get("text")
                .and_then(Value::as_str)
                .ok_or("`text` is missing")?;
            self.words.push(text.into());
            Ok(json!({"handles": [format!("w{}", self.words.len())]}))
        }
        fn undo_depth(&mut self) -> usize {
            self.words.len()
        }
        fn undo(&mut self, steps: usize) -> Result<(), String> {
            if self.stuck {
                return Err("the history is locked".into());
            }
            let keep = self.words.len().saturating_sub(steps);
            self.words.truncate(keep);
            Ok(())
        }
        fn join_undo(&mut self, depth: usize) {
            self.joined.push(depth);
        }
    }

    fn many(app: &mut App, steps: Value) -> Result<Value, String> {
        call(app, "run_commands", &json!({ "steps": steps })).unwrap()
    }

    #[test]
    fn a_step_uses_what_an_earlier_one_returned() {
        let mut app = App::default();
        let r = many(
            &mut app,
            json!([
                {"command": "words.add", "params": {"text": "a"}},
                {"command": "words.add", "params": {"text": {"$ref": "1.handles.0"}}},
            ]),
        )
        .unwrap();
        assert_eq!(app.words, ["a", "w1"]);
        assert_eq!(r["done"], 2);
        assert_eq!(app.joined, [0]);
    }

    #[test]
    fn a_failed_step_puts_everything_back() {
        let mut app = App {
            words: vec!["kept".into()],
            ..App::default()
        };
        let e = many(
            &mut app,
            json!([
                {"command": "words.add", "params": {"text": "a"}},
                {"command": "words.add", "params": {}},
            ]),
        )
        .unwrap_err();
        assert!(e.contains("Step 2") && e.contains("put back"), "{e}");
        assert_eq!(app.words, ["kept"]);
    }

    #[test]
    fn it_says_so_when_it_cannot_put_things_back() {
        let mut app = App {
            stuck: true,
            ..App::default()
        };
        let e = many(
            &mut app,
            json!([
                {"command": "words.add", "params": {"text": "a"}},
                {"command": "nope"},
            ]),
        )
        .unwrap_err();
        assert!(e.contains("could not be undone"), "{e}");
    }

    #[test]
    fn a_refused_command_stops_the_batch_before_it_starts() {
        let mut app = App::default();
        let e = many(
            &mut app,
            json!([
                {"command": "words.add", "params": {"text": "a"}},
                {"command": "file.save"},
            ]),
        )
        .unwrap_err();
        assert!(e.contains("Step 2") && e.contains("person's"), "{e}");
        assert!(app.words.is_empty());
        assert!(
            call(&mut app, "run_command", &json!({"command": "file.save"}))
                .unwrap()
                .is_err()
        );
    }

    #[test]
    fn a_bad_reference_names_what_is_there() {
        let ok = json!({"handles": ["a"], "area": 2});
        for (path, says) in [
            ("2.x", "earlier step"),
            ("0.x", "earlier step"),
            ("1.nope", "area"),
            ("1.handles.4", "1 items"),
            ("1.area.x", "single value"),
        ] {
            let e = reference(path, std::slice::from_ref(&ok)).unwrap_err();
            assert!(e.contains(says), "{path}: {e}");
        }
    }

    #[test]
    fn an_exact_name_comes_first() {
        let all = App::default().commands();
        let found = list(&all, "l");
        assert_eq!(found["commands"][0]["id"], "words.add");
        assert_eq!(list(&all, "line")["commands"][0]["id"], "words.add");
        assert_eq!(list(&all, "line")["found"], 2);
        assert_eq!(list(&all, "")["found"], 2);
        assert_eq!(list(&all, "line zebra")["found"], 0);
    }

    #[test]
    fn hostile_parameters_are_refused() {
        let mut deep = json!(1);
        for _ in 0..200 {
            deep = json!([deep]);
        }
        let mut app = App::default();
        assert!(many(
            &mut app,
            json!([{"command": "words.add", "params": {"text": deep}}])
        )
        .is_err());
        assert!(many(&mut app, json!([])).is_err());
        assert!(many(&mut app, json!([{"command": "words.add", "params": 3}])).is_err());
        assert!(many(&mut app, json!([{"params": {}}])).is_err());
        let long: Vec<Value> = (0..=MAX_STEPS)
            .map(|_| json!({"command": "words.add", "params": {"text": "a"}}))
            .collect();
        assert!(many(&mut app, json!(long)).is_err());
        assert!(app.words.is_empty());
    }

    #[test]
    fn other_tools_are_left_to_the_app() {
        assert!(call(&mut App::default(), "render", &json!({})).is_none());
    }
}
