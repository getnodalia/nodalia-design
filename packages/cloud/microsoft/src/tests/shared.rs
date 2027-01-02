// SPDX-License-Identifier: MIT
//! Two independent clients against one in-memory workbook.
use super::*;

#[derive(Clone, Default)]
struct Shared {
    state: Arc<Mutex<SheetState>>,
}
#[derive(Default)]
struct SheetState {
    a1: i64,
    b1: i64,
    writes: usize,
    readonly: bool,
    uncertain: bool,
}
impl Api for Shared {
    fn send(&self, c: Call<'_>) -> Result<Vec<u8>> {
        let reply = if c.url.ends_with("/closeSession") {
            return Ok(vec![]);
        } else if c.url.ends_with("/createSession") {
            json!({"id":"book-1"})
        } else if c.url.ends_with("/worksheets") {
            json!({"value":[{"id":"{ABC-1}","name":"Team","visibility":"Visible"}]})
        } else if c.url.contains("/range(") {
            assert_eq!(c.session, Some("book-1"));
            let mut s = self.state.lock().unwrap();
            if c.method == "GET" {
                assert!(c.url.ends_with("/range(address='A1:F12')"));
                let mut v = vec![vec![0; 6]; 12];
                v[0][0] = s.a1;
                v[0][1] = s.b1;
                let text: Vec<Vec<String>> = v
                    .iter()
                    .map(|r| r.iter().map(|c| c.to_string()).collect())
                    .collect();
                json!({"columnIndex":0,"rowIndex":0,"rowCount":12,"columnCount":6,"text":text,"values":v,"formulas":v,"valueTypes":vec![vec!["Integer";6];12]})
            } else {
                assert_eq!(c.method, "PATCH");
                if s.readonly {
                    return Err(Error::Permission);
                }
                let v: Value = serde_json::from_slice(c.body).unwrap();
                let n = v["values"][0][0].as_f64().unwrap() as i64;
                assert_eq!(v, json!({"values":[[n as f64]]}));
                if c.url.ends_with("/range(address='A1')") {
                    s.a1 = n
                } else if c.url.ends_with("/range(address='B1')") {
                    s.b1 = n
                } else {
                    panic!()
                }
                s.writes += 1;
                if s.uncertain {
                    return Err(Error::Offline);
                }
                json!({})
            }
        } else {
            item()
        };
        Ok(reply.to_string().into_bytes())
    }
}
impl Shared {
    fn open(&self, user: &str) -> Workbook {
        let c = Client(Arc::new(Grant {
            token: user.to_owned(),
            until: Instant::now() + Duration::from_secs(60),
            api: Box::new(self.clone()),
        }));
        c.resolve(LINK, Format::Xlsx).unwrap().workbook().unwrap()
    }
}
#[test]
fn separate_users_preserve_changes_to_other_cells() {
    let store = Shared::default();
    let a = store.open("student1");
    let b = store.open("student2");
    let ea = a.read(0, "A1").unwrap().edit("A1", "17").unwrap();
    let eb = b.read(0, "A1").unwrap().edit("B1", "33").unwrap();
    ea.publish().unwrap();
    eb.publish().unwrap();
    for book in [a, b, store.open("reviewer")] {
        let g = book.read(0, "A1").unwrap();
        assert_eq!(g.rows()[0][0].raw(), "17");
        assert_eq!(g.rows()[0][1].raw(), "33");
    }
    assert_eq!(store.state.lock().unwrap().writes, 2);
}
#[test]
fn same_cell_stale_commit_does_not_overwrite() {
    let store = Shared::default();
    let a = store.open("student1");
    let b = store.open("student2");
    let ea = a.read(0, "A1").unwrap().edit("B1", "41").unwrap();
    let eb = b.read(0, "A1").unwrap().edit("B1", "88").unwrap();
    eb.publish().unwrap();
    assert!(matches!(ea.publish(), Err(Error::Changed)));
    let s = store.state.lock().unwrap();
    assert_eq!((s.a1, s.b1, s.writes), (0, 88, 1));
}
#[test]
fn permission_revocation_and_lost_acknowledgement() {
    let store = Shared::default();
    let a = store.open("student1");
    let b = store.open("student2");
    let ea = a.read(0, "A1").unwrap().edit("A1", "41").unwrap();
    store.state.lock().unwrap().readonly = true;
    assert!(matches!(ea.publish(), Err(Error::Permission)));
    assert_eq!(store.state.lock().unwrap().writes, 0);
    store.state.lock().unwrap().readonly = false;
    store.state.lock().unwrap().uncertain = true;
    let eb = b.read(0, "A1").unwrap().edit("B1", "88").unwrap();
    assert!(matches!(eb.publish(), Err(Error::Unconfirmed)));
    assert_eq!(a.read(0, "A1").unwrap().rows()[0][1].raw(), "88");
    assert_eq!(store.state.lock().unwrap().writes, 1);
}
