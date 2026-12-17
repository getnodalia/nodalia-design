//! The state behind a cloud file browser: which account and folder the person is looking at,
//! what the folder held when last asked, and what is being fetched or saved. A [`Mirror`] lives on
//! its own thread, so the interface never waits for the network; the interface calls the methods
//! here from its frame loop and drains [`Browser::poll`] for what finished. No drawing happens
//! in this crate: every app draws its own Open and Save as pages with its own toolkit.
//!
//! Invariants: at most one listing is wanted at a time (a newer request replaces an older one,
//! and a reply for a folder the person has left is dropped); a failure is a message, never a
//! panic; jobs run in the order they were sent.

use std::path::PathBuf;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;

use crate::mirror::{Listing, Opened, Saved};
use crate::{CloudPath, Mirror};

enum Job {
    List(CloudPath, u64),
    Open(CloudPath),
    /// Upload what the app wrote at [`Mirror::local`].
    Save(CloudPath),
    MakeDir(CloudPath),
    Flush,
    Stop,
}

/// What a job found, as [`Browser::poll`] hands it over.
#[derive(Debug)]
pub enum Event {
    /// A folder's contents arrived (or could not).
    Listed(CloudPath, Result<Listing, String>),
    /// A file is ready to read at `Opened::local`.
    Opened(CloudPath, Result<Opened, String>),
    /// A save finished: in the cloud, queued, or kept as a conflict copy.
    Saved(CloudPath, Result<Saved, String>),
    /// A new folder was made (or not).
    MadeDir(CloudPath, Result<(), String>),
    /// Files that had been waiting to go up were tried again: how many are still waiting.
    Flushed { still_waiting: usize },
}

/// What the worker thread answers; `poll` turns it into an [`Event`].
enum Reply {
    /// A listing, tagged with the request it answers.
    Listed(CloudPath, u64, Result<Listing, String>),
    /// A listing nobody wanted any more.
    Skipped,
    Done(Event),
}

/// One account's browser.
pub struct Browser {
    jobs: Sender<Job>,
    events: Receiver<Reply>,
    /// The newest listing asked for; an older answer is never shown.
    wanted: u64,
    /// Where `local_of` puts working copies.
    files_dir: PathBuf,
    /// The folder shown.
    pub dir: CloudPath,
    /// The last listing of `dir`, if one has come back.
    pub listing: Option<Listing>,
    /// The last failure to list `dir`, in words.
    pub problem: Option<String>,
    /// A listing of `dir` is on its way.
    pub loading: bool,
    /// Jobs sent and not yet answered.
    busy: usize,
}

impl Browser {
    /// Starts the thread that owns `mirror`. `wake` is called after every answer so the
    /// interface repaints.
    pub fn new(mirror: Mirror, wake: Arc<dyn Fn() + Send + Sync>) -> Browser {
        let (jobs, job_rx) = channel::<Job>();
        let (event_tx, events) = channel::<Reply>();
        let files_dir = mirror.local(&CloudPath::root());
        std::thread::spawn(move || run(mirror, job_rx, event_tx, wake));
        let mut browser = Browser {
            jobs,
            events,
            wanted: 0,
            files_dir,
            dir: CloudPath::root(),
            listing: None,
            problem: None,
            loading: false,
            busy: 0,
        };
        browser.refresh();
        browser
    }

    fn send(&mut self, job: Job) {
        if self.jobs.send(job).is_ok() {
            self.busy += 1;
        }
    }

    /// Asks again for the folder shown.
    pub fn refresh(&mut self) {
        self.loading = true;
        self.wanted += 1;
        let (dir, generation) = (self.dir.clone(), self.wanted);
        self.send(Job::List(dir, generation));
    }

    /// Shows another folder. The old listing stays until the new one comes, so the page does
    /// not flash empty.
    pub fn go(&mut self, dir: CloudPath) {
        self.dir = dir;
        self.problem = None;
        self.refresh();
    }

    /// Shows the folder that holds the one shown.
    pub fn up(&mut self) {
        if let Some(parent) = self.dir.parent() {
            self.go(parent);
        }
    }

    /// Fetches `path` and answers with [`Event::Opened`].
    pub fn open(&mut self, path: &CloudPath) {
        self.send(Job::Open(path.clone()));
    }

    /// Where an app writes the file it wants to put at `path`; then [`Browser::save`].
    pub fn local_of(&self, path: &CloudPath) -> PathBuf {
        path.under(&self.files_dir)
    }

    /// Sends what the app wrote at [`Browser::local_of`] up to `path`.
    pub fn save(&mut self, path: &CloudPath) {
        self.send(Job::Save(path.clone()));
    }

    pub fn make_dir(&mut self, path: &CloudPath) {
        self.send(Job::MakeDir(path.clone()));
    }

    /// Tries the files waiting to go up again, for when the connection comes back.
    pub fn retry_queue(&mut self) {
        self.send(Job::Flush);
    }

    /// Whether anything is still on its way.
    pub fn is_busy(&self) -> bool {
        self.busy > 0
    }

    /// What finished since the last call. A listing of a folder the person has since left is
    /// absorbed here, never returned.
    pub fn poll(&mut self) -> Vec<Event> {
        let mut out = Vec::new();
        while let Ok(event) = self.events.try_recv() {
            self.busy = self.busy.saturating_sub(1);
            match event {
                Reply::Listed(dir, generation, result) if generation == self.wanted => {
                    self.loading = false;
                    match &result {
                        Ok(listing) => {
                            self.listing = Some(listing.clone());
                            self.problem = None;
                        }
                        Err(why) => self.problem = Some(why.clone()),
                    }
                    out.push(Event::Listed(dir, result));
                }
                Reply::Listed(..) | Reply::Skipped => {}
                Reply::Done(event) => out.push(event),
            }
        }
        out
    }
}

impl Drop for Browser {
    fn drop(&mut self) {
        let _ = self.jobs.send(Job::Stop);
    }
}

fn run(
    mut mirror: Mirror,
    jobs: Receiver<Job>,
    events: Sender<Reply>,
    wake: Arc<dyn Fn() + Send + Sync>,
) {
    let say = |e: Reply| {
        let _ = events.send(e);
        wake();
    };
    while let Ok(first) = jobs.recv() {
        let mut batch = vec![first];
        while let Ok(next) = jobs.try_recv() {
            batch.push(next);
        }
        // Only the newest listing is worth asking for; the rest are answered as skipped so the
        // count of jobs in flight stays true.
        let newest = batch.iter().rposition(|j| matches!(j, Job::List(..)));
        for (i, job) in batch.into_iter().enumerate() {
            match job {
                Job::Stop => return,
                Job::List(..) if Some(i) != newest => say(Reply::Skipped),
                other => run_one(&mut mirror, other, &say),
            }
        }
    }
}

fn run_one(mirror: &mut Mirror, job: Job, say: &dyn Fn(Reply)) {
    match job {
        Job::List(dir, generation) => {
            let result = mirror.list(&dir).map_err(|e| e.to_string());
            say(Reply::Listed(dir, generation, result));
        }
        Job::Open(path) => say(Reply::Done(Event::Opened(
            path.clone(),
            mirror.open(&path).map_err(|e| e.to_string()),
        ))),
        Job::Save(path) => say(Reply::Done(Event::Saved(
            path.clone(),
            mirror.save(&path).map_err(|e| e.to_string()),
        ))),
        Job::MakeDir(path) => say(Reply::Done(Event::MadeDir(
            path.clone(),
            mirror.make_dir(&path).map_err(|e| e.to_string()),
        ))),
        Job::Flush => {
            mirror.flush();
            say(Reply::Done(Event::Flushed {
                still_waiting: mirror.pending().len(),
            }));
        }
        Job::Stop => {}
    }
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use super::*;
    use crate::testing::temp_dir;
    use crate::Folder;

    fn browser(name: &str) -> (Browser, PathBuf) {
        browser_with(name, &[])
    }

    /// A browser over a cloud that already holds `files`, so the first listing is not a race.
    fn browser_with(name: &str, files: &[&str]) -> (Browser, PathBuf) {
        let cloud = temp_dir(&format!("{name}-cloud"));
        for file in files {
            std::fs::write(cloud.join(file), b"x").unwrap();
        }
        let cache = temp_dir(&format!("{name}-cache"));
        let mirror = Mirror::new(Arc::new(Folder::new(&cloud).unwrap()), &cache).unwrap();
        (Browser::new(mirror, Arc::new(|| {})), cloud)
    }

    /// Polls until `want` accepts an event, or fails after five seconds.
    fn wait_for(b: &mut Browser, mut want: impl FnMut(&Event) -> bool) -> Event {
        let end = Instant::now() + Duration::from_secs(5);
        loop {
            for event in b.poll() {
                if want(&event) {
                    return event;
                }
            }
            assert!(Instant::now() < end, "no answer in time");
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    #[test]
    fn it_lists_the_root_when_it_starts() {
        let (mut b, _cloud) = browser_with("browser-root", &["a.xlsx"]);
        wait_for(&mut b, |e| matches!(e, Event::Listed(..)));
        let listing = b.listing.as_ref().unwrap();
        assert_eq!(listing.items.len(), 1);
        assert!(!b.loading && b.problem.is_none());
    }

    #[test]
    fn a_folder_the_person_has_left_is_not_shown() {
        let (mut b, cloud) = browser("browser-left");
        std::fs::create_dir(cloud.join("sub")).unwrap();
        std::fs::write(cloud.join("sub").join("deep.xlsx"), b"x").unwrap();
        std::fs::write(cloud.join("top.xlsx"), b"x").unwrap();
        let sub = CloudPath::parse("/sub").unwrap();
        b.go(sub.clone());
        b.go(CloudPath::root());
        let end = Instant::now() + Duration::from_secs(2);
        while Instant::now() < end {
            b.poll();
            std::thread::sleep(Duration::from_millis(10));
        }
        let names: Vec<_> = b
            .listing
            .as_ref()
            .unwrap()
            .items
            .iter()
            .map(|i| i.entry.name().to_string())
            .collect();
        assert_eq!(names, ["sub", "top.xlsx"], "the listing is the root's");
        assert!(!b.is_busy());
    }

    #[test]
    fn an_older_listing_of_the_same_folder_never_replaces_a_newer_one() {
        let (mut b, cloud) = browser_with("browser-gen", &["old.xlsx"]);
        b.refresh();
        wait_for(&mut b, |e| matches!(e, Event::Listed(..)));
        std::fs::write(cloud.join("new.xlsx"), b"x").unwrap();
        b.refresh();
        b.refresh();
        let end = Instant::now() + Duration::from_secs(2);
        while b.is_busy() && Instant::now() < end {
            b.poll();
            std::thread::sleep(Duration::from_millis(5));
        }
        assert!(!b.loading, "every request was answered");
        assert_eq!(b.listing.as_ref().unwrap().items.len(), 2);
    }

    #[test]
    fn a_file_written_at_local_of_goes_up_and_opens_back() {
        let (mut b, cloud) = browser("browser-save");
        let path = CloudPath::parse("/book.xlsx").unwrap();
        std::fs::write(b.local_of(&path), b"hello").unwrap();
        b.save(&path);
        let saved = wait_for(&mut b, |e| matches!(e, Event::Saved(..)));
        assert!(
            matches!(saved, Event::Saved(_, Ok(Saved::Uploaded(_)))),
            "{saved:?}"
        );
        assert_eq!(std::fs::read(cloud.join("book.xlsx")).unwrap(), b"hello");
        b.open(&path);
        let Event::Opened(_, Ok(opened)) = wait_for(&mut b, |e| matches!(e, Event::Opened(..)))
        else {
            panic!("did not open");
        };
        assert_eq!(std::fs::read(opened.local).unwrap(), b"hello");
    }

    #[test]
    fn a_missing_file_is_a_message_not_a_panic() {
        let (mut b, _cloud) = browser("browser-missing");
        b.open(&CloudPath::parse("/nope.xlsx").unwrap());
        let event = wait_for(&mut b, |e| matches!(e, Event::Opened(..)));
        assert!(matches!(event, Event::Opened(_, Err(_))));
    }
}
