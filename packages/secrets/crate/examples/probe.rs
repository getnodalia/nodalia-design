// SPDX-License-Identifier: MIT
//! A stand-in app for the CI job that checks the claim in the crate documentation: one build
//! saves a secret and a different build (another hash, another path, as after an update)
//! reads it without a prompt.
//!
//! `probe get|set|delete|set-legacy SERVICE ACCOUNT [SECRET]`. `set-legacy` saves the way
//! `keyring` does, with the default access list, as the control for the experiment.

use std::process::ExitCode;

/// Differs between the two builds the job makes, so their code hashes differ.
const BUILD: &str = match option_env!("PROBE_BUILD") {
    Some(b) => b,
    None => "dev",
};

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [cmd, service, account, rest @ ..] = args.as_slice() else {
        eprintln!("usage: probe get|set|delete|set-legacy SERVICE ACCOUNT [SECRET]");
        return ExitCode::from(2);
    };
    eprintln!("probe build {BUILD}");
    let result = match (cmd.as_str(), rest.first()) {
        ("get", None) => nodalia_secrets::get(service, account).map(|s| match s {
            Some(s) => println!("{s}"),
            None => println!("(none)"),
        }),
        ("set", Some(secret)) => nodalia_secrets::set(service, account, secret),
        ("delete", None) => nodalia_secrets::delete(service, account),
        #[cfg(target_os = "macos")]
        ("set-legacy", Some(secret)) => {
            security_framework::passwords::set_generic_password(service, account, secret.as_bytes())
                .map_err(|e| e.to_string())
                .map_err(|e| {
                    eprintln!("{e}");
                    nodalia_secrets::Error::unsupported()
                })
        }
        _ => {
            eprintln!("bad arguments");
            return ExitCode::from(2);
        }
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}
