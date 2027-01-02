// SPDX-License-Identifier: MIT
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use super::*;
use crate::{
    auth::parse_callback,
    drive::{safe_url, share},
    excel::point,
    transport::{failure, Call, GRAPH},
};
use serde_json::{json, Value};
use std::collections::VecDeque;
use std::sync::Mutex;

type Trace = Arc<Mutex<Vec<(String, String, Vec<u8>)>>>;
struct Mock {
    responses: Mutex<VecDeque<Result<Value>>>,
    seen: Trace,
}
impl Api for Mock {
    fn send(&self, c: Call<'_>) -> Result<Vec<u8>> {
        if c.url.starts_with(GRAPH) {
            assert_eq!(c.bearer, Some("fake"));
            if c.url.contains("/workbook/") && !c.url.ends_with("createSession") {
                assert_eq!(c.session, Some("book-1"));
            }
        } else {
            assert!(c.bearer.is_none() && c.session.is_none());
            assert_eq!(c.url, "https://demo.sharepoint.com/download");
        }
        if c.url.ends_with("/closeSession") {
            return Ok(vec![]);
        }
        self.seen
            .lock()
            .unwrap()
            .push((c.method.into(), c.url.into(), c.body.to_vec()));
        let val = self
            .responses
            .lock()
            .unwrap()
            .pop_front()
            .ok_or(Error::Invalid)??;
        if val == "file" {
            return Ok(b"PK\x03\x04test".to_vec());
        }
        Ok(val.to_string().into_bytes())
    }
}
const LINK: &str = "https://demo.sharepoint.com/:x:/s/test/short?key=s";
fn client(responses: Vec<Result<Value>>) -> (Client, Trace) {
    let seen = Trace::default();
    let api = Box::new(Mock {
        responses: Mutex::new(responses.into()),
        seen: seen.clone(),
    });
    (
        Client(Arc::new(Grant {
            token: "fake".into(),
            until: Instant::now() + Duration::from_secs(60),
            api,
        })),
        seen,
    )
}
fn item() -> Value {
    json!({"file":{},"id":"d!123","parentReference":{"driveId":"b!a-2","driveType":"documentLibrary"},
        "eTag":"one","name":"Team.xlsx","size":8,"@microsoft.graph.downloadUrl":"https://demo.sharepoint.com/download"})
}
fn page(value: i64) -> Value {
    json!({"columnIndex":16383,"rowIndex":1048575,"columnCount":1,"rowCount":1,"text":[[value.to_string()]],
        "values":[[value]],"formulas":[[value]],"valueTypes":[["Integer"]]})
}
fn grid(mut tail: Vec<Result<Value>>) -> (Grid, Trace) {
    let mut replies = vec![
        Ok(item()),
        Ok(item()),
        Ok(json!({"id":"book-1"})),
        Ok(
            json!({"value":[{"id":"{hidden}","name":"internal","visibility":"VeryHidden"},{"id":"{ABC-1}","name":"Team","visibility":"Visible"}]}),
        ),
        Ok(page(7)),
    ];
    replies.append(&mut tail);
    let (c, t) = client(replies);
    let w = c.resolve(LINK, Format::Xlsx).unwrap().workbook().unwrap();
    assert_eq!(w.sheets().len(), 1);
    let g = w.read(0, "xfd1048576").unwrap();
    (g, t)
}

#[test]
fn callback_accepts_only_matching_state_and_loopback_host() {
    let req = "GET /?code=a%2Bb&state=state HTTP/1.1\r\nHost: localhost:4567\r\n\r\n";
    assert_eq!(parse_callback(req, 4567, "state"), Some(Ok("a+b".into())));
    for bad in [
        "state=other",
        "state=state&state=more",
        "code=fake&state=state",
    ] {
        assert_eq!(
            parse_callback(&req.replace("state=state", bad), 4567, "state"),
            None
        );
    }
    assert!(parse_callback(req, 1234, "state").is_none());
    assert_eq!(
        parse_callback(&req.replace("code=", "error="), 4567, "state"),
        Some(Err(Error::Permission))
    );
    assert!(!SignIn::valid_id("unregistered"));
}
#[test]
fn share_encoding_is_exact_and_hosts_are_scoped() {
    let s = share("https://1drv.ms/x/s!ABC").unwrap();
    use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
    assert_eq!(
        URL_SAFE_NO_PAD
            .decode(
                s.trim_start_matches("shares/u!")
                    .trim_end_matches("/driveItem")
            )
            .unwrap(),
        b"https://1drv.ms/x/s!ABC"
    );
    for url in [
        "http://1drv.ms/x",
        "https://sharepoint.com.attacker.test/x",
        "https://evilsharepoint.com/x",
        "https://x@org.sharepoint.com/s",
        "https://127.0.0.1/x",
        "https://1drv.ms:444/x",
        "https://example.net/x",
    ] {
        assert!(!safe_url(url, false));
        assert!(!safe_url(url, true));
    }
}
#[test]
fn shared_snapshot_uses_real_drive_and_no_bearer_on_download() {
    let (c, t) = client(vec![
        Ok(json!({"remoteItem":item()})),
        Ok(item()),
        Ok(item()),
        Ok(json!("file")),
        Ok(item()),
    ]);
    let d = c.resolve(LINK, Format::Xlsx).unwrap();
    assert_eq!(d.snapshot().unwrap(), b"PK\x03\x04test");
    assert!(t.lock().unwrap()[1]
        .1
        .ends_with("/drives/b!a-2/items/d!123"));
}
#[test]
fn no_snapshot_on_version_race() {
    let mut newer = item();
    newer["eTag"] = json!("two");
    let (c, _) = client(vec![
        Ok(item()),
        Ok(item()),
        Ok(item()),
        Ok(json!("file")),
        Ok(newer),
    ]);
    assert_eq!(
        c.resolve(LINK, Format::Xlsx).unwrap().snapshot(),
        Err(Error::Changed)
    );
}
#[test]
fn reject_paths_oversize_and_wrong_type() {
    for (field, val) in [
        ("name", json!("../evil.xlsx")),
        ("name", json!("a.docx")),
        ("size", json!(67_108_865)),
        ("id", json!("../other")),
    ] {
        let mut v = item();
        v[field] = val;
        let (c, _) = client(vec![Ok(item()), Ok(v)]);
        assert!(c.resolve(LINK, Format::Xlsx).is_err());
    }
}
#[test]
fn onedrive_personal_is_copy_only() {
    let mut file = item();
    file["parentReference"]["driveType"] = json!("personal");
    let (c, t) = client(vec![Ok(file.clone()), Ok(file)]);
    assert!(matches!(
        c.resolve(LINK, Format::Xlsx).unwrap().workbook(),
        Err(Error::Unsupported)
    ));
    assert_eq!(t.lock().unwrap().len(), 2);
}
#[test]
fn coordinate_boundaries_and_path_syntax() {
    assert_eq!(point(" XFD1048576 "), Ok((16384, 1048576)));
    for s in [
        "", "A0", "XFE2", "A1048577", "A+1", "1e2", "A1:B2", "A1')", "A和", "A01",
    ] {
        assert_eq!(point(s), Err(Error::Address))
    }
}
#[test]
fn only_one_explicit_cell_is_written_then_verified() {
    let (g, t) = grid(vec![Ok(page(7)), Ok(page(9)), Ok(page(9))]);
    let after = g.edit("XFD1048576", "9").unwrap().publish().unwrap();
    assert_eq!(after.rows()[0][0].display(), "9");
    let log = t.lock().unwrap();
    assert_eq!(log.len(), 8);
    assert_eq!(log.iter().filter(|(m, _, _)| m == "PATCH").count(), 1);
    assert!(log[6]
        .1
        .ends_with("worksheets/%7BABC-1%7D/range(address='XFD1048576')"));
    assert_eq!(
        serde_json::from_slice::<Value>(&log[6].2).unwrap(),
        json!({"values":[[9.0]]})
    );
}
#[test]
fn concurrent_edits_and_formulas_block_patch() {
    let mut formula = page(7);
    formula["formulas"] = json!([["=3+4"]]);
    for value in [page(8), formula] {
        let (g, t) = grid(vec![Ok(value)]);
        assert!(matches!(
            g.edit("XFD1048576", "9").unwrap().publish(),
            Err(Error::Changed)
        ));
        assert!(!t.lock().unwrap().iter().any(|(m, _, _)| m == "PATCH"));
    }
}
#[test]
fn never_retry_an_ambiguous_write() {
    for tail in [
        vec![Ok(page(7)), Err(Error::Offline)],
        vec![Ok(page(7)), Ok(page(9)), Ok(page(10))],
    ] {
        let (g, t) = grid(tail);
        assert!(matches!(
            g.edit("XFD1048576", "9").unwrap().publish(),
            Err(Error::Unconfirmed)
        ));
        assert_eq!(
            t.lock()
                .unwrap()
                .iter()
                .filter(|(m, _, _)| m == "PATCH")
                .count(),
            1
        );
    }
}
#[test]
fn reject_blank_formula_precision_loss_and_invalid_numbers() {
    let (g, _) = grid(vec![]);
    for value in ["7", "", "=SUM(1)", "NaN", "inf", "1234567890123456"] {
        assert!(g.edit("XFD1048576", value).is_err())
    }
}
#[test]
fn safe_error_mapping() {
    assert_eq!(failure(429, b"", Some(96)), Error::Busy(96));
    assert_eq!(failure(412, b"", None), Error::Changed);
    assert_eq!(failure(423, b"", None), Error::Locked);
    assert_eq!(
        failure(
            400,
            br#"{"error":{"innerError":{"code":"invalidSessionAccessConflict"}}}"#,
            None
        ),
        Error::Locked
    );
}

#[test]
fn three_formats_require_the_matching_editor() {
    for (name, fmt) in [
        ("Study.docx", Format::Docx),
        ("Study.XLSX", Format::Xlsx),
        ("Study.pptx", Format::Pptx),
    ] {
        let mut i = item();
        i["name"] = json!(name);
        let (c, _) = client(vec![Ok(i.clone()), Ok(i)]);
        let doc = c.resolve(LINK, fmt).unwrap();
        assert_eq!(doc.name(), name);
        assert_eq!(doc.supports_workbook(), fmt == Format::Xlsx);
    }
}
#[test]
fn configured_id_must_be_a_public_application_id() {
    assert!(!SignIn::valid_id("00000000-0000-0000-0000-000000000000"));
    assert!(SignIn::valid_id("12345678-4321-1234-0000-1234567890ab"));
}
#[test]
fn malicious_download_host_never_receives_any_request() {
    let mut bad = item();
    bad["@microsoft.graph.downloadUrl"] = json!("https://example.net/b");
    let (c, t) = client(vec![Ok(item()), Ok(item()), Ok(bad)]);
    assert_eq!(
        c.resolve(LINK, Format::Xlsx).unwrap().snapshot(),
        Err(Error::Invalid)
    );
    assert_eq!(t.lock().unwrap().len(), 3);
}

mod shared;

#[test]
fn native_write_checks_original_type_before_dispatch() {
    let (g, trace) = grid(vec![Ok(page(4))]);
    assert_eq!(
        g.connection()
            .write_constant(0, "XFD1048576", &json!(7), &json!(9)),
        Err(Error::Changed)
    );
    assert_eq!(
        g.connection()
            .write_constant(0, "XFD1048576", &json!(7), &json!("=1+2")),
        Err(Error::Value)
    );
    assert!(!trace.lock().unwrap().iter().any(|(m, _, _)| m == "PATCH"));
}

#[test]
fn native_edit_verifies_the_persisted_value() {
    let (g, trace) = grid(vec![Ok(page(7)), Ok(json!({})), Ok(page(9))]);
    assert!(g
        .connection()
        .write_constant(0, "XFD1048576", &json!(7.0), &json!(9))
        .is_ok());
    let calls = trace.lock().unwrap();
    let changes: Vec<_> = calls.iter().filter(|(m, _, _)| m == "PATCH").collect();
    assert_eq!(changes.len(), 1);
    assert!(changes[0].1.ends_with("range(address='XFD1048576')"));
}

#[test]
fn admin_consent_is_distinct_from_user_decline_and_link_denial() {
    for (fields, expected) in [
        (
            "access_denied&error_description=AADSTS90094%3A+private",
            Error::AdminConsent,
        ),
        (
            "interaction_required&error_description=AADSTS90095%3A+private",
            Error::AdminConsent,
        ),
        (
            "access_denied&error_description=AADSTS65004%3A+private",
            Error::ConsentDenied,
        ),
        ("access_denied", Error::ConsentDenied),
        (
            "access_denied&error_description=AADSTS900940%3A+other",
            Error::ConsentDenied,
        ),
        (
            "access_denied&error_description=other+AADSTS90094%3A",
            Error::ConsentDenied,
        ),
        ("server_error", Error::Permission),
    ] {
        let req =
            format!("GET /?error={fields}&state=right HTTP/1.1\r\nHost: localhost:4567\r\n\r\n");
        assert_eq!(parse_callback(&req, 4567, "right"), Some(Err(expected)));
        assert_eq!(parse_callback(&req, 4567, "wrong"), None);
        assert_eq!(parse_callback(&req, 4568, "right"), None);
    }
    assert_eq!(
        failure(403, br#"{"error":{"code":"accessDenied"}}"#, None),
        Error::Permission
    );
}

#[test]
fn office_registration_can_be_overridden_without_silent_fallback() {
    const OTHER: &str = "01234567-89ab-cdef-0123-456789abcdef";
    assert_eq!(
        SignIn::resolve_id(None, None).as_deref(),
        Some("b9c50883-0237-4c59-a181-6f472e90824e")
    );
    assert_eq!(
        SignIn::resolve_id(None, Some(OTHER)).as_deref(),
        Some(OTHER)
    );
    assert_eq!(
        SignIn::resolve_id(Some(OTHER.into()), Some("bad")).as_deref(),
        Some(OTHER)
    );
    assert_eq!(SignIn::resolve_id(Some(String::new()), Some(OTHER)), None);
    assert_eq!(SignIn::resolve_id(None, Some("bad")), None);
}
