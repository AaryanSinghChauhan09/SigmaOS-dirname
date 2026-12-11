// SPDX-License-Identifier: GPL-3.0-or-later
//! dirname — thin CLI entry point.
#![forbid(unsafe_code)]

use sigmaos_dirname::dirname;
use std::env;
use std::process::ExitCode;

const HELP: &str = "Usage: dirname NAME...\n\nPrint NAME with the last component removed; if NAME contains no /,\nprint '.'.  Trailing slashes are ignored.\n\n  --help        display this help and exit\n  --version     output version information and exit\n";

const VERSION: &str = "dirname (SigmaOS) 0.1.0\nLicense GPLv3+: GNU GPL version 3 or later.\nThis is free software: you are free to change and redistribute it.\nThere is NO WARRANTY, to the extent permitted by law.\n";

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let mut names: Vec<&str> = Vec::new();

    for a in &args {
        match a.as_str() {
            "--help" | "-h" => {
                print!("{HELP}");
                return ExitCode::SUCCESS;
            }
            "--version" | "-v" => {
                print!("{VERSION}");
                return ExitCode::SUCCESS;
            }
            _ if a.starts_with('-') && a.len() > 1 && names.is_empty() => {
                eprintln!("dirname: invalid option -- '{}'", &a[1..2]);
                eprintln!("Try 'dirname --help' for more information.");
                return ExitCode::from(1);
            }
            _ => names.push(a.as_str()),
        }
    }

    if names.is_empty() {
        eprintln!("dirname: missing operand");
        eprintln!("Try 'dirname --help' for more information.");
        return ExitCode::from(1);
    }
    for n in names {
        println!("{}", dirname(n));
    }
    ExitCode::SUCCESS
}
