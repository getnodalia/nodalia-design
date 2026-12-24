// SPDX-License-Identifier: MIT
use std::io::{Read, Write};
use std::sync::atomic::{AtomicBool, Ordering};

use super::*;
use crate::testing::{temp_dir, Dav, PASSWORD, USER};
use crate::{Folder, WebDav};

/// A folder cloud that can be unplugged.
struct Flaky {
    inner: Folder,
    down: Arc<AtomicBool>,
}

impl Flaky {
    fn up(&self) -> Result<()> {
        if self.down.load(Ordering::Relaxed) {
            Err(Error::Offline("unplugged".into()))
        } else {
            Ok(())
        }
    }
}

impl Backend for Flaky {
    fn list(&self, dir: &CloudPath) -> Result<Vec<Entry>> {
        self.up()?;
        self.inner.list(dir)
    }
    fn stat(&self, path: &CloudPath) -> Result<Option<Entry>> {
        self.up()?;
        self.inner.stat(path)
    }
    fn download(&self, path: &CloudPath, to: &mut dyn Write) -> Result<Entry> {
        self.up()?;
        self.inner.download(path, to)
    }
    fn upload(
        &self,
        path: &CloudPath,
        from: &mut dyn Read,
        len: u64,
        when: &Precondition,
    ) -> Result<Entry> {
        self.up()?;
        self.inner.upload(path, from, len, when)
    }
    fn make_dir(&self, path: &CloudPath) -> Result<()> {
        self.up()?;
        self.inner.make_dir(path)
    }
    fn delete(&self, path: &CloudPath) -> Result<()> {
        self.up()?;
        self.inner.delete(path)
    }
    fn rename(&self, from: &CloudPath, to: &CloudPath) -> Result<()> {
        self.up()?;
        self.inner.rename(from, to)
    }
}

struct World {
    cloud: PathBuf,
    cache: PathBuf,
    down: Arc<AtomicBool>,
}

impl World {
    fn new(name: &str) -> World {
        let base = temp_dir(name);
        World {
            cloud: base.join("cloud"),
            cache: base.join("cache"),
            down: Arc::new(AtomicBool::new(false)),
        }
    }

    /// A mirror on this computer; calling it again is the app starting again.
    fn mirror(&self) -> Mirror {
        self.mirror_at(&self.cache)
    }

    fn mirror_at(&self, cache: &Path) -> Mirror {
        let backend = Flaky {
            inner: Folder::new(&self.cloud).unwrap(),
            down: self.down.clone(),
        };
        let mut m = Mirror::new(Arc::new(backend), cache).unwrap();
        m.set_identity("Ana", "conflicto");
        m
    }

    fn cloud_file(&self, path: &str) -> PathBuf {
        self.cloud.join(path)
    }

    /// Someone else writes straight to the cloud.
    fn other_writes(&self, path: &str, text: &str) {
        let file = self.cloud_file(path);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, text).unwrap();
    }
}

fn p(text: &str) -> CloudPath {
    CloudPath::parse(text).unwrap()
}

fn read(path: &Path) -> String {
    fs::read_to_string(path).unwrap()
}

#[test]
fn a_file_is_opened_edited_and_sent_back() {
    let w = World::new("mirror-basic");
    w.other_writes("Docs/a.txt", "v1");
    let mut m = w.mirror();
    assert_eq!(m.state(&p("Docs/a.txt")), State::Remote);
    let opened = m.open(&p("Docs/a.txt")).unwrap();
    assert!(!opened.offline && !opened.pending);
    assert_eq!(read(&opened.local), "v1");
    assert_eq!(m.state(&p("Docs/a.txt")), State::Synced);

    fs::write(&opened.local, "v2 from here").unwrap();
    assert!(matches!(
        m.save(&p("Docs/a.txt")).unwrap(),
        Saved::Uploaded(_)
    ));
    assert_eq!(read(&w.cloud_file("Docs/a.txt")), "v2 from here");
    assert!(m.pending().is_empty());

    // Saving twice in a row uses the new mark each time.
    fs::write(&opened.local, "v3").unwrap();
    assert!(matches!(
        m.save(&p("Docs/a.txt")).unwrap(),
        Saved::Uploaded(_)
    ));
    assert_eq!(read(&w.cloud_file("Docs/a.txt")), "v3");
}

#[test]
fn opening_again_downloads_only_what_changed() {
    let w = World::new("mirror-fresh");
    w.other_writes("a.txt", "one");
    let mut m = w.mirror();
    let opened = m.open(&p("a.txt")).unwrap();
    // Tamper with the cache without saving: an unchanged cloud file is not fetched again.
    fs::write(&opened.local, "local only").unwrap();
    assert_eq!(read(&m.open(&p("a.txt")).unwrap().local), "local only");
    // The cloud's file changes: the next open brings it.
    w.other_writes("a.txt", "two, longer");
    assert_eq!(read(&m.open(&p("a.txt")).unwrap().local), "two, longer");
    assert_eq!(m.open(&p("missing.txt")), Err(Error::NotFound));
    assert!(m.open(&CloudPath::root()).is_err());
}

#[test]
fn a_new_file_is_created_in_the_cloud_with_its_folders() {
    let w = World::new("mirror-new");
    let mut m = w.mirror();
    let path = p("Nuevo/Informe.txt");
    let local = m.local(&path);
    assert!(m.save(&path).is_err(), "nothing written yet");
    fs::create_dir_all(local.parent().unwrap()).unwrap();
    fs::write(&local, "hola").unwrap();
    assert!(matches!(m.save(&path).unwrap(), Saved::Uploaded(_)));
    assert_eq!(read(&w.cloud_file("Nuevo/Informe.txt")), "hola");
    assert!(m.save(&CloudPath::root()).is_err());
}

#[test]
fn offline_saves_wait_survive_a_restart_and_go_up_later() {
    let w = World::new("mirror-offline");
    w.other_writes("a.txt", "v1");
    let mut m = w.mirror();
    let opened = m.open(&p("a.txt")).unwrap();
    w.down.store(true, Ordering::Relaxed);
    fs::write(&opened.local, "written on the train").unwrap();
    assert!(matches!(m.save(&p("a.txt")).unwrap(), Saved::Queued(_)));
    assert_eq!(m.state(&p("a.txt")), State::Pending);
    assert_eq!(read(&w.cloud_file("a.txt")), "v1");
    drop(m);

    // The app starts again, still offline: the changes are there and still waiting.
    let mut m = w.mirror();
    assert_eq!(m.pending(), vec![p("a.txt")]);
    let again = m.open(&p("a.txt")).unwrap();
    assert!(again.pending);
    assert_eq!(read(&again.local), "written on the train");
    let flushed = m.flush();
    assert!(matches!(flushed[0].1, Ok(Saved::Queued(_))));

    w.down.store(false, Ordering::Relaxed);
    let flushed = m.flush();
    assert_eq!(flushed.len(), 1);
    assert!(matches!(flushed[0].1, Ok(Saved::Uploaded(_))));
    assert_eq!(read(&w.cloud_file("a.txt")), "written on the train");
    assert!(m.pending().is_empty());
    assert!(m.flush().is_empty());
}

#[test]
fn a_file_opened_before_is_readable_offline() {
    let w = World::new("mirror-read-offline");
    w.other_writes("a.txt", "v1");
    w.other_writes("b.txt", "never opened");
    let mut m = w.mirror();
    m.open(&p("a.txt")).unwrap();
    m.list(&CloudPath::root()).unwrap();
    w.down.store(true, Ordering::Relaxed);
    let opened = m.open(&p("a.txt")).unwrap();
    assert!(opened.offline);
    assert_eq!(read(&opened.local), "v1");
    assert!(matches!(m.open(&p("b.txt")), Err(Error::Offline(_))));
    // The folder shows as it was, and says it is not fresh.
    let listing = m.list(&CloudPath::root()).unwrap();
    assert!(listing.offline);
    assert_eq!(listing.items.len(), 2);
    assert!(matches!(m.list(&p("Never listed")), Err(Error::Offline(_))));
}

#[test]
fn nobody_loses_work_when_two_people_save() {
    let w = World::new("mirror-conflict");
    w.other_writes("Budget.xlsx", "base");
    let mut m = w.mirror();
    let opened = m.open(&p("Budget.xlsx")).unwrap();
    fs::write(&opened.local, "ana's numbers").unwrap();
    w.other_writes("Budget.xlsx", "luis's numbers, saved first");

    let Saved::Conflict { copy, local } = m.save(&p("Budget.xlsx")).unwrap() else {
        panic!("a conflict was expected");
    };
    let date = crate::time::iso_date(crate::time::now());
    assert_eq!(copy.name(), format!("Budget (conflicto Ana {date}).xlsx"));
    // Both versions are in the cloud, and both are in the cache.
    assert_eq!(
        read(&w.cloud_file("Budget.xlsx")),
        "luis's numbers, saved first"
    );
    assert_eq!(read(&w.cloud_file(copy.name())), "ana's numbers");
    assert_eq!(read(&local), "ana's numbers");
    assert_eq!(
        read(&m.local(&p("Budget.xlsx"))),
        "luis's numbers, saved first"
    );
    assert!(m.pending().is_empty());
    assert_eq!(m.state(&copy), State::Synced);

    // Ana carries on in her copy; a second clash the same day gets another name.
    fs::write(&local, "ana again").unwrap();
    assert!(matches!(m.save(&copy).unwrap(), Saved::Uploaded(_)));
    let opened = m.open(&p("Budget.xlsx")).unwrap();
    fs::write(&opened.local, "ana on the original").unwrap();
    w.other_writes("Budget.xlsx", "luis once more, longer");
    let Saved::Conflict { copy: second, .. } = m.save(&p("Budget.xlsx")).unwrap() else {
        panic!("a conflict was expected");
    };
    assert_eq!(
        second.name(),
        format!("Budget (conflicto Ana {date} 2).xlsx")
    );
    assert_eq!(read(&w.cloud_file(copy.name())), "ana again");
}

#[test]
fn a_new_file_never_replaces_one_someone_else_made_with_that_name() {
    let w = World::new("mirror-new-clash");
    let mut m = w.mirror();
    let path = p("Notes.txt");
    fs::write(m.local(&path), "mine").unwrap();
    w.other_writes("Notes.txt", "theirs");
    assert!(matches!(m.save(&path).unwrap(), Saved::Conflict { .. }));
    assert_eq!(read(&w.cloud_file("Notes.txt")), "theirs");
    assert_eq!(fs::read_dir(&w.cloud).unwrap().count(), 2);
}

#[test]
fn a_clash_found_while_offline_is_settled_later() {
    let w = World::new("mirror-conflict-offline");
    w.other_writes("a.txt", "base");
    let mut m = w.mirror();
    let opened = m.open(&p("a.txt")).unwrap();
    fs::write(&opened.local, "mine").unwrap();
    w.down.store(true, Ordering::Relaxed);
    assert!(matches!(m.save(&p("a.txt")).unwrap(), Saved::Queued(_)));
    w.other_writes("a.txt", "theirs, meanwhile");
    w.down.store(false, Ordering::Relaxed);
    let flushed = m.flush();
    assert!(matches!(flushed[0].1, Ok(Saved::Conflict { .. })));
    assert_eq!(read(&w.cloud_file("a.txt")), "theirs, meanwhile");
    assert!(m.pending().is_empty());
}

#[test]
fn a_folder_lists_folders_first_with_each_files_state() {
    let w = World::new("mirror-list");
    w.other_writes("b.txt", "b");
    w.other_writes("A.txt", "a");
    w.other_writes("Zeta/inside.txt", "z");
    w.other_writes("half.docx.nodalia-part", "x");
    let mut m = w.mirror();
    m.open(&p("b.txt")).unwrap();
    // A new file saved while offline shows in its folder before the cloud has it.
    w.down.store(true, Ordering::Relaxed);
    fs::write(m.local(&p("new.txt")), "n").unwrap();
    m.save(&p("new.txt")).unwrap();
    w.down.store(false, Ordering::Relaxed);
    let listing = m.list(&CloudPath::root()).unwrap();
    let rows: Vec<_> = listing
        .items
        .iter()
        .map(|l| (l.entry.name().to_string(), l.entry.is_dir, l.state))
        .collect();
    assert_eq!(
        rows,
        [
            ("Zeta".to_string(), true, State::Remote),
            ("A.txt".to_string(), false, State::Remote),
            ("b.txt".to_string(), false, State::Synced),
            ("new.txt".to_string(), false, State::Pending),
        ]
    );
    assert!(!listing.offline);
}

#[test]
fn files_are_renamed_and_removed_in_both_places() {
    let w = World::new("mirror-move");
    w.other_writes("Docs/a.txt", "a");
    let mut m = w.mirror();
    let opened = m.open(&p("Docs/a.txt")).unwrap();
    m.rename(&p("Docs"), &p("Papers")).unwrap();
    assert!(!opened.local.exists());
    assert_eq!(m.state(&p("Papers/a.txt")), State::Synced);
    assert_eq!(read(&w.cloud_file("Papers/a.txt")), "a");
    // The moved file still knows its mark: saving it is not a conflict.
    fs::write(m.local(&p("Papers/a.txt")), "a2").unwrap();
    assert!(matches!(
        m.save(&p("Papers/a.txt")).unwrap(),
        Saved::Uploaded(_)
    ));

    w.down.store(true, Ordering::Relaxed);
    fs::write(m.local(&p("Papers/a.txt")), "a3").unwrap();
    m.save(&p("Papers/a.txt")).unwrap();
    w.down.store(false, Ordering::Relaxed);
    assert!(
        m.rename(&p("Papers"), &p("Other")).is_err(),
        "changes are waiting"
    );
    m.flush();

    m.make_dir(&p("Empty/Deep")).unwrap();
    m.remove(&p("Papers")).unwrap();
    assert!(!w.cloud_file("Papers").exists());
    assert!(!m.local(&p("Papers/a.txt")).exists());
    assert_eq!(m.state(&p("Papers/a.txt")), State::Remote);
}

#[test]
fn a_broken_index_only_costs_a_download() {
    let w = World::new("mirror-index");
    w.other_writes("a.txt", "v1");
    let mut m = w.mirror();
    m.open(&p("a.txt")).unwrap();
    drop(m);
    for junk in [
        "{ not json",
        r#"{"files":{"../../x":{"pending":true},"a.txt":7},"dirs":{"/":[{"name":"../x"},3]}}"#,
    ] {
        fs::write(w.cache.join("index.json"), junk).unwrap();
        let mut m = w.mirror();
        assert!(m.pending().is_empty());
        assert_eq!(read(&m.open(&p("a.txt")).unwrap().local), "v1");
    }
}

#[test]
fn conflict_names_fit_and_keep_the_extension() {
    assert_eq!(
        conflict_name("Informe.final.docx", "conflicto", "Ana", "2026-12-16", 1),
        "Informe.final (conflicto Ana 2026-12-16).docx"
    );
    assert_eq!(
        conflict_name("README", "conflict", "", "2026-12-16", 3),
        "README (conflict 2026-12-16 3)"
    );
    assert_eq!(
        conflict_name(".env", "conflict", "", "2026-12-16", 1),
        ".env (conflict 2026-12-16)"
    );
    let long = format!("{}.xlsx", "ñ".repeat(200));
    let name = conflict_name(&long, "conflicto", "Ana", "2026-12-16", 1);
    assert!(name.len() <= 255 && name.ends_with(" (conflicto Ana 2026-12-16).xlsx"));
    assert_eq!(clean_label(" Ana/..\\(x): "), "Ana..x");
}

#[test]
fn the_same_flow_works_against_a_webdav_server() {
    let dav = Dav::start();
    dav.put("/Budget.xlsx", b"base");
    let base = temp_dir("mirror-webdav");
    let connect = || -> Arc<dyn Backend> {
        Arc::new(WebDav::new(&dav.address, &CloudPath::root(), USER, Some(PASSWORD)).unwrap())
    };
    // Two computers, each with its own cache.
    let mut ana = Mirror::new(connect(), &base.join("ana")).unwrap();
    let mut luis = Mirror::new(connect(), &base.join("luis")).unwrap();
    ana.set_identity("Ana", "conflict");
    let path = p("Budget.xlsx");
    let a = ana.open(&path).unwrap();
    let l = luis.open(&path).unwrap();
    fs::write(&l.local, "luis").unwrap();
    assert!(matches!(luis.save(&path).unwrap(), Saved::Uploaded(_)));
    fs::write(&a.local, "ana").unwrap();
    let Saved::Conflict { copy, .. } = ana.save(&path).unwrap() else {
        panic!("a conflict was expected");
    };
    assert_eq!(dav.get("/Budget.xlsx").unwrap(), b"luis");
    assert_eq!(dav.get(&copy.to_string()).unwrap(), b"ana");
    assert_eq!(read(&ana.local(&path)), "luis");

    // A new file in a new folder: the folder is made on the way.
    let fresh = p("Año 2027/Plan.txt");
    let local = luis.local(&fresh);
    fs::create_dir_all(local.parent().unwrap()).unwrap();
    fs::write(&local, "plan").unwrap();
    assert!(matches!(luis.save(&fresh).unwrap(), Saved::Uploaded(_)));
    assert_eq!(dav.get("/Año 2027/Plan.txt").unwrap(), b"plan");
    // Ana sees it without downloading it.
    let listing = ana.list(&p("Año 2027")).unwrap();
    assert_eq!(listing.items[0].state, State::Remote);
    // An unchanged file is not downloaded again: one GET for two opens.
    let before = dav.log().iter().filter(|l| l.starts_with("get ")).count();
    ana.open(&fresh).unwrap();
    ana.open(&fresh).unwrap();
    let after = dav.log().iter().filter(|l| l.starts_with("get ")).count();
    assert_eq!(after - before, 1);
}

#[test]
fn two_apps_on_one_account_keep_each_others_queue() {
    let w = World::new("mirror-two-apps");
    w.other_writes("Docs/a.txt", "old a");
    w.other_writes("Docs/b.txt", "old b");
    let (mut letra, mut celdas) = (w.mirror(), w.mirror());
    let a = letra.open(&p("Docs/a.txt")).unwrap().local;
    let b = celdas.open(&p("Docs/b.txt")).unwrap().local;

    // Both save without a connection; the second one read the index before the first saved.
    w.down.store(true, Ordering::Relaxed);
    fs::write(&a, "new a").unwrap();
    letra.save(&p("Docs/a.txt")).unwrap();
    fs::write(&b, "new b").unwrap();
    celdas.save(&p("Docs/b.txt")).unwrap();
    drop((letra, celdas));

    // Any app that starts later sends both.
    w.down.store(false, Ordering::Relaxed);
    let mut later = w.mirror();
    assert_eq!(later.pending(), [p("Docs/a.txt"), p("Docs/b.txt")]);
    assert_eq!(later.flush().len(), 2);
    assert_eq!(
        fs::read_to_string(w.cloud_file("Docs/a.txt")).unwrap(),
        "new a"
    );
    assert_eq!(
        fs::read_to_string(w.cloud_file("Docs/b.txt")).unwrap(),
        "new b"
    );
}

#[test]
fn an_app_already_running_does_not_download_over_what_another_queued() {
    let w = World::new("mirror-two-apps-open");
    w.other_writes("a.txt", "old");
    let (mut letra, mut other) = (w.mirror(), w.mirror());
    let local = letra.open(&p("a.txt")).unwrap().local;
    w.down.store(true, Ordering::Relaxed);
    fs::write(&local, "mine").unwrap();
    letra.save(&p("a.txt")).unwrap();
    w.down.store(false, Ordering::Relaxed);

    let opened = other.open(&p("a.txt")).unwrap();
    assert!(opened.pending);
    assert_eq!(fs::read_to_string(&local).unwrap(), "mine");
    assert_eq!(other.flush().len(), 1);

    // The first app sees that it went up, and a file one of them removed stays removed.
    assert!(letra.flush().is_empty());
    other.remove(&p("a.txt")).unwrap();
    letra.list(&CloudPath::root()).unwrap();
    assert_eq!(w.mirror().state(&p("a.txt")), State::Remote);
}

#[test]
fn two_apps_on_one_file_never_overwrite_each_other() {
    let w = World::new("mirror-two-apps-file");
    w.other_writes("a.txt", "v1");
    let (mut letra, mut other) = (w.mirror(), w.mirror());
    let local = letra.open(&p("a.txt")).unwrap().local;
    other.open(&p("a.txt")).unwrap();

    fs::write(&local, "from other").unwrap();
    assert!(matches!(other.save(&p("a.txt")), Ok(Saved::Uploaded(_))));
    // Reading the shared index does not make the older version in the first app the newer one.
    letra.list(&CloudPath::root()).unwrap();
    fs::write(&local, "from letra").unwrap();
    let Ok(Saved::Conflict { copy, .. }) = letra.save(&p("a.txt")) else {
        panic!("the second save must keep both");
    };
    assert_eq!(
        fs::read_to_string(w.cloud_file("a.txt")).unwrap(),
        "from other"
    );
    assert_eq!(
        fs::read_to_string(copy.under(&w.cloud)).unwrap(),
        "from letra"
    );
}

#[test]
fn a_save_another_app_sent_is_not_a_conflict() {
    let w = World::new("mirror-sent-by-other");
    w.other_writes("a.txt", "v1");
    let (mut letra, mut other) = (w.mirror(), w.mirror());
    let local = letra.open(&p("a.txt")).unwrap().local;
    w.down.store(true, Ordering::Relaxed);
    fs::write(&local, "draft").unwrap();
    letra.save(&p("a.txt")).unwrap();
    w.down.store(false, Ordering::Relaxed);
    assert_eq!(other.flush().len(), 1);

    fs::write(&local, "final text").unwrap();
    assert!(matches!(letra.save(&p("a.txt")), Ok(Saved::Uploaded(_))));
    assert_eq!(
        fs::read_to_string(w.cloud_file("a.txt")).unwrap(),
        "final text"
    );
}
