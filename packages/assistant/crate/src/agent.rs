//! The assistant's state and its tool-using loop.
//!
//! [`Assistant`] lives on the app's own thread. When the person sends a message it starts a worker
//! thread that talks to the provider; whenever the model asks for a tool the worker hands the call
//! back and waits, and the app thread runs it between frames through [`Host::call`]. So the
//! document is only ever touched by the app, and the network never blocks the window.
//!
//! A tool that changes the document waits for the person (Apply, Skip or Apply all) unless they
//! chose to let the assistant go ahead. At the end of a turn the undo steps it added are counted,
//! and one click takes them all back.

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError, Sender};
use std::sync::Arc;
use std::time::Duration;

use serde_json::Value;

use crate::host::Host;
use crate::lang::Lang;
use crate::live::Live;
use crate::message::{for_request, Image, Message, ToolCall, ToolResult, ToolSpec};
use crate::prompt;
use crate::provider::Provider;
use crate::secrets::{KeyState, Keys};
use crate::settings::{Approval, Settings, Store};
use crate::transport::{self, Endpoint, Failure};
use crate::wire::Stop;

/// A model that keeps calling tools without answering is stopped after this many rounds. A deck
/// or a report built from one prompt takes dozens.
const MAX_STEPS: usize = 120;
/// Times the app's own check is given back to the model in one turn.
const MAX_REVIEWS: usize = 2;
/// What a request may weigh, in characters, before the oldest turns are dropped.
const HISTORY_BUDGET: usize = 320_000;
/// The longest tool answer given to the model.
const MAX_TOOL_OUTPUT: usize = 30_000;
/// The longest document snapshot.
const MAX_CONTEXT: usize = 60_000;

/// Wakes the app so it draws a frame (`ctx.request_repaint()`).
pub type Waker = Arc<dyn Fn() + Send + Sync>;

/// Where a tool call is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ToolState {
    /// It changes the document and waits for the person.
    Waiting,
    /// The app is still working on what the tool reads.
    Working,
    Done,
    Failed(String),
    Skipped,
}

/// One tool call in the transcript.
#[derive(Clone, Debug, PartialEq)]
pub struct ToolItem {
    pub name: String,
    /// One line saying what it does.
    pub summary: String,
    /// The arguments, for whoever wants to see exactly what will happen.
    pub detail: String,
    pub changes: bool,
    pub state: ToolState,
}

/// Something the transcript says that is not the model's or the person's words.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Note {
    Stopped,
    /// The answer was cut by the model's own length limit.
    Truncated,
    Refused,
    /// The model answered nothing.
    Empty,
    /// The turn changed the document by `steps` undo steps.
    Applied {
        steps: usize,
        undone: bool,
    },
    /// The app checked the result and gave the model what it found to fix.
    Checked,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Item {
    User(String),
    Assistant(String),
    Tool(ToolItem),
    Error(Failure),
    Note(Note),
}

/// The provider's models, as far as they have been asked for.
#[derive(Clone, Debug, PartialEq)]
pub enum ModelList {
    Idle,
    Loading,
    Ready(Vec<String>),
    Failed(Failure),
}

enum Event {
    /// A message the worker added to the conversation.
    Push(Message),
    Say(String),
    Call(ToolCall),
    /// The model thinks it is done after changing the document: the app checks the result.
    Review,
    Note(Note),
    Finished,
    Failed(Failure),
}

/// The app's answer to a call, back to the worker.
struct Answer {
    call_id: String,
    content: String,
    is_error: bool,
    images: Vec<Image>,
    /// The call changed the document.
    changed: bool,
}

impl Answer {
    fn error(call_id: String, content: String) -> Self {
        Answer {
            call_id,
            content,
            is_error: true,
            images: Vec::new(),
            changed: false,
        }
    }
}

/// The id the app answers a review under; no provider gives a call this id.
const REVIEW_ID: &str = "\u{1}review";

struct Run {
    events: Receiver<Event>,
    answers: Sender<Answer>,
    cancel: Arc<AtomicBool>,
}

struct Parked {
    call: ToolCall,
    item: usize,
    changes: bool,
}

struct Awaiting {
    call: ToolCall,
    item: usize,
    decision: Option<Decision>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Decision {
    Apply,
    ApplyAll,
    Skip,
}

/// The provider, key and model the person chose, for questions asked outside the chat.
#[derive(Clone, Debug)]
pub struct OneShot {
    ep: Endpoint,
    model: String,
}

impl OneShot {
    /// One question, one answer, no tools and no memory. Blocks for as long as the model takes
    /// (up to five minutes), so call it from a worker thread.
    pub fn ask(&self, system: &str, question: &str) -> Result<String, Failure> {
        let reply = transport::complete(
            &self.ep,
            &self.model,
            system,
            &[Message::user(question, None)],
            &[],
            &AtomicBool::new(false),
        )?;
        Ok(reply.text.trim().to_string())
    }
}

pub struct Assistant {
    pub settings: Settings,
    store: Store,
    pub keys: Keys,
    pub lang: Lang,
    pub items: Vec<Item>,
    /// What is typed in the chat box.
    pub draft: String,
    /// Whether the chat panel is showing.
    pub open: bool,
    messages: Vec<Message>,
    run: Option<Run>,
    tools: Vec<ToolSpec>,
    awaiting: Option<Awaiting>,
    /// A call whose result the app is still working on.
    parked: Option<Parked>,
    /// The turn's changes need no more questions (the person chose Apply all).
    turn_auto: bool,
    undo_base: usize,
    /// A message waiting for the keychain to answer.
    deferred: Option<String>,
    models: HashMap<Provider, ModelList>,
    models_tx: Sender<(Provider, Result<Vec<String>, Failure>)>,
    models_rx: Receiver<(Provider, Result<Vec<String>, Failure>)>,
    /// The app's machine name and version, once it can be reached by agents outside it.
    reachable: Option<(String, String)>,
    live: Option<Live>,
    /// Listening failed; not tried again until the setting changes.
    live_failed: bool,
    wake: Waker,
}

impl Assistant {
    /// The assistant on the settings every Nodalia app shares.
    pub fn new(wake: Waker) -> Self {
        let mut store = Store::shared();
        let settings = store.load();
        Self::with_store(settings, store, wake)
    }

    /// The assistant of `app` (its lowercase machine name): the shared settings, or the app's
    /// own when the person chose to keep this app different.
    pub fn for_app(app: &str, wake: Waker) -> Self {
        let mut store = Store::for_app(app);
        let settings = store.load();
        Self::with_store(settings, store, wake)
    }

    /// For tests and previews: nothing is read from or written to disk.
    pub fn with_settings(settings: Settings, wake: Waker) -> Self {
        Self::with_store(settings, Store::in_dir(None, None), wake)
    }

    pub fn with_store(settings: Settings, store: Store, wake: Waker) -> Self {
        let (models_tx, models_rx) = channel();
        let mut a = Assistant {
            keys: Keys::new(wake.clone()),
            settings,
            store,
            lang: Lang::English,
            items: Vec::new(),
            draft: String::new(),
            open: false,
            messages: Vec::new(),
            run: None,
            tools: Vec::new(),
            awaiting: None,
            parked: None,
            turn_auto: false,
            undo_base: 0,
            deferred: None,
            models: HashMap::new(),
            models_tx,
            models_rx,
            reachable: None,
            live: None,
            live_failed: false,
            wake,
        };
        a.keys.ensure(a.settings.provider);
        a
    }

    /// Lets agents outside the app work in it while the person allows it in Preferences. `app` is
    /// the machine name its program passes to [`crate::live::stdio`].
    pub fn reachable_as(mut self, app: &str, version: &str) -> Self {
        self.reachable = Some((app.into(), version.into()));
        self
    }

    /// Whether this app can be offered to agents outside it.
    pub fn can_be_reached(&self) -> bool {
        self.reachable.is_some()
    }

    /// What the person pastes into an agent's MCP settings to add this app.
    pub fn agent_setup(&self) -> Option<String> {
        let (app, _) = self.reachable.as_ref()?;
        let program = program()?;
        let setup = serde_json::json!({"mcpServers": {
            app.as_str(): {"command": program, "args": [crate::live::ARGUMENT]},
        }});
        serde_json::to_string_pretty(&setup).ok()
    }

    /// Whether agents outside the app can reach it now.
    pub fn reached(&self) -> bool {
        self.live.is_some()
    }

    fn poll_live(&mut self, host: &mut dyn Host) -> bool {
        if !self.settings.agents {
            self.live = None;
            self.live_failed = false;
            return false;
        }
        if let (None, false, Some((app, version))) = (&self.live, self.live_failed, &self.reachable)
        {
            match Live::start(app, version, self.wake.clone()) {
                Ok(l) => self.live = Some(l),
                Err(_) => self.live_failed = true,
            }
        }
        // One hand on the document at a time: while a turn of the chat runs, agents wait.
        match &mut self.live {
            Some(live) if self.run.is_none() => live.poll(host),
            _ => false,
        }
    }

    /// True while a turn is running.
    pub fn busy(&self) -> bool {
        self.run.is_some() || self.deferred.is_some()
    }

    /// True while a change waits for Apply or Skip.
    pub fn waiting_for_approval(&self) -> bool {
        self.awaiting.as_ref().is_some_and(|a| a.decision.is_none())
    }

    /// Whether a request could go out now, and if not, what is missing.
    pub fn ready(&self) -> Result<(), Failure> {
        let p = self.settings.provider;
        if p.needs_key() && self.keys.state(p) != KeyState::Loading && self.keys.get(p).is_none() {
            return Err(Failure::NoKey);
        }
        if self.settings.model().is_empty() {
            return Err(Failure::NoModel);
        }
        Ok(())
    }

    fn endpoint(&self) -> Endpoint {
        let p = self.settings.provider;
        Endpoint {
            provider: p,
            base_url: self.settings.address(),
            api_key: self.keys.get(p).map(str::to_string),
        }
    }

    /// A handle for single questions that need no chat: the app's own features (a worksheet
    /// function, a rewrite button) ask the model the person already set up. It is `Send`, so a
    /// worker thread can call [`OneShot::ask`], which blocks. Fails like [`Assistant::ready`]
    /// when no provider, key or model is set.
    pub fn one_shot(&self) -> Result<OneShot, Failure> {
        self.ready()?;
        let ep = self.endpoint();
        if ep.provider.needs_key() && ep.api_key.is_none() {
            return Err(Failure::NoKey);
        }
        Ok(OneShot {
            ep,
            model: self.settings.model(),
        })
    }

    pub fn set_provider(&mut self, provider: Provider) {
        if self.settings.provider != provider {
            self.settings.provider = provider;
            self.keys.ensure(provider);
            self.save();
        }
    }

    /// Writes the settings; a failure is not worth stopping for.
    pub fn save(&mut self) {
        let _ = self.store.save(&self.settings);
    }

    /// Whether this app can keep settings of its own, apart from the other Nodalia apps.
    pub fn can_own_settings(&self) -> bool {
        self.store.can_own()
    }

    /// Whether this app uses its own settings instead of the shared ones.
    pub fn own_settings(&self) -> bool {
        self.store.own()
    }

    /// Gives this app its own settings (starting from the current ones) or returns it to the
    /// shared ones.
    pub fn set_own_settings(&mut self, own: bool) {
        if let Ok(s) = self.store.set_own(own, &self.settings) {
            self.settings = s;
            self.keys.ensure(self.settings.provider);
        }
    }

    /// Takes up what another Nodalia app or the Launcher changed in the settings file. Not
    /// while a turn runs.
    pub fn refresh_settings(&mut self) -> bool {
        if self.run.is_some() {
            return false;
        }
        match self.store.reload_if_changed() {
            Some(s) => {
                self.settings = s;
                self.keys.ensure(self.settings.provider);
                true
            }
            None => false,
        }
    }

    /// The models asked for from the current provider.
    pub fn models(&self) -> &ModelList {
        self.models
            .get(&self.settings.provider)
            .unwrap_or(&ModelList::Idle)
    }

    /// Asks the current provider for its models, which also checks the connection.
    pub fn refresh_models(&mut self) {
        let provider = self.settings.provider;
        if matches!(self.models.get(&provider), Some(ModelList::Loading)) {
            return;
        }
        if provider.needs_key() && self.keys.get(provider).is_none() {
            self.models
                .insert(provider, ModelList::Failed(Failure::NoKey));
            return;
        }
        self.models.insert(provider, ModelList::Loading);
        let ep = self.endpoint();
        let (tx, wake) = (self.models_tx.clone(), self.wake.clone());
        std::thread::spawn(move || {
            let _ = tx.send((provider, transport::list_models(&ep)));
            wake();
        });
    }

    /// Starts a turn with `text`. The host's snapshot and undo depth are taken now.
    pub fn send(&mut self, host: &mut dyn Host, text: &str) {
        let text = text.trim();
        if text.is_empty() || self.busy() {
            return;
        }
        self.refresh_settings();
        self.keys.ensure(self.settings.provider);
        if self.keys.state(self.settings.provider) == KeyState::Loading {
            // The keychain has not answered yet: send as soon as it does.
            self.deferred = Some(text.to_string());
            return;
        }
        self.start(host, text);
    }

    fn start(&mut self, host: &mut dyn Host, text: &str) {
        if let Err(f) = self.ready() {
            self.items.push(Item::User(text.to_string()));
            self.items.push(Item::Error(f));
            return;
        }
        let snapshot = host
            .context()
            .ok()
            .map(|c| prompt::context(host.app_name(), &c, MAX_CONTEXT));
        let sees = self.settings.pictures();
        self.tools = host
            .tools()
            .into_iter()
            .filter(|t| sees || !t.visual)
            .collect();
        self.undo_base = host.undo_depth();
        self.turn_auto = self.settings.approval == Approval::Auto;
        self.items.push(Item::User(text.to_string()));
        self.messages.push(Message::user(text, snapshot));
        let mode = prompt::Mode {
            autonomous: self.turn_auto,
            sees: sees && self.tools.iter().any(|t| t.visual),
        };
        let system = prompt::system(host.app_name(), &host.guide(), self.lang.code(), mode);
        let (events_tx, events) = channel();
        let (answers, answers_rx) = channel();
        let cancel = Arc::new(AtomicBool::new(false));
        let job = Job {
            app: host.app_name().to_string(),
            endpoint: self.endpoint(),
            model: self.settings.model(),
            system,
            messages: self.messages.clone(),
            tools: self.tools.clone(),
            events: events_tx,
            answers: answers_rx,
            cancel: cancel.clone(),
            wake: self.wake.clone(),
        };
        std::thread::spawn(move || work(job));
        self.run = Some(Run {
            events,
            answers,
            cancel,
        });
    }

    /// Stops the turn: what is running finishes, nothing new starts.
    pub fn stop(&mut self) {
        self.deferred = None;
        if let Some(run) = &self.run {
            run.cancel.store(true, Ordering::Relaxed);
        }
        if let Some(a) = self.awaiting.as_mut() {
            a.decision = Some(Decision::Skip);
        }
        if let Some(p) = self.parked.take() {
            self.set_state(p.item, ToolState::Skipped);
            self.answer(Answer::error(
                p.call.id,
                "The person stopped the turn.".into(),
            ));
        }
        (self.wake)();
    }

    pub fn approve(&mut self) {
        self.decide(Decision::Apply);
    }

    pub fn approve_all(&mut self) {
        self.decide(Decision::ApplyAll);
    }

    pub fn skip(&mut self) {
        self.decide(Decision::Skip);
    }

    fn decide(&mut self, d: Decision) {
        if let Some(a) = self.awaiting.as_mut() {
            a.decision.get_or_insert(d);
        }
        (self.wake)();
    }

    /// Forgets the conversation. Not while a turn runs.
    pub fn new_chat(&mut self) {
        if self.run.is_some() {
            return;
        }
        self.items.clear();
        self.messages.clear();
        self.awaiting = None;
        self.parked = None;
    }

    /// Takes back the changes of the last turn.
    pub fn undo_turn(&mut self, host: &mut dyn Host) {
        let Some((index, steps)) =
            self.items
                .iter()
                .enumerate()
                .rev()
                .find_map(|(i, it)| match it {
                    Item::Note(Note::Applied {
                        steps,
                        undone: false,
                    }) => Some((i, *steps)),
                    _ => None,
                })
        else {
            return;
        };
        match host.undo(steps) {
            Ok(()) => {
                if let Some(Item::Note(Note::Applied { undone, .. })) = self.items.get_mut(index) {
                    *undone = true;
                }
            }
            Err(e) => self.items.push(Item::Error(Failure::Provider(e))),
        }
    }

    /// Call every frame. Applies what the worker and the keychain have reported and runs the
    /// tools the model asked for. True when the transcript changed, so the frame should be
    /// drawn again.
    pub fn poll(&mut self, host: &mut dyn Host) -> bool {
        let mut changed = self.keys.poll();
        changed |= self.poll_live(host);
        while let Ok((p, result)) = self.models_rx.try_recv() {
            changed = true;
            self.models.insert(
                p,
                match result {
                    Ok(list) => ModelList::Ready(list),
                    Err(f) => ModelList::Failed(f),
                },
            );
        }
        if self.deferred.is_some() && self.keys.state(self.settings.provider) != KeyState::Loading {
            if let Some(text) = self.deferred.take() {
                self.start(host, &text);
                changed = true;
            }
        }
        if self
            .parked
            .as_ref()
            .is_some_and(|p| host.ready(&p.call.name, &p.call.input))
        {
            if let Some(p) = self.parked.take() {
                changed = true;
                self.perform(host, p.call, p.item, p.changes);
            }
        }
        // The worker's events, one call at a time: it waits for each answer.
        while self.awaiting.is_none() && self.parked.is_none() {
            let Some(run) = &self.run else { break };
            let Ok(event) = run.events.try_recv() else {
                break;
            };
            changed = true;
            match event {
                Event::Push(m) => self.messages.push(m),
                Event::Say(t) => self.items.push(Item::Assistant(t)),
                Event::Note(n) => self.items.push(Item::Note(n)),
                Event::Call(call) => self.begin_call(host, call),
                Event::Review => {
                    let found = host
                        .review()
                        .map(|f| f.trim().to_string())
                        .unwrap_or_default();
                    if !found.is_empty() {
                        self.items.push(Item::Note(Note::Checked));
                    }
                    self.answer(Answer {
                        call_id: REVIEW_ID.into(),
                        content: found,
                        is_error: false,
                        images: Vec::new(),
                        changed: false,
                    });
                }
                Event::Finished => self.finish(host, None),
                Event::Failed(f) => self.finish(host, Some(f)),
            }
        }
        if self.awaiting.as_ref().is_some_and(|a| a.decision.is_some()) {
            changed = true;
            self.carry_out(host);
        }
        changed
    }

    fn begin_call(&mut self, host: &mut dyn Host, call: ToolCall) {
        let spec = self.tools.iter().find(|t| t.name == call.name).cloned();
        let Some(spec) = spec else {
            self.items.push(Item::Tool(ToolItem {
                name: call.name.clone(),
                summary: call.name.clone(),
                detail: String::new(),
                changes: false,
                state: ToolState::Failed("No such tool.".into()),
            }));
            self.answer(Answer::error(
                call.id,
                format!(
                    "There is no tool called {}. The tools are: {}.",
                    call.name,
                    self.tools
                        .iter()
                        .map(|t| t.name.as_str())
                        .collect::<Vec<_>>()
                        .join(", ")
                ),
            ));
            return;
        };
        let summary = host
            .describe(&call.name, &call.input)
            .unwrap_or_else(|| summarize(&call.name, &call.input));
        let detail = serde_json::to_string_pretty(&call.input).unwrap_or_default();
        let changes = !spec.read_only;
        let waits = changes && !self.turn_auto;
        self.items.push(Item::Tool(ToolItem {
            name: call.name.clone(),
            summary,
            detail: crate::wire::truncate(&detail, 4000),
            changes,
            state: if waits {
                ToolState::Waiting
            } else {
                ToolState::Done
            },
        }));
        let item = self.items.len() - 1;
        if waits {
            self.awaiting = Some(Awaiting {
                call,
                item,
                decision: None,
            });
        } else {
            self.execute(host, call, item, changes);
        }
    }

    fn carry_out(&mut self, host: &mut dyn Host) {
        let Some(a) = self.awaiting.take() else {
            return;
        };
        match a.decision {
            Some(Decision::Skip) | None => {
                self.set_state(a.item, ToolState::Skipped);
                self.answer(Answer::error(
                    a.call.id,
                    "The person chose not to apply this change. Nothing was changed. \
Ask what they would like instead."
                        .into(),
                ));
            }
            Some(d) => {
                if d == Decision::ApplyAll {
                    self.turn_auto = true;
                }
                self.execute(host, a.call, a.item, true);
            }
        }
    }

    /// Runs the call, or leaves it for [`Assistant::poll`] while the app cannot answer it yet.
    fn execute(&mut self, host: &mut dyn Host, call: ToolCall, item: usize, changes: bool) {
        if host.ready(&call.name, &call.input) {
            self.perform(host, call, item, changes);
        } else {
            self.set_state(item, ToolState::Working);
            self.parked = Some(Parked {
                call,
                item,
                changes,
            });
        }
    }

    fn perform(&mut self, host: &mut dyn Host, call: ToolCall, item: usize, changes: bool) {
        let answer = match host.call_rich(&call.name, &call.input) {
            Ok(out) => {
                self.set_state(item, ToolState::Done);
                Answer {
                    call_id: call.id,
                    content: render(&out.value),
                    is_error: false,
                    // A model that was not offered pictures is never sent one.
                    images: if self.settings.pictures() {
                        out.images
                    } else {
                        Vec::new()
                    },
                    changed: changes,
                }
            }
            Err(e) => {
                self.set_state(item, ToolState::Failed(crate::wire::truncate(&e, 300)));
                // A tool that failed half way may still have changed something.
                Answer {
                    changed: changes,
                    ..Answer::error(call.id, e)
                }
            }
        };
        self.answer(answer);
    }

    fn set_state(&mut self, item: usize, state: ToolState) {
        if let Some(Item::Tool(t)) = self.items.get_mut(item) {
            t.state = state;
        }
    }

    fn answer(&self, a: Answer) {
        if let Some(run) = &self.run {
            let _ = run.answers.send(a);
        }
    }

    fn finish(&mut self, host: &mut dyn Host, failure: Option<Failure>) {
        self.run = None;
        self.awaiting = None;
        self.parked = None;
        match failure {
            Some(Failure::Cancelled) => self.items.push(Item::Note(Note::Stopped)),
            Some(f) => self.items.push(Item::Error(f)),
            None => {}
        }
        let steps = host.undo_depth().saturating_sub(self.undo_base);
        if steps > 0 {
            self.items.push(Item::Note(Note::Applied {
                steps,
                undone: false,
            }));
        }
    }
}

/// The program an agent starts: this one, or the AppImage it runs from, whose inside has another
/// address each time.
fn program() -> Option<String> {
    let path = std::env::var_os("APPIMAGE")
        .map(std::path::PathBuf::from)
        .or_else(|| std::env::current_exe().ok())?;
    path.to_str().map(str::to_string)
}

/// The tool's output as the model reads it.
fn render(v: &Value) -> String {
    let text = match v {
        Value::String(s) => s.clone(),
        other => serde_json::to_string(other).unwrap_or_default(),
    };
    if text.chars().count() <= MAX_TOOL_OUTPUT {
        return if text.is_empty() {
            "Done.".into()
        } else {
            text
        };
    }
    let kept: String = text.chars().take(MAX_TOOL_OUTPUT).collect();
    let more = text.chars().count() - MAX_TOOL_OUTPUT;
    format!("{kept}\n…[{more} more characters were cut; ask for a smaller part]")
}

/// `name(a=1, b="x")`, short.
pub fn summarize(name: &str, input: &Value) -> String {
    let args = match input.as_object() {
        Some(o) if !o.is_empty() => o
            .iter()
            .map(|(k, v)| {
                let v = match v {
                    Value::String(s) => format!("\"{}\"", crate::wire::truncate(s, 40)),
                    other => crate::wire::truncate(&other.to_string(), 40),
                };
                format!("{k}={v}")
            })
            .collect::<Vec<_>>()
            .join(", "),
        _ => String::new(),
    };
    crate::wire::truncate(&format!("{name}({args})"), 160)
}

struct Job {
    app: String,
    endpoint: Endpoint,
    model: String,
    system: String,
    messages: Vec<Message>,
    tools: Vec<ToolSpec>,
    events: Sender<Event>,
    answers: Receiver<Answer>,
    cancel: Arc<AtomicBool>,
    wake: Waker,
}

/// The worker: model turn, tool calls, model turn… until the model has said its piece.
fn work(job: Job) {
    let send = |e: Event| {
        let _ = job.events.send(e);
        (job.wake)();
    };
    let mut messages = job.messages.clone();
    // Whether the document changed since the app last checked it, and how often it has.
    let mut dirty = false;
    let mut reviews = 0;
    for _ in 0..MAX_STEPS {
        if job.cancel.load(Ordering::Relaxed) {
            return send(Event::Failed(Failure::Cancelled));
        }
        let request = for_request(&messages, HISTORY_BUDGET);
        let reply = match transport::complete(
            &job.endpoint,
            &job.model,
            &job.system,
            &request,
            &job.tools,
            &job.cancel,
        ) {
            Ok(r) => r,
            Err(f) => return send(Event::Failed(f)),
        };
        let assistant = Message::assistant(reply.text.clone(), reply.calls.clone());
        if !assistant.parts.is_empty() {
            messages.push(assistant.clone());
            send(Event::Push(assistant));
        }
        if !reply.text.trim().is_empty() {
            send(Event::Say(reply.text.clone()));
        }
        if reply.calls.is_empty() {
            match reply.stop {
                Stop::Length => send(Event::Note(Note::Truncated)),
                Stop::Refused => send(Event::Note(Note::Refused)),
                _ => {
                    if dirty && reviews < MAX_REVIEWS && !job.cancel.load(Ordering::Relaxed) {
                        dirty = false;
                        reviews += 1;
                        send(Event::Review);
                        let found = wait_for(&job, REVIEW_ID).content;
                        if !found.trim().is_empty() && !job.cancel.load(Ordering::Relaxed) {
                            let message = Message::user(prompt::review(&job.app, &found), None);
                            messages.push(message.clone());
                            send(Event::Push(message));
                            continue;
                        }
                    }
                    if reply.text.trim().is_empty() {
                        send(Event::Note(Note::Empty));
                    }
                }
            }
            return send(Event::Finished);
        }
        let mut results = Vec::new();
        for call in &reply.calls {
            let result = if job.cancel.load(Ordering::Relaxed) {
                cancelled(&call.id)
            } else {
                send(Event::Call(call.clone()));
                let answer = wait_for(&job, &call.id);
                dirty |= answer.changed;
                ToolResult {
                    call_id: answer.call_id,
                    content: answer.content,
                    is_error: answer.is_error,
                    images: answer.images,
                }
            };
            results.push(result);
        }
        let message = Message::tool_results(results);
        messages.push(message.clone());
        send(Event::Push(message));
    }
    send(Event::Failed(Failure::TooManySteps))
}

fn cancelled(call_id: &str) -> ToolResult {
    ToolResult {
        call_id: call_id.to_string(),
        content: "The person stopped the assistant before this ran.".into(),
        is_error: true,
        images: Vec::new(),
    }
}

/// Waits for the app's answer to the call `id`. A stop gives an answer too: the conversation
/// must hold a result for every call.
fn wait_for(job: &Job, id: &str) -> Answer {
    let stopped = || {
        let r = cancelled(id);
        Answer::error(r.call_id, r.content)
    };
    loop {
        match job.answers.recv_timeout(Duration::from_millis(200)) {
            Ok(a) if a.call_id == id => return a,
            Ok(_) => {}
            Err(RecvTimeoutError::Timeout) => {
                if job.cancel.load(Ordering::Relaxed) {
                    return stopped();
                }
            }
            Err(RecvTimeoutError::Disconnected) => return stopped(),
        }
    }
}

#[cfg(test)]
mod tests;
