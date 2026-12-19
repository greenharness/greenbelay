//! `greenbelay rulings [--json]`: where the ruling files are. Read only; no
//! file is opened, the record format (`greenspotter.ruling/1`) is
//! greenspotter's. Decided in decisions f220.

use std::ffi::OsString;
use std::io::Write;
use std::process::ExitCode;

use greenbelay_process::candidates_block::{list_rulings, rulings_dir};

const HELP: &str = concat!(
    "usage: ",
    greenbelay_guard::bin!(),
    " rulings [--json]\n\n  the existing ruling files, one path per line, sorted;\n  --json prints {\"schema\": 1, \"files\": [...]}\n"
);

pub fn run(args: &[OsString]) -> ExitCode {
    if args
        .iter()
        .take_while(|a| *a != "--")
        .any(|a| a == "--help" || a == "-h")
    {
        return match std::io::stdout().write_all(HELP.as_bytes()) {
            Err(e) if e.kind() != std::io::ErrorKind::BrokenPipe => {
                eprintln!(concat!(greenbelay_guard::bin!(), ": rulings: {}"), e);
                ExitCode::from(1)
            }
            _ => ExitCode::SUCCESS,
        };
    }
    let mut json = false;
    let mut options_ended = false;
    for arg in args {
        if !options_ended && arg == "--" {
            options_ended = true;
        } else if !options_ended && arg == "--json" {
            json = true;
        } else {
            eprintln!(
                concat!(greenbelay_guard::bin!(), ": rulings: unknown argument '{}'"),
                arg.to_string_lossy()
            );
            eprint!("{HELP}");
            return ExitCode::from(2);
        }
    }
    let files = match list_rulings() {
        Ok(files) => files,
        Err(e) => {
            match rulings_dir() {
                Ok(dir) => eprintln!(
                    concat!(greenbelay_guard::bin!(), ": rulings: cannot read {}: {}"),
                    dir.display(),
                    e
                ),
                Err(_) => eprintln!(concat!(greenbelay_guard::bin!(), ": rulings: {}"), e),
            }
            return ExitCode::from(1);
        }
    };
    let bytes: Vec<u8> = if json {
        let mut paths = Vec::new();
        for p in &files {
            match p.to_str() {
                Some(s) => paths.push(s),
                None => {
                    eprintln!(
                        concat!(
                            greenbelay_guard::bin!(),
                            ": rulings: --json cannot hold the non-UTF-8 file name {:?}"
                        ),
                        p
                    );
                    return ExitCode::from(1);
                }
            }
        }
        format!("{}\n", serde_json::json!({"schema": 1, "files": paths})).into_bytes()
    } else {
        let mut out = Vec::new();
        for p in &files {
            out.extend_from_slice(&path_bytes(p));
            out.push(b'\n');
        }
        out
    };
    // A closed pipe is the reader's business; any other write error is ours.
    match std::io::stdout().write_all(&bytes) {
        Err(e) if e.kind() != std::io::ErrorKind::BrokenPipe => {
            eprintln!(concat!(greenbelay_guard::bin!(), ": rulings: {}"), e);
            ExitCode::from(1)
        }
        _ => ExitCode::SUCCESS,
    }
}

/// The path as the operating system holds it: raw bytes on unix, where a name
/// need not be UTF-8; elsewhere the lossy text.
#[cfg(unix)]
fn path_bytes(p: &std::path::Path) -> Vec<u8> {
    use std::os::unix::ffi::OsStrExt;
    p.as_os_str().as_bytes().to_vec()
}

#[cfg(not(unix))]
fn path_bytes(p: &std::path::Path) -> Vec<u8> {
    p.display().to_string().into_bytes()
}
