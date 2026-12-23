//! The running app as an MCP server, when the person allows it in Preferences.
//!
//! An agent on this computer (Claude Desktop, Claude Code, an editor) starts the app's own
//! program with `--mcp`. That process is a pipe ([`stdio`]): it finds the open app, proves it is
//! the same person's, and passes messages both ways. The app answers them on its own thread,
//! between frames, through the [`Host`] the chat uses ([`Live::poll`]), so what the agent does
//! shows on screen as it happens and one undo takes back each step.
//!
//! Nothing listens until the person turns it on. The port is on the loopback address only, and
//! each start of the app makes a new secret, kept in a file only the person's account can read:
//! another account on the same computer, or a web page, can reach the port but not use it.

use std::io::{BufRead, BufReader, ErrorKind, Read, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicUsize, Ordering};
use std::sync::mpsc::{channel, sync_channel, Receiver, RecvTimeoutError, SyncSender};
use std::sync::Arc;
use std::time::{Duration, Instant};

use serde_json::{json, Value};

use crate::agent::Waker;
use crate::host::Host;
use crate::mcp::Server;
use crate::settings::{default_dir, Store};

/// The argument that makes the app's program the pipe.
pub const ARGUMENT: &str = "--mcp";

/// The longest message taken from a client.
const MAX_LINE: usize = 16 * 1024 * 1024;
/// The longest answer the pipe takes from the app; pictures are large.
const MAX_REPLY: usize = 256 * 1024 * 1024;
const MAX_CLIENTS: usize = 8;
/// How long a client has to say the secret.
const HELLO: Duration = Duration::from_secs(5);
/// How long the app has to answer one message.
const ANSWER: Duration = Duration::from_secs(120);
/// How much of a frame agents may use before the window is drawn again.
const FRAME: Duration = Duration::from_millis(40);
/// How long an app just opened has to be ready.
const OPENING: Duration = Duration::from_secs(40);

const QUEUED: u8 = 0;
const STARTED: u8 = 1;
const DROPPED: u8 = 2;

struct Request {
    line: String,
    reply: SyncSender<String>,
    state: Arc<AtomicU8>,
}

/// The app's end: listens while it lives.
pub struct Live {
    server: Server,
    requests: Receiver<Request>,
    /// Asked, and waiting for work the app has in the background.
    held: Vec<Request>,
    port: u16,
    stop: Arc<AtomicBool>,
    file: PathBuf,
    secret: String,
    wake: Waker,
}

impl Live {
    /// Starts listening for agents of `app` (its machine name).
    pub fn start(app: &str, version: &str, wake: Waker) -> std::io::Result<Live> {
        let dir = default_dir().ok_or_else(|| std::io::Error::other("no configuration folder"))?;
        Live::start_in(&dir, app, version, wake)
    }

    fn start_in(dir: &Path, app: &str, version: &str, wake: Waker) -> std::io::Result<Live> {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?;
        let port = listener.local_addr()?.port();
        let secret = secret()?;
        let file = address_file(dir, app);
        write_private(&file, &json!({"port": port, "secret": secret}).to_string())?;
        let stop = Arc::new(AtomicBool::new(false));
        let (tx, requests) = channel();
        {
            let (stop, secret, wake) = (stop.clone(), secret.clone(), wake.clone());
            std::thread::spawn(move || {
                let clients = Arc::new(AtomicUsize::new(0));
                for stream in listener.incoming() {
                    if stop.load(Ordering::Relaxed) {
                        return;
                    }
                    let Ok(stream) = stream else {
                        std::thread::sleep(Duration::from_millis(50));
                        continue;
                    };
                    if clients.fetch_add(1, Ordering::AcqRel) >= MAX_CLIENTS {
                        clients.fetch_sub(1, Ordering::AcqRel);
                        continue;
                    }
                    let (tx, secret, wake, clients, stop) = (
                        tx.clone(),
                        secret.clone(),
                        wake.clone(),
                        clients.clone(),
                        stop.clone(),
                    );
                    std::thread::spawn(move || {
                        let _ = attend(stream, &secret, &stop, |r| {
                            let sent = tx.send(r).is_ok();
                            wake();
                            sent
                        });
                        clients.fetch_sub(1, Ordering::AcqRel);
                    });
                }
            });
        }
        Ok(Live {
            server: Server::new(app, version),
            requests,
            held: Vec::new(),
            port,
            stop,
            file,
            secret,
            wake,
        })
    }

    /// Answers what agents asked since the last frame. True when something was answered, so the
    /// frame should be drawn again.
    pub fn poll(&mut self, host: &mut dyn Host) -> bool {
        let start = Instant::now();
        let mut answered = false;
        let mut asked = std::mem::take(&mut self.held);
        asked.extend(self.requests.try_iter());
        let mut asked = asked.into_iter();
        for r in asked.by_ref() {
            // Whoever asked gave up: there is nothing to answer.
            if r.state.load(Ordering::Acquire) == DROPPED {
                continue;
            }
            if !self.server.ready(host, &r.line) {
                self.held.push(r);
                continue;
            }
            let mine = r
                .state
                .compare_exchange(QUEUED, STARTED, Ordering::AcqRel, Ordering::Acquire)
                .is_ok();
            if mine {
                let reply = self.server.line(host, &r.line).unwrap_or_default();
                let _ = r.reply.try_send(reply);
                answered = true;
            }
            if start.elapsed() > FRAME {
                (self.wake)();
                break;
            }
        }
        self.held.extend(asked);
        answered
    }
}

impl Drop for Live {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        // Wakes the listener so its thread ends and the port closes.
        let _ = TcpStream::connect_timeout(
            &SocketAddr::from((Ipv4Addr::LOCALHOST, self.port)),
            Duration::from_millis(200),
        );
        // Another window of the app may have written its own since.
        if read_address(&self.file).is_some_and(|(_, s)| s == self.secret) {
            let _ = std::fs::remove_file(&self.file);
        }
    }
}

/// One client: the secret, then a message a line, each answered with a line (empty when the
/// message needs no answer).
fn attend(
    stream: TcpStream,
    secret: &str,
    stop: &AtomicBool,
    send: impl Fn(Request) -> bool,
) -> std::io::Result<()> {
    stream.set_nodelay(true)?;
    stream.set_read_timeout(Some(HELLO))?;
    stream.set_write_timeout(Some(Duration::from_secs(30)))?;
    let mut out = stream.try_clone()?;
    let mut input = BufReader::new(stream);
    let hello = read_line(&mut input, 1024)?.unwrap_or_default();
    if !same(hello.trim().as_bytes(), secret.as_bytes()) {
        return Ok(());
    }
    out.write_all(b"ok\n")?;
    input.get_ref().set_read_timeout(None)?;
    while let Some(line) = read_line(&mut input, MAX_LINE)? {
        if stop.load(Ordering::Relaxed) {
            return Ok(());
        }
        let id = serde_json::from_str::<Value>(&line)
            .ok()
            .and_then(|m| m.get("id").cloned());
        let (tx, rx) = sync_channel(1);
        let state = Arc::new(AtomicU8::new(QUEUED));
        let sent = send(Request {
            line,
            reply: tx,
            state: state.clone(),
        });
        if !sent {
            return Ok(());
        }
        let reply = match rx.recv_timeout(ANSWER) {
            Ok(r) => r,
            Err(RecvTimeoutError::Disconnected) => return Ok(()),
            Err(RecvTimeoutError::Timeout) => {
                let unstarted = state
                    .compare_exchange(QUEUED, DROPPED, Ordering::AcqRel, Ordering::Acquire)
                    .is_ok();
                let why = if unstarted {
                    "the app is busy and did not start this; nothing was changed, so try again"
                } else {
                    "the app is still working on this; read its state before trying again"
                };
                id.map(|id| problem(&id, why)).unwrap_or_default()
            }
        };
        out.write_all(reply.as_bytes())?;
        out.write_all(b"\n")?;
    }
    Ok(())
}

fn problem(id: &Value, message: &str) -> String {
    json!({"jsonrpc": "2.0", "id": id, "error": {"code": -32000, "message": message}}).to_string()
}

/// The pipe: call it first thing in `main` when the program was started with [`ARGUMENT`], and
/// exit with what it returns. It passes messages between the agent that started it and the
/// running app, which it opens when it is closed. `title` is the app's name as the person reads
/// it.
pub fn stdio(app: &str, title: &str) -> std::io::Result<()> {
    let mut pipe = Pipe {
        dir: default_dir(),
        app: app.into(),
        title: title.into(),
        link: None,
        open: true,
    };
    pipe.run(std::io::stdin().lock(), std::io::stdout().lock())
}

/// Whether the program was started as the pipe.
pub fn wanted() -> bool {
    std::env::args_os().nth(1).is_some_and(|a| a == ARGUMENT)
}

struct Pipe {
    dir: Option<PathBuf>,
    app: String,
    title: String,
    link: Option<(BufReader<TcpStream>, TcpStream)>,
    /// Open the app when it is not running.
    open: bool,
}

impl Pipe {
    fn run(&mut self, mut input: impl BufRead, mut output: impl Write) -> std::io::Result<()> {
        while let Some(line) = read_line(&mut input, MAX_LINE)? {
            if line.trim().is_empty() {
                continue;
            }
            let reply = match self.pass(&line) {
                Ok(r) => r,
                Err(e) => {
                    self.link = None;
                    // Only a request is answered; a notification that did not arrive is lost.
                    serde_json::from_str::<Value>(&line)
                        .ok()
                        .and_then(|m| m.get("id").cloned())
                        .map(|id| problem(&id, &e))
                        .unwrap_or_default()
                }
            };
            if !reply.is_empty() {
                output.write_all(reply.as_bytes())?;
                output.write_all(b"\n")?;
                output.flush()?;
            }
        }
        Ok(())
    }

    fn pass(&mut self, line: &str) -> Result<String, String> {
        if self.link.is_none() {
            self.link = Some(self.reach()?);
        }
        let title = &self.title;
        let lost = |_| {
            format!(
                "{title} was closed while it worked; open it and read its state before going on"
            )
        };
        let (reader, writer) = self.link.as_mut().ok_or("not connected")?;
        writer
            .write_all(format!("{}\n", line.trim_end()).as_bytes())
            .map_err(lost)?;
        match read_line(reader, MAX_REPLY).map_err(lost)? {
            Some(r) => Ok(r.trim_end().to_string()),
            None => Err(lost(std::io::Error::from(ErrorKind::UnexpectedEof))),
        }
    }

    fn reach(&self) -> Result<(BufReader<TcpStream>, TcpStream), String> {
        let title = &self.title;
        let dir = self.dir.as_deref().ok_or("no configuration folder")?;
        if let Some(link) = connect(dir, &self.app) {
            return Ok(link);
        }
        if !Store::in_dir(Some(dir.into()), Some(&self.app))
            .load()
            .agents
        {
            return Err(format!("{title} does not let agents in. In {title}, open Preferences > Assistant and turn on \"Let agents on this computer work in Nodalia apps\"."));
        }
        if self.open {
            let _ = std::env::current_exe().and_then(|exe| {
                std::process::Command::new(exe)
                    .stdin(std::process::Stdio::null())
                    .stdout(std::process::Stdio::null())
                    .stderr(std::process::Stdio::null())
                    .spawn()
            });
            let start = Instant::now();
            while start.elapsed() < OPENING {
                std::thread::sleep(Duration::from_millis(250));
                if let Some(link) = connect(dir, &self.app) {
                    return Ok(link);
                }
            }
        }
        Err(format!("{title} is not open. Open it and try again."))
    }
}

fn connect(dir: &Path, app: &str) -> Option<(BufReader<TcpStream>, TcpStream)> {
    let (port, secret) = read_address(&address_file(dir, app))?;
    let at = SocketAddr::from((Ipv4Addr::LOCALHOST, port));
    let mut stream = TcpStream::connect_timeout(&at, Duration::from_secs(2)).ok()?;
    stream.set_nodelay(true).ok()?;
    stream.set_read_timeout(Some(HELLO)).ok()?;
    stream.write_all(format!("{secret}\n").as_bytes()).ok()?;
    let mut reader = BufReader::new(stream.try_clone().ok()?);
    // A stale file can name a port something else took: only the app says this.
    if read_line(&mut reader, 64).ok()??.trim() != "ok" {
        return None;
    }
    // The app answers for itself within `ANSWER`; past that it is gone.
    let patience = ANSWER + Duration::from_secs(10);
    stream.set_read_timeout(Some(patience)).ok()?;
    Some((reader, stream))
}

fn address_file(dir: &Path, app: &str) -> PathBuf {
    dir.join(format!("agents-{app}.json"))
}

fn read_address(file: &Path) -> Option<(u16, String)> {
    let v: Value = serde_json::from_str(&std::fs::read_to_string(file).ok()?).ok()?;
    let port = v.get("port")?.as_u64()?.try_into().ok()?;
    Some((port, v.get("secret")?.as_str()?.to_string()))
}

/// A line without its end; `None` when the stream closed. A longer one than `max` is an error.
fn read_line(input: &mut impl BufRead, max: usize) -> std::io::Result<Option<String>> {
    let mut bytes = Vec::new();
    let limit = u64::try_from(max).unwrap_or(u64::MAX).saturating_add(1);
    let n = input.by_ref().take(limit).read_until(b'\n', &mut bytes)?;
    if n == 0 {
        return Ok(None);
    }
    if bytes.last() == Some(&b'\n') {
        bytes.pop();
    } else if n > max {
        return Err(std::io::Error::new(
            ErrorKind::InvalidData,
            "the message is too long",
        ));
    }
    String::from_utf8(bytes)
        .map(Some)
        .map_err(|e| std::io::Error::new(ErrorKind::InvalidData, e))
}

fn secret() -> std::io::Result<String> {
    let mut bytes = [0u8; 32];
    getrandom::fill(&mut bytes).map_err(|e| std::io::Error::other(e.to_string()))?;
    Ok(bytes.iter().map(|b| format!("{b:02x}")).collect())
}

/// Compares without telling by its time how much was right.
fn same(a: &[u8], b: &[u8]) -> bool {
    a.len() == b.len() && a.iter().zip(b).fold(0u8, |d, (x, y)| d | (x ^ y)) == 0
}

/// Writes a file only this account can read, whole or not at all.
fn write_private(path: &Path, text: &str) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let tmp = path.with_extension(format!("{}.tmp", std::process::id()));
    let _ = std::fs::remove_file(&tmp);
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    options.open(&tmp)?.write_all(text.as_bytes())?;
    std::fs::rename(&tmp, path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mcp::tests::Page;

    struct Dir(PathBuf);

    impl Dir {
        fn new(name: &str) -> Dir {
            let dir = std::env::temp_dir().join(format!(
                "nodalia-live-{name}-{}-{}",
                std::process::id(),
                secret().unwrap()
            ));
            std::fs::create_dir_all(&dir).unwrap();
            Dir(dir)
        }
    }

    impl Drop for Dir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn pipe(dir: &Dir) -> Pipe {
        Pipe {
            dir: Some(dir.0.clone()),
            app: "forja".into(),
            title: "Forja".into(),
            link: None,
            open: false,
        }
    }

    fn start(dir: &Dir) -> Live {
        Live::start_in(&dir.0, "forja", "1.0.0", Arc::new(|| {})).unwrap()
    }

    /// Runs `lines` through a pipe on another thread while this one answers as the app.
    fn talk(live: &mut Live, page: &mut Page, mut pipe: Pipe, lines: &str) -> Vec<Value> {
        let lines = lines.to_string();
        let agent = std::thread::spawn(move || {
            let mut out = Vec::new();
            pipe.run(lines.as_bytes(), &mut out).unwrap();
            out
        });
        while !agent.is_finished() {
            live.poll(page);
            std::thread::sleep(Duration::from_millis(1));
        }
        String::from_utf8(agent.join().unwrap())
            .unwrap()
            .lines()
            .map(|l| serde_json::from_str(l).unwrap())
            .collect()
    }

    #[test]
    fn an_agent_works_in_the_open_app() {
        let dir = Dir::new("works");
        let mut live = start(&dir);
        let mut page = Page::default();
        let lines = [
            r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}"#,
            r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#,
            r#"{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"write","arguments":{"text":"hola"}}}"#,
        ]
        .join("\n");
        let replies = talk(&mut live, &mut page, pipe(&dir), &lines);
        assert_eq!(replies.len(), 2);
        assert_eq!(replies[1]["id"], 2);
        assert_eq!(page.text, "hola");
    }

    #[test]
    fn a_tool_that_waits_does_not_hold_the_window_or_the_other_agents() {
        let dir = Dir::new("waits");
        let mut live = start(&dir);
        let mut page = Page {
            busy: usize::MAX,
            ..Page::default()
        };
        let agent = |line: &'static str| {
            let mut p = pipe(&dir);
            std::thread::spawn(move || {
                let mut out = Vec::new();
                p.run(line.as_bytes(), &mut out).unwrap();
                String::from_utf8(out).unwrap()
            })
        };
        let waiting = agent(
            r#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"view","arguments":{}}}"#,
        );
        while live.held.is_empty() {
            live.poll(&mut page);
        }
        let other = agent(
            r#"{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"write","arguments":{"text":"hola"}}}"#,
        );
        while !other.is_finished() {
            live.poll(&mut page);
        }
        assert_eq!(page.text, "hola");
        assert!(!waiting.is_finished());
        page.busy = 0;
        while !waiting.is_finished() {
            live.poll(&mut page);
        }
        assert!(waiting.join().unwrap().contains("the page"));
        assert!(live.held.is_empty());
    }

    #[test]
    fn the_secret_is_needed_and_private() {
        let dir = Dir::new("secret");
        let live = start(&dir);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(&live.file).unwrap().permissions().mode();
            assert_eq!(mode & 0o777, 0o600);
        }
        for hello in ["wrong\n", "\n", "GET / HTTP/1.1\r\n"] {
            let mut s = TcpStream::connect((Ipv4Addr::LOCALHOST, live.port)).unwrap();
            s.write_all(hello.as_bytes()).unwrap();
            let _ = s.write_all(b"{\"id\":1,\"method\":\"ping\"}\n");
            let mut got = Vec::new();
            let _ = s.read_to_end(&mut got);
            assert!(got.is_empty(), "{hello:?}");
        }
        assert!(live.requests.try_recv().is_err());
    }

    #[test]
    fn a_closed_app_is_explained() {
        let dir = Dir::new("closed");
        let ping = "{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"ping\"}\n";
        let says = |p: &mut Pipe| {
            let mut out = Vec::new();
            p.run(ping.as_bytes(), &mut out).unwrap();
            String::from_utf8(out).unwrap()
        };
        assert!(says(&mut pipe(&dir)).contains("does not let agents in"));
        std::fs::write(dir.0.join("assistant.json"), r#"{"agents": true}"#).unwrap();
        assert!(says(&mut pipe(&dir)).contains("is not open"));
        // A file left behind by an app that ended badly.
        std::fs::write(
            address_file(&dir.0, "forja"),
            r#"{"port": 1, "secret": "x"}"#,
        )
        .unwrap();
        assert!(says(&mut pipe(&dir)).contains("is not open"));
    }

    #[test]
    fn the_address_goes_with_the_app_that_wrote_it() {
        let dir = Dir::new("address");
        let first = start(&dir);
        let second = start(&dir);
        let file = address_file(&dir.0, "forja");
        drop(first);
        assert_eq!(read_address(&file).unwrap().0, second.port);
        drop(second);
        assert!(!file.exists());
    }

    #[test]
    fn long_lines_are_refused() {
        let mut long = std::io::Cursor::new(vec![b'a'; 100]);
        assert!(read_line(&mut long, 10).is_err());
        let mut exact = std::io::Cursor::new(b"0123456789\nrest".to_vec());
        assert_eq!(
            read_line(&mut exact, 10).unwrap().as_deref(),
            Some("0123456789")
        );
        assert_eq!(read_line(&mut exact, 10).unwrap().as_deref(), Some("rest"));
        assert_eq!(read_line(&mut exact, 10).unwrap(), None);
    }
}
