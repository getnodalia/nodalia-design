// SPDX-License-Identifier: MIT
//! The macOS side: every item is made and read through `/usr/bin/security`. See the crate
//! documentation for why.

use std::io::Write;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use security_framework::passwords as legacy;

use crate::text::{add_line, check_name, check_secret, item_service, scrub};
use crate::{Error, Result};

const SECURITY: &str = "/usr/bin/security";
/// `errSecItemNotFound` as `security` exits with it.
const NOT_FOUND: i32 = 44;
/// `security` never needs a person for what this crate asks it to do. If it waits this long
/// something is wrong (a locked Keychain with nobody to unlock it), and an error is better
/// than a frozen window.
const TIMEOUT: Duration = Duration::from_secs(30);
/// `errSecItemNotFound` as the Security framework reports it.
const LEGACY_NOT_FOUND: i32 = -25300;

struct Out {
    code: Option<i32>,
    stdout: String,
    stderr: String,
}

fn run(args: &[&str], stdin: Option<&str>) -> Result<Out> {
    let mut child = Command::new(SECURITY)
        .args(args)
        .stdin(if stdin.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| Error::new(format!("could not start the Keychain helper: {e}")))?;
    if let (Some(text), Some(mut pipe)) = (stdin, child.stdin.take()) {
        pipe.write_all(text.as_bytes())
            .map_err(|e| Error::new(format!("could not talk to the Keychain helper: {e}")))?;
    }
    let started = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) if started.elapsed() < TIMEOUT => {
                std::thread::sleep(Duration::from_millis(20))
            }
            Ok(None) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(Error::new(
                    "the Keychain helper did not answer (is the login Keychain locked?)",
                ));
            }
            Err(e) => return Err(Error::new(format!("the Keychain helper failed: {e}"))),
        }
    }
    let out = child
        .wait_with_output()
        .map_err(|e| Error::new(format!("the Keychain helper failed: {e}")))?;
    Ok(Out {
        code: out.status.code(),
        stdout: String::from_utf8_lossy(&out.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
    })
}

fn failed(what: &str, out: &Out, secret: Option<&str>) -> Error {
    let detail = scrub(&out.stderr, secret);
    match out.code {
        Some(code) => Error::new(format!("{what} (security exit {code}): {detail}")),
        None => Error::new(format!("{what}: the Keychain helper was stopped")),
    }
}

fn check(service: &str, account: &str) -> Result<()> {
    check_name("service", service).map_err(Error::new)?;
    check_name("account", account).map_err(Error::new)
}

/// The item this crate saved, if any.
fn read_new(service: &str, account: &str) -> Result<Option<String>> {
    let item = item_service(service);
    let out = run(
        &["find-generic-password", "-s", &item, "-a", account, "-w"],
        None,
    )?;
    match out.code {
        Some(0) => Ok(Some(out.stdout.trim_end_matches(['\n', '\r']).to_string())),
        Some(NOT_FOUND) => Ok(None),
        _ => Err(failed("could not read the saved secret", &out, None)),
    }
}

/// Whether an item made by an older build exists. Asks for the attributes only, which the
/// Keychain answers without a prompt.
fn legacy_exists(service: &str, account: &str) -> Result<bool> {
    let out = run(
        &["find-generic-password", "-s", service, "-a", account],
        None,
    )?;
    match out.code {
        Some(0) => Ok(true),
        Some(NOT_FOUND) => Ok(false),
        _ => Err(failed(
            "could not look for an older saved secret",
            &out,
            None,
        )),
    }
}

pub(crate) fn get(service: &str, account: &str) -> Result<Option<String>> {
    check(service, account)?;
    if let Some(secret) = read_new(service, account)? {
        return Ok(Some(secret));
    }
    if !legacy_exists(service, account)? {
        return Ok(None);
    }
    // The one place that can ask for the login password: the old item still names the build
    // that made it.
    let secret = match legacy::get_generic_password(service, account) {
        Ok(bytes) => String::from_utf8_lossy(&bytes).into_owned(),
        Err(e) if e.code() == LEGACY_NOT_FOUND => return Ok(None),
        Err(e) => {
            return Err(Error::new(format!(
                "could not read the older saved secret: {e}"
            )))
        }
    };
    // A secret the new store would refuse is returned as it is and left where it was.
    if check_secret(&secret).is_ok() {
        set(service, account, &secret)?;
        // Best effort: a refused delete leaves the old item behind, and the new one is read first.
        let _ = legacy::delete_generic_password(service, account);
    }
    Ok(Some(secret))
}

pub(crate) fn set(service: &str, account: &str, secret: &str) -> Result<()> {
    check(service, account)?;
    check_secret(secret).map_err(Error::new)?;
    // Updating an item in place (`-U`) asks the Keychain for a change of its access list and
    // waits for a person on a runner with nobody there; forgetting it and saving it again does not.
    forget_new(service, account)?;
    let out = run(&["-i"], Some(&add_line(service, account, secret)))?;
    // `security -i` can exit 0 after an error, so what was saved is read back.
    match read_new(service, account) {
        Ok(Some(saved)) if saved == secret => Ok(()),
        _ if out.code != Some(0) || !out.stderr.trim().is_empty() => {
            Err(failed("could not save the secret", &out, Some(secret)))
        }
        _ => Err(Error::new("the secret did not save")),
    }
}

/// Removes the item this crate saved; nothing there is not an error.
fn forget_new(service: &str, account: &str) -> Result<()> {
    let item = item_service(service);
    let out = run(
        &["delete-generic-password", "-s", &item, "-a", account],
        None,
    )?;
    match out.code {
        Some(0) | Some(NOT_FOUND) => Ok(()),
        _ => Err(failed("could not delete the saved secret", &out, None)),
    }
}

pub(crate) fn delete(service: &str, account: &str) -> Result<()> {
    check(service, account)?;
    forget_new(service, account)?;
    // An old item left behind would be migrated back by the next `get`.
    if legacy_exists(service, account)? {
        match legacy::delete_generic_password(service, account) {
            Ok(()) => {}
            Err(e) if e.code() == LEGACY_NOT_FOUND => {}
            Err(e) => {
                return Err(Error::new(format!(
                    "could not delete the older saved secret: {e}"
                )))
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A service of this run's own, so parallel runs and old leftovers never meet.
    fn names(tag: &str) -> (String, String) {
        (
            format!("dev.nodalia.secrets-test.{tag}.{}", std::process::id()),
            "acct".into(),
        )
    }

    #[test]
    fn saves_reads_overwrites_and_forgets() {
        let (s, a) = names("roundtrip");
        assert_eq!(get(&s, &a).unwrap(), None);
        set(&s, &a, "sk-first-123").unwrap();
        assert_eq!(get(&s, &a).unwrap().as_deref(), Some("sk-first-123"));
        set(&s, &a, "sk-second-456").unwrap();
        assert_eq!(get(&s, &a).unwrap().as_deref(), Some("sk-second-456"));
        delete(&s, &a).unwrap();
        assert_eq!(get(&s, &a).unwrap(), None);
        delete(&s, &a).unwrap();
    }

    #[test]
    fn an_item_of_an_older_build_is_migrated_once() {
        let (s, a) = names("legacy");
        legacy::set_generic_password(&s, &a, b"sk-old-789").unwrap();
        assert_eq!(get(&s, &a).unwrap().as_deref(), Some("sk-old-789"));
        // It now lives in the new item, readable through `security` alone.
        assert_eq!(read_new(&s, &a).unwrap().as_deref(), Some("sk-old-789"));
        delete(&s, &a).unwrap();
        assert_eq!(get(&s, &a).unwrap(), None);
    }

    #[test]
    fn bad_input_is_an_error_not_a_saved_surprise() {
        let (s, a) = names("bad");
        assert!(set(&s, &a, "").is_err());
        assert!(set(&s, &a, "clave-ñ").is_err());
        assert!(set("a\"b", &a, "k").is_err());
        assert_eq!(get(&s, &a).unwrap(), None);
    }
}
