// SPDX-License-Identifier: MIT
use super::*;
use crate::testing::{Dav, PASSWORD, USER};

fn connect(dav: &Dav) -> WebDav {
    WebDav::new(&dav.address, &CloudPath::root(), USER, Some(PASSWORD)).unwrap()
}

fn p(text: &str) -> CloudPath {
    CloudPath::parse(text).unwrap()
}

fn put(w: &WebDav, path: &str, text: &str, when: &Precondition) -> Result<Entry> {
    w.upload(&p(path), &mut text.as_bytes(), text.len() as u64, when)
}

#[test]
fn a_file_goes_up_is_listed_and_comes_down() {
    let dav = Dav::start();
    let w = connect(&dav);
    w.make_dir(&p("Año 2027/Informes")).unwrap();
    // Making it again is not an error.
    w.make_dir(&p("Año 2027/Informes")).unwrap();
    let e = put(
        &w,
        "Año 2027/Informes/final #1.txt",
        "hola",
        &Precondition::Absent,
    )
    .unwrap();
    assert_eq!(e.size, 4);
    assert_eq!(dav.get("/Año 2027/Informes/final #1.txt").unwrap(), b"hola");

    let root = w.list(&CloudPath::root()).unwrap();
    assert_eq!(root.len(), 1);
    assert!(root[0].is_dir && root[0].etag.is_none());
    assert_eq!(root[0].path, p("Año 2027"));

    let listed = w.list(&p("Año 2027/Informes")).unwrap();
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].name(), "final #1.txt");
    assert_eq!(listed[0].etag, e.etag);
    assert_eq!(listed[0].modified, Some(1_797_457_349));

    let mut out = Vec::new();
    let got = w.download(&e.path, &mut out).unwrap();
    assert_eq!(out, b"hola");
    assert_eq!(got.etag, e.etag);
    assert_eq!(w.stat(&e.path).unwrap().unwrap().etag, e.etag);
    assert_eq!(w.stat(&p("nothing")).unwrap(), None);
    assert_eq!(w.list(&p("nothing")), Err(Error::NotFound));
    assert_eq!(w.download(&p("nothing"), &mut out), Err(Error::NotFound));
}

#[test]
fn a_write_is_refused_when_someone_else_got_there_first() {
    let dav = Dav::start();
    let w = connect(&dav);
    let first = put(&w, "a.txt", "mine", &Precondition::Absent).unwrap();
    assert_eq!(
        put(&w, "a.txt", "again", &Precondition::Absent),
        Err(Error::Conflict)
    );
    // Someone else saves.
    dav.put("/a.txt", b"theirs");
    let mark = Precondition::Matches(first.etag.unwrap());
    assert_eq!(put(&w, "a.txt", "mine 2", &mark), Err(Error::Conflict));
    assert_eq!(dav.get("/a.txt").unwrap(), b"theirs");
    let now = w.stat(&p("a.txt")).unwrap().unwrap();
    let next = put(
        &w,
        "a.txt",
        "merged",
        &Precondition::Matches(now.etag.unwrap()),
    )
    .unwrap();
    assert_eq!(dav.get("/a.txt").unwrap(), b"merged");
    assert!(next.etag.is_some());
}

#[test]
fn the_mark_is_asked_for_when_the_server_does_not_say_it() {
    let dav = Dav::start();
    *dav.etag_on_put.lock().unwrap() = false;
    let w = connect(&dav);
    let e = put(&w, "a.txt", "x", &Precondition::Any).unwrap();
    assert_eq!(e.etag.as_deref(), Some("\"v1\""));
}

#[test]
fn files_move_and_go_away() {
    let dav = Dav::start();
    let w = connect(&dav);
    put(&w, "a.txt", "a", &Precondition::Any).unwrap();
    put(&w, "b.txt", "b", &Precondition::Any).unwrap();
    assert_eq!(w.rename(&p("a.txt"), &p("b.txt")), Err(Error::Conflict));
    w.rename(&p("a.txt"), &p("c d.txt")).unwrap();
    assert_eq!(dav.get("/c d.txt").unwrap(), b"a");
    assert_eq!(w.rename(&p("a.txt"), &p("z.txt")), Err(Error::NotFound));
    w.delete(&p("b.txt")).unwrap();
    w.delete(&p("b.txt")).unwrap();
    assert!(dav.get("/b.txt").is_none());
    assert!(w.delete(&CloudPath::root()).is_err());
    // A file in a folder that is not there: the server says so, nothing is invented.
    assert!(matches!(
        put(&w, "no/such/x.txt", "x", &Precondition::Any),
        Err(Error::Server(409, _))
    ));
}

#[test]
fn a_wrong_password_is_named_and_never_shown() {
    let dav = Dav::start();
    let w = WebDav::new(&dav.address, &CloudPath::root(), USER, Some("wrong")).unwrap();
    assert_eq!(w.list(&CloudPath::root()), Err(Error::Unauthorized));
    let debug = format!("{:?} {}", w, Error::Unauthorized);
    assert!(!debug.contains("wrong") && !debug.contains("Basic"));
}

#[test]
fn a_root_folder_inside_the_account_is_used() {
    let dav = Dav::start();
    connect(&dav).make_dir(&p("Nodalia")).unwrap();
    let w = WebDav::new(&dav.address, &p("Nodalia"), USER, Some(PASSWORD)).unwrap();
    put(&w, "a.txt", "in", &Precondition::Any).unwrap();
    assert_eq!(dav.get("/Nodalia/a.txt").unwrap(), b"in");
    assert_eq!(w.list(&CloudPath::root()).unwrap().len(), 1);
}

#[test]
fn a_server_that_is_down_is_offline() {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("http://{}/dav", listener.local_addr().unwrap());
    drop(listener);
    let w = WebDav::new(&address, &CloudPath::root(), USER, Some(PASSWORD)).unwrap();
    assert!(matches!(w.list(&CloudPath::root()), Err(Error::Offline(_))));
}

#[test]
fn a_password_only_travels_encrypted_or_on_this_network() {
    use AddressSafety::*;
    for (url, want) in [
        ("https://cloud.example.com/dav", Encrypted),
        ("HTTPS://cloud.example.com", Encrypted),
        ("http://localhost:8080/dav", LocalPlain),
        ("http://127.0.0.1/dav", LocalPlain),
        ("http://192.168.68.110:8080", LocalPlain),
        ("http://10.0.0.2", LocalPlain),
        ("http://[::1]:80/dav", LocalPlain),
        ("http://[fd00::1]/dav", LocalPlain),
        ("http://nas.local/dav", LocalPlain),
        ("http://cloud.example.com/dav", Refused),
        ("http://user@evil.example.com/127.0.0.1", Refused),
        ("http://127.0.0.1@evil.example.com/", Refused),
        ("http://8.8.8.8/dav", Refused),
        ("ftp://localhost", Refused),
        ("cloud.example.com", Refused),
        ("", Refused),
    ] {
        assert_eq!(address_safety(url), want, "{url}");
    }
    let refused = WebDav::new(
        "http://cloud.example.com/dav",
        &CloudPath::root(),
        "u",
        Some("p"),
    );
    assert_eq!(refused.err(), Some(Error::Insecure));
    assert!(WebDav::new("https://x.example/dav?a=1", &CloudPath::root(), "u", None).is_err());
    assert_eq!(
        nextcloud_address("https://cloud.example.com/", "ana maría"),
        "https://cloud.example.com/remote.php/dav/files/ana%20mar%C3%ADa"
    );
}

#[test]
fn listings_from_other_servers_are_understood() {
    // No prefix, full URLs in href, an entity in a name, a missing length.
    let xml = r#"<?xml version="1.0"?>
<multistatus xmlns="DAV:">
 <response><href>https://nas.example/files/</href>
  <propstat><prop><resourcetype><collection/></resourcetype></prop><status>HTTP/1.1 200 OK</status></propstat></response>
 <response><href>https://nas.example/files/Tom%20&amp;%20Ana.docx</href>
  <propstat><prop><resourcetype/><getcontentlength>12</getcontentlength>
   <getlastmodified>Thu, 01 Jan 1970 00:00:10 GMT</getlastmodified><getetag>W/"abc"</getetag></prop></propstat></response>
 <response><href>/files/sub/</href><propstat><prop><resourcetype><collection></collection></resourcetype></prop></propstat></response>
</multistatus>"#;
    let found = parse_multistatus(xml).unwrap();
    assert_eq!(found.len(), 3);
    assert_eq!(found[0].href, "/files");
    assert!(found[0].is_dir);
    assert_eq!(found[1].href, "/files/Tom & Ana.docx");
    assert_eq!((found[1].size, found[1].modified), (12, Some(10)));
    assert_eq!(found[1].etag.as_deref(), Some("W/\"abc\""));
    assert!(found[2].is_dir);
}

#[test]
fn a_hostile_listing_cannot_place_files_elsewhere_or_crash() {
    assert!(parse_multistatus("<multistatus><response><href>/a</response>").is_err());
    assert_eq!(parse_multistatus("").unwrap(), Vec::new());
    assert_eq!(parse_multistatus("not xml at all").unwrap(), Vec::new());
    let dav = Dav::start();
    let w = connect(&dav);
    // Names a server could send to climb out: they are dropped or reduced to their last name.
    dav.put("/..", b"x");
    dav.put("/ok.txt", b"x");
    let listed = w.list(&CloudPath::root()).unwrap();
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].path, p("ok.txt"));
}

#[test]
fn base64_matches_the_standard() {
    for (plain, coded) in [
        ("", ""),
        ("f", "Zg=="),
        ("fo", "Zm8="),
        ("foo", "Zm9v"),
        ("foobar", "Zm9vYmFy"),
        ("ana:s3cret pass", "YW5hOnMzY3JldCBwYXNz"),
    ] {
        assert_eq!(base64(plain.as_bytes()), coded);
    }
}
