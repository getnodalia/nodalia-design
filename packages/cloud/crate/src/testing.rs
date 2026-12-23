// SPDX-License-Identifier: MIT
//! Test helpers: a scratch folder and a small in-memory WebDAV server on 127.0.0.1.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::map_entry
)]

use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use crate::path::percent_decode;

static COUNTER: AtomicU64 = AtomicU64::new(0);

pub fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "nodalia-cloud-{name}-{}-{}",
        std::process::id(),
        COUNTER.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[derive(Clone)]
pub struct Node {
    pub dir: bool,
    pub data: Vec<u8>,
    pub version: u64,
}

#[derive(Default)]
pub struct Store {
    /// Decoded path without a trailing slash (`/dav/a.txt`) to what is there.
    pub nodes: BTreeMap<String, Node>,
    pub version: u64,
    /// Every request line and its headers, lower-cased.
    pub log: Vec<String>,
}

pub struct Dav {
    pub address: String,
    pub store: Arc<Mutex<Store>>,
    /// Whether PUT answers an `ETag` header.
    pub etag_on_put: Arc<Mutex<bool>>,
}

pub const USER: &str = "ana";
pub const PASSWORD: &str = "s3cret pass";

impl Dav {
    /// Serves `/dav` and expects [`USER`] and [`PASSWORD`].
    pub fn start() -> Dav {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = format!("http://{}/dav", listener.local_addr().unwrap());
        let store = Arc::new(Mutex::new(Store::default()));
        store.lock().unwrap().nodes.insert(
            "/dav".into(),
            Node {
                dir: true,
                data: Vec::new(),
                version: 0,
            },
        );
        let etag_on_put = Arc::new(Mutex::new(true));
        let (s, e) = (store.clone(), etag_on_put.clone());
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let (s, e) = (s.clone(), e.clone());
                std::thread::spawn(move || serve(stream, &s, &e));
            }
        });
        Dav {
            address,
            store,
            etag_on_put,
        }
    }

    pub fn put(&self, path: &str, data: &[u8]) {
        let mut store = self.store.lock().unwrap();
        store.version += 1;
        let version = store.version;
        store.nodes.insert(
            format!("/dav{path}"),
            Node {
                dir: false,
                data: data.to_vec(),
                version,
            },
        );
    }

    pub fn get(&self, path: &str) -> Option<Vec<u8>> {
        let store = self.store.lock().unwrap();
        store
            .nodes
            .get(&format!("/dav{path}"))
            .map(|n| n.data.clone())
    }

    pub fn log(&self) -> Vec<String> {
        self.store.lock().unwrap().log.clone()
    }
}

fn etag(node: &Node) -> String {
    format!("\"v{}\"", node.version)
}

fn serve(mut stream: TcpStream, store: &Mutex<Store>, etag_on_put: &Mutex<bool>) {
    let mut buf = Vec::new();
    let mut chunk = [0u8; 8192];
    let (head, body) = loop {
        let n = stream.read(&mut chunk).unwrap_or(0);
        if n == 0 {
            return;
        }
        buf.extend_from_slice(&chunk[..n]);
        let Some(split) = buf.windows(4).position(|w| w == b"\r\n\r\n") else {
            continue;
        };
        let head = String::from_utf8_lossy(&buf[..split]).to_string();
        let len = head
            .lines()
            .find_map(|l| {
                l.to_ascii_lowercase()
                    .strip_prefix("content-length:")
                    .map(|v| v.trim().parse::<usize>().unwrap_or(0))
            })
            .unwrap_or(0);
        while buf.len() < split + 4 + len {
            let n = stream.read(&mut chunk).unwrap_or(0);
            if n == 0 {
                break;
            }
            buf.extend_from_slice(&chunk[..n]);
        }
        break (head, buf[split + 4..].to_vec());
    };
    let mut lines = head.lines();
    let request_line = lines.next().unwrap_or("").to_string();
    let mut parts = request_line.split(' ');
    let method = parts.next().unwrap_or("").to_string();
    let target = parts.next().unwrap_or("").to_string();
    let headers: BTreeMap<String, String> = lines
        .filter_map(|l| l.split_once(':'))
        .map(|(k, v)| (k.trim().to_ascii_lowercase(), v.trim().to_string()))
        .collect();
    let path = percent_decode(&target).trim_end_matches('/').to_string();

    let mut store = store.lock().unwrap();
    store
        .log
        .push(format!("{method} {target} {headers:?}").to_ascii_lowercase());

    let expected = format!(
        "Basic {}",
        super_base64(format!("{USER}:{PASSWORD}").as_bytes())
    );
    let answer = |status: &str, extra: &str, body: &[u8]| {
        let mut out = format!(
            "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n{extra}\r\n",
            body.len()
        )
        .into_bytes();
        out.extend_from_slice(body);
        out
    };
    let response = if headers.get("authorization") != Some(&expected) {
        answer("401 Unauthorized", "", b"")
    } else {
        match method.as_str() {
            "PROPFIND" => match store.nodes.get(&path) {
                None => answer("404 Not Found", "", b""),
                Some(node) => {
                    let mut xml =
                        String::from(r#"<?xml version="1.0"?><D:multistatus xmlns:D="DAV:">"#);
                    let mut one = |p: &str, n: &Node| {
                        let href = p
                            .split('/')
                            .map(crate::path::percent_encode)
                            .collect::<Vec<_>>()
                            .join("/");
                        let kind = if n.dir { "<D:collection/>" } else { "" };
                        let slash = if n.dir { "/" } else { "" };
                        xml.push_str(&format!(
                            "<D:response><D:href>{href}{slash}</D:href><D:propstat><D:prop><D:resourcetype>{kind}</D:resourcetype><D:getcontentlength>{}</D:getcontentlength><D:getlastmodified>Wed, 16 Dec 2026 21:42:29 GMT</D:getlastmodified><D:getetag>{}</D:getetag></D:prop><D:status>HTTP/1.1 200 OK</D:status></D:propstat></D:response>",
                            n.data.len(),
                            etag(n).replace('"', "&quot;")
                        ));
                    };
                    one(&path, node);
                    if headers.get("depth").map(String::as_str) == Some("1") {
                        let prefix = format!("{path}/");
                        for (p, n) in &store.nodes {
                            if p.strip_prefix(&prefix)
                                .is_some_and(|rest| !rest.contains('/'))
                            {
                                one(p, n);
                            }
                        }
                    }
                    xml.push_str("</D:multistatus>");
                    answer("207 Multi-Status", "", xml.as_bytes())
                }
            },
            "GET" => match store.nodes.get(&path) {
                Some(node) if !node.dir => answer(
                    "200 OK",
                    &format!(
                        "ETag: {}\r\nLast-Modified: Wed, 16 Dec 2026 21:42:29 GMT\r\n",
                        etag(node)
                    ),
                    &node.data,
                ),
                _ => answer("404 Not Found", "", b""),
            },
            "PUT" => {
                let parent = path.rsplit_once('/').map_or("", |(p, _)| p).to_string();
                let now = store.nodes.get(&path).cloned();
                let fails = headers.get("if-none-match").is_some_and(|_| now.is_some())
                    || headers
                        .get("if-match")
                        .is_some_and(|m| now.as_ref().map(etag).as_ref() != Some(m));
                if fails {
                    answer("412 Precondition Failed", "", b"")
                } else if !store.nodes.get(&parent).is_some_and(|n| n.dir) {
                    answer("409 Conflict", "", b"")
                } else {
                    store.version += 1;
                    let node = Node {
                        dir: false,
                        data: body,
                        version: store.version,
                    };
                    let extra = if *etag_on_put.lock().unwrap() {
                        format!("ETag: {}\r\n", etag(&node))
                    } else {
                        String::new()
                    };
                    store.nodes.insert(path, node);
                    answer("201 Created", &extra, b"")
                }
            }
            "MKCOL" => {
                if store.nodes.contains_key(&path) {
                    answer("405 Method Not Allowed", "", b"")
                } else {
                    store.nodes.insert(
                        path,
                        Node {
                            dir: true,
                            data: Vec::new(),
                            version: 0,
                        },
                    );
                    answer("201 Created", "", b"")
                }
            }
            "DELETE" => {
                let prefix = format!("{path}/");
                let before = store.nodes.len();
                store
                    .nodes
                    .retain(|p, _| p != &path && !p.starts_with(&prefix));
                if store.nodes.len() == before {
                    answer("404 Not Found", "", b"")
                } else {
                    answer("204 No Content", "", b"")
                }
            }
            "MOVE" => {
                let dest = headers.get("destination").cloned().unwrap_or_default();
                let dest = dest.split_once("://").map_or("", |(_, r)| r);
                let dest = percent_decode(dest.find('/').map_or("", |i| &dest[i..]));
                if !store.nodes.contains_key(&path) {
                    answer("404 Not Found", "", b"")
                } else if store.nodes.contains_key(&dest) {
                    answer("412 Precondition Failed", "", b"")
                } else {
                    let prefix = format!("{path}/");
                    let moved: Vec<_> = store
                        .nodes
                        .iter()
                        .filter(|(p, _)| *p == &path || p.starts_with(&prefix))
                        .map(|(p, n)| (p.clone(), n.clone()))
                        .collect();
                    for (p, n) in moved {
                        store.nodes.remove(&p);
                        store.nodes.insert(format!("{dest}{}", &p[path.len()..]), n);
                    }
                    answer("201 Created", "", b"")
                }
            }
            _ => answer("405 Method Not Allowed", "", b""),
        }
    };
    drop(store);
    let _ = stream.write_all(&response);
    let _ = stream.flush();
}

/// Base64 written a second way, so the test server does not check the code under test with itself.
fn super_base64(bytes: &[u8]) -> String {
    let alphabet: Vec<char> = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/"
        .chars()
        .collect();
    let bits: String = bytes.iter().map(|b| format!("{b:08b}")).collect();
    let mut out = String::new();
    let mut i = 0;
    while i < bits.len() {
        let mut six = bits[i..(i + 6).min(bits.len())].to_string();
        while six.len() < 6 {
            six.push('0');
        }
        out.push(alphabet[usize::from_str_radix(&six, 2).unwrap()]);
        i += 6;
    }
    while !out.len().is_multiple_of(4) {
        out.push('=');
    }
    out
}
