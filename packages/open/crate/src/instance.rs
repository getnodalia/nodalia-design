//! One app per user on Linux, Windows and the BSDs: a file opened from the file manager while the
//! app runs opens in that app, which the person sees come forward, instead of in a second process.
//!
//! The running app (the primary) listens on a loopback port and writes the port and two random
//! strings to `instance.json`, readable by its owner only. A later launch with files connects.
//! The primary greets it with the first string, which only a process that could read the file (or
//! is the primary) knows, so a launch never hands its file names to whatever else took the port
//! of an app that crashed. Only then does the launch send the second string, the token, and the
//! absolute paths of its files, as one JSON line. The primary checks the token, keeps the paths
//! that are existing files, acknowledges, and queues them in the [`Inbox`]; the launch exits.
//! Anything else (no endpoint file, no listener, a wrong greeting, no answer in time) starts the
//! launch as an app of its own, which replaces a stale endpoint file. Nothing received is ever run.

use std::fs;
use std::hash::{BuildHasher, Hasher, RandomState};
use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde_json::{json, Value};

use crate::inbox::{Inbox, Request};

/// The endpoint file's name inside the state folder.
pub(crate) const FILE_NAME: &str = "instance.json";
/// The longest message either side reads, and the longest endpoint file.
const MAX_MESSAGE: u64 = 64 * 1024;
/// The most files one launch hands over.
const MAX_FILES: usize = 256;
/// A live primary's kernel accepts at once, even while its window is busy.
const CONNECT_TIMEOUT: Duration = Duration::from_millis(500);
/// How long the primary waits on one launch; it serves launches one at a time.
const SERVER_TIMEOUT: Duration = Duration::from_secs(2);
/// How long a launch waits on the primary: longer than a launch served before it can take.
const CLIENT_TIMEOUT: Duration = Duration::from_secs(5);

/// What this launch does about an app already running.
pub(crate) enum Start {
    /// The running app took the files: this launch exits.
    Forwarded,
    /// This launch runs; `Some` while later launches can hand it their files.
    Running(Option<Primary>),
}

/// The app that later launches hand their files to. Dropping it stops listening and removes the
/// endpoint file (unless a newer app has already replaced it).
pub(crate) struct Primary {
    path: PathBuf,
    token: String,
    addr: SocketAddr,
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

/// Hand `files` to the app that wrote `<dir>/instance.json`, or become the app later launches
/// hand theirs to. `forward` is false for a launch that must keep its files (`--new-instance`,
/// automation): it still becomes the primary unless `listen` is false too.
pub(crate) fn start(
    dir: &Path,
    files: &[PathBuf],
    forward: bool,
    listen: bool,
    inbox: &Inbox,
) -> Start {
    let path = dir.join(FILE_NAME);
    if forward && !files.is_empty() && forward_to(&path, files) {
        return Start::Forwarded;
    }
    if !listen {
        return Start::Running(None);
    }
    Start::Running(Primary::listen(dir, inbox.clone()).ok())
}

/// Try to hand `files` to the primary named by the endpoint file `path`.
fn forward_to(path: &Path, files: &[PathBuf]) -> bool {
    let Some(endpoint) = read_endpoint(path) else {
        return false;
    };
    let paths: Vec<&str> = files
        .iter()
        .filter_map(|f| f.to_str())
        .take(MAX_FILES)
        .collect();
    if paths.is_empty() {
        return false;
    }
    handshake(&endpoint, &paths).unwrap_or(false)
}

fn handshake(endpoint: &Endpoint, paths: &[&str]) -> io::Result<bool> {
    let addr = SocketAddr::from((Ipv4Addr::LOCALHOST, endpoint.port));
    let stream = TcpStream::connect_timeout(&addr, CONNECT_TIMEOUT)?;
    stream.set_read_timeout(Some(CLIENT_TIMEOUT))?;
    stream.set_write_timeout(Some(CLIENT_TIMEOUT))?;
    let mut reader = BufReader::new((&stream).take(MAX_MESSAGE));
    let greeting = read_line(&mut reader)?;
    if greeting.trim_end() != endpoint.hello {
        return Ok(false);
    }
    let message = json!({ "token": endpoint.token, "files": paths });
    let mut out = &stream;
    writeln!(out, "{message}")?;
    out.flush()?;
    let reply = read_line(&mut reader)?;
    Ok(reply.trim_end() == "ok")
}

fn read_line(reader: &mut impl BufRead) -> io::Result<String> {
    let mut line = String::new();
    reader.read_line(&mut line)?;
    if line.is_empty() {
        return Err(io::ErrorKind::UnexpectedEof.into());
    }
    Ok(line)
}

struct Endpoint {
    port: u16,
    hello: String,
    token: String,
}

fn read_endpoint(path: &Path) -> Option<Endpoint> {
    let mut text = String::new();
    fs::File::open(path)
        .ok()?
        .take(MAX_MESSAGE)
        .read_to_string(&mut text)
        .ok()?;
    let v: Value = serde_json::from_str(&text).ok()?;
    Some(Endpoint {
        port: u16::try_from(v.get("port")?.as_u64()?).ok()?,
        hello: v.get("hello")?.as_str()?.to_owned(),
        token: v.get("token")?.as_str()?.to_owned(),
    })
}

impl Primary {
    fn listen(dir: &Path, inbox: Inbox) -> io::Result<Primary> {
        create_private_dir(dir)?;
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?;
        let addr = listener.local_addr()?;
        let hello = random_string();
        let token = random_string();
        let path = dir.join(FILE_NAME);
        write_private(
            &path,
            &json!({ "port": addr.port(), "hello": hello, "token": token }).to_string(),
        )?;
        let stop = Arc::new(AtomicBool::new(false));
        let thread = {
            let (stop, token) = (Arc::clone(&stop), token.clone());
            thread::Builder::new()
                .name("nodalia-open".into())
                .spawn(move || serve(&listener, &hello, &token, &inbox, &stop))?
        };
        Ok(Primary {
            path,
            token,
            addr,
            stop,
            thread: Some(thread),
        })
    }
}

impl Drop for Primary {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        // `accept` blocks: a connection of our own wakes it so it sees the flag.
        let _ = TcpStream::connect_timeout(&self.addr, CONNECT_TIMEOUT);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
        // A newer app may have replaced the file; leave its endpoint alone.
        if read_endpoint(&self.path).is_some_and(|e| e.token == self.token) {
            let _ = fs::remove_file(&self.path);
        }
    }
}

fn serve(listener: &TcpListener, hello: &str, token: &str, inbox: &Inbox, stop: &AtomicBool) {
    for stream in listener.incoming() {
        if stop.load(Ordering::SeqCst) {
            return;
        }
        let Ok(stream) = stream else { continue };
        // A launch that fails or stalls costs the next one at most `SERVER_TIMEOUT`.
        let _ = serve_one(stream, hello, token, inbox);
    }
}

fn serve_one(stream: TcpStream, hello: &str, token: &str, inbox: &Inbox) -> io::Result<()> {
    stream.set_read_timeout(Some(SERVER_TIMEOUT))?;
    stream.set_write_timeout(Some(SERVER_TIMEOUT))?;
    let mut out = &stream;
    writeln!(out, "{hello}")?;
    let mut reader = BufReader::new((&stream).take(MAX_MESSAGE));
    let line = read_line(&mut reader)?;
    let message: Value =
        serde_json::from_str(&line).map_err(|_| io::Error::from(io::ErrorKind::InvalidData))?;
    if message.get("token").and_then(Value::as_str) != Some(token) {
        writeln!(out, "no")?;
        return Ok(());
    }
    let files: Vec<PathBuf> = message
        .get("files")
        .and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .filter_map(Value::as_str)
                .take(MAX_FILES)
                .map(PathBuf::from)
                .filter(|p| p.is_absolute() && p.is_file())
                .collect()
        })
        .unwrap_or_default();
    if !files.is_empty() {
        inbox.push(Request::Open(files));
    }
    writeln!(out, "ok")?;
    out.flush()
}

/// 128 random bits as hex. `RandomState` is seeded by the operating system; the clock and the
/// process id are mixed in so two launches in the same instant still differ.
fn random_string() -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let mut out = String::with_capacity(32);
    for round in 0..2u64 {
        let mut hasher = RandomState::new().build_hasher();
        hasher.write_u128(nanos);
        hasher.write_u32(std::process::id());
        hasher.write_u64(round);
        out.push_str(&format!("{:016x}", hasher.finish()));
    }
    out
}

fn create_private_dir(dir: &Path) -> io::Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(dir)
    }
    #[cfg(not(unix))]
    {
        // The state folder is the user's own on Windows.
        fs::create_dir_all(dir)
    }
}

/// Write `text` to `path` through a temporary file, so a launch never reads half of it.
fn write_private(path: &Path, text: &str) -> io::Result<()> {
    let tmp = path.with_extension(format!("{}.tmp", std::process::id()));
    {
        let mut options = fs::OpenOptions::new();
        options.write(true).create(true).truncate(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        let mut file = options.open(&tmp)?;
        file.write_all(text.as_bytes())?;
        file.sync_all()?;
    }
    fs::rename(&tmp, path).inspect_err(|_| {
        let _ = fs::remove_file(&tmp);
    })
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use std::sync::atomic::AtomicUsize;

    fn scratch(name: &str) -> PathBuf {
        static N: AtomicUsize = AtomicUsize::new(0);
        let dir = std::env::temp_dir().join(format!(
            "nodalia-open-{name}-{}-{}",
            std::process::id(),
            N.fetch_add(1, Ordering::SeqCst)
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn file(dir: &Path, name: &str) -> PathBuf {
        let p = dir.join(name);
        fs::write(&p, b"x").unwrap();
        p
    }

    fn primary(dir: &Path, inbox: &Inbox) -> Primary {
        match start(dir, &[], true, true, inbox) {
            Start::Running(Some(p)) => p,
            _ => panic!("expected a primary"),
        }
    }

    #[test]
    fn a_later_launch_hands_its_files_to_the_running_app() {
        let dir = scratch("forward");
        let inbox = Inbox::new();
        let _primary = primary(&dir, &inbox);
        let a = file(&dir, "a b.dxf");
        let b = file(&dir, "b.dwg");
        let outcome = start(&dir, &[a.clone(), b.clone()], true, true, &Inbox::new());
        assert!(matches!(outcome, Start::Forwarded));
        assert_eq!(inbox.drain(), vec![Request::Open(vec![a, b])]);
    }

    #[test]
    fn files_that_do_not_exist_or_are_relative_are_dropped() {
        let dir = scratch("filter");
        let inbox = Inbox::new();
        let _primary = primary(&dir, &inbox);
        let real = file(&dir, "real.sc");
        let ghost = dir.join("ghost.sc");
        let outcome = start(&dir, &[ghost, real.clone()], true, true, &Inbox::new());
        assert!(matches!(outcome, Start::Forwarded));
        assert_eq!(inbox.drain(), vec![Request::Open(vec![real])]);
        // Only files that do not exist: acknowledged, nothing queued.
        let outcome = start(&dir, &[dir.join("nope.sc")], true, true, &Inbox::new());
        assert!(matches!(outcome, Start::Forwarded));
        assert!(inbox.drain().is_empty());
    }

    #[test]
    fn a_launch_without_files_or_with_new_instance_runs_on_its_own() {
        let dir = scratch("own");
        let inbox = Inbox::new();
        let first = primary(&dir, &inbox);
        let f = file(&dir, "a.txt");
        // No files: nothing to hand over.
        assert!(matches!(
            start(&dir, &[], true, false, &Inbox::new()),
            Start::Running(None)
        ));
        // --new-instance: keeps its files.
        assert!(matches!(
            start(&dir, &[f], false, false, &Inbox::new()),
            Start::Running(None)
        ));
        assert!(inbox.drain().is_empty());
        drop(first);
    }

    #[test]
    fn dropping_the_primary_removes_the_endpoint_and_later_launches_run_alone() {
        let dir = scratch("drop");
        let inbox = Inbox::new();
        let p = primary(&dir, &inbox);
        assert!(dir.join(FILE_NAME).exists());
        drop(p);
        assert!(!dir.join(FILE_NAME).exists());
        let f = file(&dir, "a.txt");
        assert!(matches!(
            start(&dir, &[f], true, false, &Inbox::new()),
            Start::Running(None)
        ));
    }

    #[test]
    fn a_stale_endpoint_is_replaced() {
        let dir = scratch("stale");
        // Port 9 (discard) is closed on every test machine; nothing listens, the connect fails.
        fs::write(dir.join(FILE_NAME), r#"{"port":9,"hello":"h","token":"t"}"#).unwrap();
        let f = file(&dir, "a.txt");
        let inbox = Inbox::new();
        let Start::Running(Some(p)) = start(&dir, &[f], true, true, &inbox) else {
            panic!("should run as the primary")
        };
        let fresh = read_endpoint(&dir.join(FILE_NAME)).unwrap();
        assert_eq!(fresh.token, p.token);
        assert_ne!(fresh.port, 9);
    }

    #[test]
    fn garbage_in_the_endpoint_file_is_ignored() {
        let dir = scratch("garbage");
        for junk in [
            "",
            "not json",
            r#"{"port":70000,"hello":"h","token":"t"}"#,
            r#"{"port":1}"#,
            "[1,2]",
        ] {
            fs::write(dir.join(FILE_NAME), junk).unwrap();
            let f = file(&dir, "a.txt");
            assert!(
                matches!(
                    start(&dir, &[f], true, false, &Inbox::new()),
                    Start::Running(None)
                ),
                "{junk:?}"
            );
        }
    }

    /// A process that took over a crashed app's port must not learn the file names.
    #[test]
    fn an_impostor_never_receives_the_files() {
        let dir = scratch("impostor");
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let port = listener.local_addr().unwrap().port();
        fs::write(
            dir.join(FILE_NAME),
            json!({"port": port, "hello": "the-real-hello", "token": "tok"}).to_string(),
        )
        .unwrap();
        let server = thread::spawn(move || {
            let (mut s, _) = listener.accept().unwrap();
            writeln!(s, "a-guess").unwrap();
            let mut got = String::new();
            let _ = BufReader::new(&s).read_line(&mut got);
            got
        });
        let f = file(&dir, "secret.pdf");
        assert!(matches!(
            start(&dir, &[f], true, false, &Inbox::new()),
            Start::Running(None)
        ));
        assert_eq!(
            server.join().unwrap(),
            "",
            "the launch must hang up without sending anything"
        );
    }

    #[test]
    fn a_wrong_token_is_refused_and_queues_nothing() {
        let dir = scratch("token");
        let inbox = Inbox::new();
        let _p = primary(&dir, &inbox);
        let endpoint = read_endpoint(&dir.join(FILE_NAME)).unwrap();
        let f = file(&dir, "a.txt");
        let stream = TcpStream::connect((Ipv4Addr::LOCALHOST, endpoint.port)).unwrap();
        let mut reader = BufReader::new(&stream);
        let mut greeting = String::new();
        reader.read_line(&mut greeting).unwrap();
        assert_eq!(greeting.trim_end(), endpoint.hello);
        writeln!(&stream, "{}", json!({"token": "guess", "files": [f]})).unwrap();
        let mut reply = String::new();
        reader.read_line(&mut reply).unwrap();
        assert_eq!(reply.trim_end(), "no");
        assert!(inbox.drain().is_empty());
    }

    #[test]
    fn nonsense_messages_do_not_stop_the_primary() {
        let dir = scratch("nonsense");
        let inbox = Inbox::new();
        let _p = primary(&dir, &inbox);
        let endpoint = read_endpoint(&dir.join(FILE_NAME)).unwrap();
        for junk in ["not json\n", "{}\n", "{\"token\":5}\n", "\n"] {
            let mut s = TcpStream::connect((Ipv4Addr::LOCALHOST, endpoint.port)).unwrap();
            s.write_all(junk.as_bytes()).unwrap();
            let mut sink = String::new();
            let _ = BufReader::new(&s).read_to_string(&mut sink);
        }
        // Still serving.
        let f = file(&dir, "a.txt");
        assert!(matches!(
            start(&dir, std::slice::from_ref(&f), true, true, &Inbox::new()),
            Start::Forwarded
        ));
        assert_eq!(inbox.drain(), vec![Request::Open(vec![f])]);
    }

    #[cfg(unix)]
    #[test]
    fn the_endpoint_is_private_to_its_owner() {
        use std::os::unix::fs::PermissionsExt;
        let dir = scratch("perm").join("state");
        let _p = primary(&dir, &Inbox::new());
        let mode = |p: &Path| fs::metadata(p).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode(&dir.join(FILE_NAME)), 0o600);
        assert_eq!(mode(&dir), 0o700);
    }

    #[test]
    fn tokens_differ_between_calls() {
        assert_ne!(random_string(), random_string());
        assert_eq!(random_string().len(), 32);
    }
}
