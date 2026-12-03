//! The release list from github.com's web pages, which have no hourly limit.
//!
//! The REST API answers 60 anonymous requests an hour per IP address, and a household or an office
//! with a few Nodalia apps spends that without trying. The pages a browser reads to show a
//! repository's releases are not the API and are not counted against it, so the lookup reads them
//! first and only falls back to the API when they cannot be read:
//!
//! - `github.com/<repo>/releases/latest` redirects to the newest release's tag;
//! - `github.com/<repo>/releases/expanded_assets/<tag>` lists that release's files with their
//!   SHA-256 digests (what the release page loads when it opens the list of files);
//! - `github.com/<repo>/releases.atom` names the older releases, for the day the newest one has no
//!   package for this system (a release for macOS only);
//! - `raw.githubusercontent.com/<repo>/<tag>/docs/release-notes/v<version>.md` holds the notes:
//!   every Nodalia repository keeps them there, and the release's text is made from that file.
//!
//! The result is written in the shape of the API's release list, so the rest of the crate reads
//! one format whichever way it was found, and the list kept on disk serves either.

use serde_json::{json, Value};

use crate::download;
use crate::Error;

/// Where the pages live. Always GitHub's; the tests point it at a local server.
pub(crate) struct Hosts<'a> {
    /// `https://github.com`
    pub site: &'a str,
    /// `https://raw.githubusercontent.com`
    pub raw: &'a str,
}

pub(crate) const GITHUB: Hosts<'static> = Hosts {
    site: "https://github.com",
    raw: "https://raw.githubusercontent.com",
};

/// How many releases older than the newest are looked through for one with a package for this
/// system.
const OLDER: usize = 5;

/// A page of files is a few kilobytes; a hundred times that is not one.
const PAGE_LIMIT: u64 = 2 * 1024 * 1024;

/// The most files one release is read to have.
const MAX_ASSETS: usize = 200;

/// A file of the release, as its page lists it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct WebAsset {
    pub name: String,
    /// The name as the link spells it (percent-encoded), for the download URL.
    pub path: String,
    /// Lower-case hex, if the page shows one.
    pub sha256: Option<String>,
}

/// The release list for `app`, in the shape of the API's: the newest release, and the older ones
/// looked through when it has no package for this system.
pub(crate) fn releases(repo: &str, markers: &[&str]) -> Result<Vec<u8>, Error> {
    list(&GITHUB, repo, markers)
}

fn list(hosts: &Hosts, repo: &str, markers: &[&str]) -> Result<Vec<u8>, Error> {
    let site = hosts.site;
    let page = download::redirect_target(&format!("{site}/{repo}/releases/latest"))?
        .ok_or(Error::BadResponse)?;
    let page = if page.starts_with('/') {
        format!("{site}{page}")
    } else {
        page
    };
    let Some(latest) = tag_from_page_at(site, &page, repo) else {
        // A repository with no release sends `latest` to its list of releases.
        return if page.trim_end_matches('/') == format!("{site}/{repo}/releases") {
            Ok(b"[]".to_vec())
        } else {
            Err(Error::BadResponse)
        };
    };

    let mut found: Vec<(String, Vec<WebAsset>)> = Vec::new();
    let assets = assets_of(hosts, repo, &latest)?;
    let mine = has_package(&assets, markers);
    found.push((latest.clone(), assets));
    if !mine {
        for tag in older_tags(hosts, repo, &latest).into_iter().take(OLDER) {
            let Ok(assets) = assets_of(hosts, repo, &tag) else {
                break;
            };
            let mine = has_package(&assets, markers);
            found.push((tag, assets));
            if mine {
                break;
            }
        }
    }

    // The release the rest of the crate will pick: the first with a package for this system,
    // else the newest. Only it needs its notes and complete digests.
    let chosen = found
        .iter()
        .position(|(_, assets)| has_package(assets, markers))
        .unwrap_or(0);
    let (tag, assets) = &mut found[chosen];
    fill_digests(hosts, repo, tag, assets);
    let notes = notes_of(hosts, repo, tag);

    let releases: Vec<Value> = found
        .iter()
        .enumerate()
        .map(|(n, (tag, assets))| {
            json!({
                "tag_name": tag,
                "draft": false,
                "prerelease": false,
                "body": if n == chosen { notes.as_str() } else { "" },
                "html_url": format!("{site}/{repo}/releases/tag/{tag}"),
                "assets": assets.iter().map(|a| {
                    let mut asset = json!({
                        "name": a.name,
                        "browser_download_url":
                            format!("{site}/{repo}/releases/download/{tag}/{}", a.path),
                    });
                    if let (Some(sha), Some(map)) = (&a.sha256, asset.as_object_mut()) {
                        map.insert("digest".into(), Value::String(format!("sha256:{sha}")));
                    }
                    asset
                }).collect::<Vec<_>>(),
            })
        })
        .collect();
    serde_json::to_vec(&releases).map_err(|_| Error::BadResponse)
}

/// Whether one of the files is a package for this operating system.
fn has_package(assets: &[WebAsset], markers: &[&str]) -> bool {
    assets.iter().any(|a| {
        let name = a.name.to_ascii_lowercase();
        markers.iter().any(|m| name.ends_with(m))
    })
}

/// The files of a release.
fn assets_of(hosts: &Hosts, repo: &str, tag: &str) -> Result<Vec<WebAsset>, Error> {
    let url = format!("{}/{repo}/releases/expanded_assets/{tag}", hosts.site);
    let body = download::get_text(&url, PAGE_LIMIT)?.ok_or(Error::BadResponse)?;
    let html = String::from_utf8_lossy(&body);
    // A page that lists neither packages nor the source archives is not the page this reads
    // (GitHub changed it, or sent a sign-in or error page): say so, and let the API answer.
    if !html.contains("/releases/download/") && !html.contains("/archive/refs/tags/") {
        return Err(Error::BadResponse);
    }
    Ok(parse_assets(&html, repo, tag))
}

/// The files and digests in the page `releases/expanded_assets/<tag>` answers.
pub(crate) fn parse_assets(html: &str, repo: &str, tag: &str) -> Vec<WebAsset> {
    let needle = format!("href=\"/{repo}/releases/download/{tag}/");
    let starts: Vec<usize> = html.match_indices(&needle).map(|(i, _)| i).collect();
    let mut assets: Vec<WebAsset> = Vec::new();
    for (n, &start) in starts.iter().enumerate() {
        // Everything up to the next file's link is this file's row: its digest is in it.
        let end = starts.get(n + 1).copied().unwrap_or(html.len());
        let row = &html[start + needle.len()..end];
        let Some(path) = row.split('"').next() else {
            continue;
        };
        let Some(name) = percent_decode(path) else {
            continue;
        };
        let plain = !name.is_empty()
            && name.len() <= 255
            && !name.contains(['/', '\\', '&', '<', '>', '"', '?', '#'])
            && !name.chars().any(char::is_control)
            && path.bytes().all(|b| b.is_ascii_graphic());
        if !plain || assets.iter().any(|a| a.name == name) {
            continue;
        }
        assets.push(WebAsset {
            name,
            path: path.to_owned(),
            sha256: first_digest(row),
        });
        if assets.len() >= MAX_ASSETS {
            break;
        }
    }
    assets
}

/// The first `sha256:<64 hex digits>` in `text`.
fn first_digest(text: &str) -> Option<String> {
    text.match_indices("sha256:").find_map(|(i, marker)| {
        let hex = text.get(i + marker.len()..i + marker.len() + 64)?;
        crate::release::is_sha256(hex).then(|| hex.to_ascii_lowercase())
    })
}

fn percent_decode(text: &str) -> Option<String> {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            let hex = text.get(i + 1..i + 3)?;
            out.push(u8::from_str_radix(hex, 16).ok()?);
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8(out).ok()
}

/// The tags of the releases older than `latest`, newest first, from the repository's feed.
/// Empty when the feed cannot be read or does not hold `latest`: the older releases are only a
/// help for the rare release that has no package for this system.
fn older_tags(hosts: &Hosts, repo: &str, latest: &str) -> Vec<String> {
    let url = format!("{}/{repo}/releases.atom", hosts.site);
    let Ok(Some(body)) = download::get_text(&url, PAGE_LIMIT) else {
        return Vec::new();
    };
    tags_after(&String::from_utf8_lossy(&body), hosts.site, repo, latest)
}

pub(crate) fn tags_after(feed: &str, site: &str, repo: &str, latest: &str) -> Vec<String> {
    let prefix = format!("{site}/{repo}/releases/tag/");
    let mut tags: Vec<String> = Vec::new();
    for (i, _) in feed.match_indices(&prefix) {
        let rest = &feed[i..];
        let url = rest.split(['"', '\'', '<', ' ']).next().unwrap_or_default();
        if let Some(tag) = tag_from_page_at(site, url, repo) {
            if !tags.contains(&tag) {
                tags.push(tag);
            }
        }
    }
    match tags.iter().position(|t| t == latest) {
        Some(at) => tags.split_off(at + 1),
        None => Vec::new(),
    }
}

/// The release's notes, Markdown, or nothing if they cannot be read: they only fill a window.
fn notes_of(hosts: &Hosts, repo: &str, tag: &str) -> String {
    let version = crate::version::strip(tag);
    let url = format!(
        "{}/{repo}/{tag}/docs/release-notes/v{version}.md",
        hosts.raw
    );
    match download::get_text(&url, 512 * 1024) {
        Ok(Some(body)) => String::from_utf8_lossy(&body).into_owned(),
        _ => String::new(),
    }
}

/// For files the page showed no digest for, the one in the release's `SHA256SUMS*` files.
fn fill_digests(hosts: &Hosts, repo: &str, tag: &str, assets: &mut [WebAsset]) {
    let is_sums = |name: &str| name.to_ascii_lowercase().starts_with("sha256sums");
    if !assets
        .iter()
        .any(|a| a.sha256.is_none() && !is_sums(&a.name))
    {
        return;
    }
    let sums: Vec<String> = assets
        .iter()
        .filter(|a| is_sums(&a.name))
        .take(4)
        .map(|a| a.path.clone())
        .collect();
    for path in sums {
        let url = format!("{}/{repo}/releases/download/{tag}/{path}", hosts.site);
        let Ok(Some(body)) = download::get_text(&url, 256 * 1024) else {
            continue;
        };
        let text = String::from_utf8_lossy(&body);
        for asset in assets.iter_mut().filter(|a| a.sha256.is_none()) {
            if let Some(sha) = digest_in_sums(&text, &asset.name) {
                asset.sha256 = Some(sha);
            }
        }
    }
}

/// The digest `sha256sum` printed for `name`: `<hex>  <name>` or `<hex> *<name>`.
pub(crate) fn digest_in_sums(sums: &str, name: &str) -> Option<String> {
    sums.lines().find_map(|line| {
        let (hex, file) = line.trim().split_once(char::is_whitespace)?;
        let file = file.trim_start().trim_start_matches('*');
        let file = file.strip_prefix("./").unwrap_or(file);
        (file == name && crate::release::is_sha256(hex)).then(|| hex.to_ascii_lowercase())
    })
}

/// `<site>/owner/repo/releases/tag/v1.2.3` → `v1.2.3`, only for this repository.
/// The redirect of a repository with no release goes to `/releases`, which names no tag.
pub(crate) fn tag_from_page_at(site: &str, page: &str, repo: &str) -> Option<String> {
    let prefix = format!("{site}/{repo}/releases/tag/");
    let tag = page.strip_prefix(&prefix)?;
    let tag = tag.split(['?', '#']).next().unwrap_or_default();
    let ok = !tag.is_empty()
        && tag.len() <= 100
        && tag
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_' | '+'));
    ok.then(|| tag.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{BufRead, Write};
    use std::sync::{Arc, Mutex};

    const SHA_A: &str = "b67b4e941161393d919d5e7965fcea351b5cf15e7a7efae02580f1863539168d";
    const SHA_B: &str = "732dc95f91285914322618bfef3a493bebc030801be61d54a6beb4448ece6729";
    const SHA_C: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

    /// What GitHub's page of files looks like, cut down to what the reader depends on.
    fn page(repo: &str, tag: &str, files: &[(&str, Option<&str>)]) -> String {
        let mut html = String::from("<div class=\"Box\"><ul>");
        for (name, digest) in files {
            html += &format!(
                "<li><a href=\"/{repo}/releases/download/{tag}/{name}\" rel=\"nofollow\">\
                 <span class=\"text-bold\">{name}</span></a>"
            );
            if let Some(d) = digest {
                html += &format!(
                    "<span class=\"Truncate-text\">sha256:{d}</span>\
                     <clipboard-copy value=\"sha256:{d}\"></clipboard-copy>"
                );
            }
            html += "<span>13.1 MB</span></li>";
        }
        html += &format!(
            "<li><a href=\"/{repo}/archive/refs/tags/{tag}.zip\">Source code (zip)</a></li></ul></div>"
        );
        html
    }

    #[test]
    fn the_files_and_their_digests_come_from_the_page() {
        let html = page(
            "o/r",
            "v1.2.0",
            &[
                ("app-1.2.0-linux-x86_64.AppImage", Some(SHA_A)),
                ("app-1.2.0-linux-x86_64.AppImage.zsync", Some(SHA_B)),
                ("app-1.2.0-macos-universal.dmg", None),
            ],
        );
        let assets = parse_assets(&html, "o/r", "v1.2.0");
        assert_eq!(assets.len(), 3);
        assert_eq!(assets[0].name, "app-1.2.0-linux-x86_64.AppImage");
        assert_eq!(assets[0].sha256.as_deref(), Some(SHA_A));
        assert_eq!(assets[1].sha256.as_deref(), Some(SHA_B));
        // A file the page shows no digest for does not borrow its neighbour's.
        assert_eq!(assets[2].sha256, None);
    }

    #[test]
    fn a_link_to_another_release_or_repository_is_not_a_file() {
        let html = page("o/r", "v1.1.0", &[("a.AppImage", Some(SHA_A))])
            + &page("x/y", "v1.2.0", &[("b.AppImage", Some(SHA_B))]);
        assert!(parse_assets(&html, "o/r", "v1.2.0").is_empty());
    }

    #[test]
    fn odd_names_are_dropped_and_encoded_ones_are_read() {
        let html = "<a href=\"/o/r/releases/download/v1/My%20App-1.dmg\">x</a>\
                    <a href=\"/o/r/releases/download/v1/../../x\">x</a>\
                    <a href=\"/o/r/releases/download/v1/a%2Fb\">x</a>\
                    <a href=\"/o/r/releases/download/v1/%zz\">x</a>\
                    <a href=\"/o/r/releases/download/v1/ok.msi\">x</a>\
                    <a href=\"/o/r/releases/download/v1/ok.msi\">x</a>";
        let assets = parse_assets(html, "o/r", "v1");
        let names: Vec<_> = assets.iter().map(|a| a.name.as_str()).collect();
        assert_eq!(names, ["My App-1.dmg", "ok.msi"]);
        assert_eq!(assets[0].path, "My%20App-1.dmg");
    }

    #[test]
    fn a_digest_must_be_whole_to_count() {
        assert_eq!(first_digest("sha256:abc"), None);
        assert_eq!(first_digest(&format!("sha256:{}", &SHA_A[..63])), None);
        assert_eq!(
            first_digest(&format!("sha1:{SHA_B} sha256:{SHA_A}")).as_deref(),
            Some(SHA_A)
        );
    }

    #[test]
    fn the_older_releases_come_after_the_newest_in_the_feed() {
        let feed = "<feed>\
            <entry><link rel=\"alternate\" href=\"https://github.com/o/r/releases/tag/v1.3.0\"/></entry>\
            <entry><link rel=\"alternate\" href=\"https://github.com/o/r/releases/tag/v1.2.0\"/></entry>\
            <entry><link rel=\"alternate\" href=\"https://github.com/o/r/releases/tag/v1.1.0\"/></entry>\
            <entry><link rel=\"alternate\" href=\"https://github.com/other/r/releases/tag/v9.0.0\"/></entry>\
            </feed>";
        let site = "https://github.com";
        assert_eq!(
            tags_after(feed, site, "o/r", "v1.3.0"),
            ["v1.2.0", "v1.1.0"]
        );
        assert_eq!(tags_after(feed, site, "o/r", "v1.2.0"), ["v1.1.0"]);
        // A feed that does not hold the newest release says nothing about what is older.
        assert!(tags_after(feed, site, "o/r", "v2.0.0").is_empty());
        assert!(tags_after("", site, "o/r", "v1.3.0").is_empty());
    }

    #[test]
    fn a_digest_is_found_in_a_sums_file() {
        let sums = format!(
            "{SHA_A}  a-1.0.AppImage\n{SHA_B} *b-1.0.dmg\n{SHA_C}  ./c-1.0.msi\nnot a line\n"
        );
        assert_eq!(
            digest_in_sums(&sums, "a-1.0.AppImage").as_deref(),
            Some(SHA_A)
        );
        assert_eq!(digest_in_sums(&sums, "b-1.0.dmg").as_deref(), Some(SHA_B));
        assert_eq!(digest_in_sums(&sums, "c-1.0.msi").as_deref(), Some(SHA_C));
        assert_eq!(digest_in_sums(&sums, "d-1.0.msi"), None);
        assert_eq!(digest_in_sums("abc  x\n", "x"), None);
    }

    type Route = (String, u16, Vec<(String, String)>, String);

    /// A web server for the pages the lookup reads. `{base}` in a route's headers and body is
    /// the server's own address. Any path without a route is a 404. Returns the address and the
    /// paths it was asked for.
    fn server(routes: Vec<Route>) -> (String, Arc<Mutex<Vec<String>>>) {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
        let seen = Arc::new(Mutex::new(Vec::new()));
        let (log, own) = (seen.clone(), base.clone());
        std::thread::spawn(move || {
            for stream in listener.incoming() {
                let Ok(mut stream) = stream else { return };
                let Ok(clone) = stream.try_clone() else {
                    continue;
                };
                let mut reader = std::io::BufReader::new(clone);
                let mut request = String::new();
                if reader.read_line(&mut request).unwrap_or(0) == 0 {
                    continue;
                }
                loop {
                    let mut line = String::new();
                    if reader.read_line(&mut line).unwrap_or(0) == 0 || line.trim().is_empty() {
                        break;
                    }
                }
                let mut parts = request.split_whitespace();
                let (method, path) = (parts.next().unwrap_or(""), parts.next().unwrap_or(""));
                log.lock().unwrap().push(path.to_owned());
                let (status, headers, body) = match routes.iter().find(|(p, ..)| p == path) {
                    Some((_, s, h, b)) => (*s, h.clone(), b.replace("{base}", &own)),
                    None => (404, Vec::new(), String::new()),
                };
                let mut head = format!(
                    "HTTP/1.1 {status} X\r\nContent-Length: {}\r\nConnection: close\r\n",
                    body.len()
                );
                for (k, v) in headers {
                    head += &format!("{k}: {}\r\n", v.replace("{base}", &own));
                }
                head += "\r\n";
                let _ = stream.write_all(head.as_bytes());
                if method != "HEAD" {
                    let _ = stream.write_all(body.as_bytes());
                }
                let _ = stream.flush();
            }
        });
        (base, seen)
    }

    fn redirect(from: &str, to: &str) -> Route {
        (
            from.into(),
            302,
            vec![("Location".into(), to.into())],
            String::new(),
        )
    }

    fn ok(path: &str, body: String) -> Route {
        (path.into(), 200, Vec::new(), body)
    }

    fn hosts(base: &str) -> Hosts<'_> {
        Hosts {
            site: base,
            raw: base,
        }
    }

    #[test]
    fn the_newest_release_is_read_from_the_web_pages() {
        let (base, seen) = server(vec![
            redirect("/o/r/releases/latest", "{base}/o/r/releases/tag/v1.2.0"),
            ok(
                "/o/r/releases/expanded_assets/v1.2.0",
                page(
                    "o/r",
                    "v1.2.0",
                    &[
                        ("app-1.2.0-linux-x86_64.AppImage", Some(SHA_A)),
                        ("app-1.2.0-macos-universal.dmg", None),
                        ("SHA256SUMS", None),
                    ],
                ),
            ),
            ok(
                "/o/r/releases/download/v1.2.0/SHA256SUMS",
                format!("{SHA_C}  app-1.2.0-macos-universal.dmg\n"),
            ),
            ok(
                "/o/r/v1.2.0/docs/release-notes/v1.2.0.md",
                "## Notes\n".into(),
            ),
        ]);
        let body = list(&hosts(&base), "o/r", &[".appimage"]).unwrap();
        let list: Value = serde_json::from_slice(&body).unwrap();
        let release = &list[0];
        assert_eq!(release["tag_name"], "v1.2.0");
        assert_eq!(release["body"], "## Notes\n");
        assert_eq!(
            release["html_url"],
            format!("{base}/o/r/releases/tag/v1.2.0")
        );
        let assets = release["assets"].as_array().unwrap();
        assert_eq!(assets[0]["digest"], format!("sha256:{SHA_A}"));
        assert_eq!(
            assets[0]["browser_download_url"],
            format!("{base}/o/r/releases/download/v1.2.0/app-1.2.0-linux-x86_64.AppImage")
        );
        // The disk image's digest came from the release's SHA256SUMS.
        assert_eq!(assets[1]["digest"], format!("sha256:{SHA_C}"));
        // The crate's own reader takes it as it takes the API's list.
        let parsed = crate::parse_release_list(&body, &["x86_64.appimage"]).unwrap();
        assert_eq!(parsed.version, "1.2.0");
        assert_eq!(parsed.asset.unwrap().sha256.as_deref(), Some(SHA_A));
        // Nothing here is the API.
        let asked = seen.lock().unwrap().clone();
        assert!(asked.iter().all(|p| !p.contains("api")), "{asked:?}");
    }

    #[test]
    fn a_release_for_another_system_sends_the_lookup_to_an_older_one() {
        let (base, _) = server(vec![
            redirect("/o/r/releases/latest", "/o/r/releases/tag/v1.3.0"),
            ok(
                "/o/r/releases/expanded_assets/v1.3.0",
                page(
                    "o/r",
                    "v1.3.0",
                    &[("app-1.3.0-macos-universal.dmg", Some(SHA_B))],
                ),
            ),
            ok(
                "/o/r/releases.atom",
                "<feed><link href=\"{base}/o/r/releases/tag/v1.3.0\"/>\
                 <link href=\"{base}/o/r/releases/tag/v1.2.0\"/></feed>"
                    .into(),
            ),
            ok(
                "/o/r/releases/expanded_assets/v1.2.0",
                page(
                    "o/r",
                    "v1.2.0",
                    &[("app-1.2.0-linux-x86_64.AppImage", Some(SHA_A))],
                ),
            ),
        ]);
        let body = list(&hosts(&base), "o/r", &[".appimage"]).unwrap();
        let list: Value = serde_json::from_slice(&body).unwrap();
        let tags: Vec<_> = list
            .as_array()
            .unwrap()
            .iter()
            .map(|r| r["tag_name"].as_str().unwrap())
            .collect();
        // The newest has no package for this system, the next does, and the lookup stops there.
        assert_eq!(tags, ["v1.3.0", "v1.2.0"]);
        // Only the release that will be chosen carries the notes.
        assert_eq!(list[0]["body"], "");
    }

    #[test]
    fn a_repository_without_releases_is_an_empty_list() {
        let (base, _) = server(vec![redirect(
            "/o/r/releases/latest",
            "{base}/o/r/releases",
        )]);
        assert_eq!(list(&hosts(&base), "o/r", &[".appimage"]).unwrap(), b"[]");
    }

    #[test]
    fn a_page_that_is_not_the_one_expected_is_an_error_not_an_empty_release() {
        let (base, _) = server(vec![
            redirect("/o/r/releases/latest", "{base}/o/r/releases/tag/v1.2.0"),
            ok(
                "/o/r/releases/expanded_assets/v1.2.0",
                "<html>Sign in</html>".into(),
            ),
        ]);
        assert_eq!(
            list(&hosts(&base), "o/r", &[".appimage"]),
            Err(Error::BadResponse)
        );
        // Nor is a missing page, or a throttled one.
        let (base, _) = server(vec![
            redirect("/o/r/releases/latest", "{base}/o/r/releases/tag/v1.2.0"),
            (
                "/o/r/releases/expanded_assets/v1.2.0".into(),
                429,
                Vec::new(),
                String::new(),
            ),
        ]);
        assert!(list(&hosts(&base), "o/r", &[".appimage"]).is_err());
        let (base, _) = server(vec![]);
        assert!(list(&hosts(&base), "o/r", &[".appimage"]).is_err());
    }
}
