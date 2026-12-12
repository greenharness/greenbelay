//! `greenbelay rulings [--json]`: where the ruling files are. Read only; no
//! file is opened, the record format (`greenspotter.ruling/1`) is
//! greenspotter's. Decided in decisions f220.

use std::ffi::OsString;
use std::io::Write;
use std::process::ExitCode;

use greenbelay_process::candidates_block::list_rulings;

const HELP: &str = concat!(
    "usage: ",
    greenbelay_guard::bin!(),
    " rulings [--json]\n\n  the existing ruling files, one path per line, sorted;\n  --json prints {\"schema\": 1, \"files\": [...]}\n"
);

pub fn run(args: &[OsString]) -> ExitCode {
    if args.iter().any(|a| a == "--help" || a == "-h") {
        let _ = std::io::stdout().write_all(HELP.as_bytes()); // a closed stdout leaves the exit status as the answer
        return ExitCode::SUCCESS;
    }
    let mut json = false;
    for arg in args {
        if arg == "--json" {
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
            eprintln!(concat!(greenbelay_guard::bin!(), ": rulings: {}"), e);
            return ExitCode::from(1);
        }
    };
    let text = if json {
        let paths: Vec<String> = files
            .iter()
            .map(|p| p.to_string_lossy().into_owned())
            .collect();
        format!("{}\n", serde_json::json!({"schema": 1, "files": paths}))
    } else {
        files
            .iter()
            .map(|p| format!("{}\n", p.display()))
            .collect::<String>()
    };
    // A closed pipe is the reader's business, not a failure.
    let _ = std::io::stdout().write_all(text.as_bytes());
    ExitCode::SUCCESS
}
