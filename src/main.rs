// SPDX-License-Identifier: GPL-3.0-or-later
//! CLI for the SigmaOS `dirname` port — faithful to GNU coreutils
//! dirname: getopt_long permutation, -z/--zero, GNU diagnostics.
#![forbid(unsafe_code)]

use sigmaos_dirname::dirname;
use std::env;
use std::ffi::OsString;
use std::io::Write;
use std::os::unix::ffi::OsStrExt;
use std::process::ExitCode;

fn prog() -> Vec<u8> {
    env::args_os()
        .next()
        .map(|s| s.as_bytes().to_vec())
        .unwrap_or_else(|| b"dirname".to_vec())
}

fn usage_full(p: &[u8]) -> Vec<u8> {
    let mut v = Vec::new();
    v.extend_from_slice(b"Usage: ");
    v.extend_from_slice(p);
    v.extend_from_slice(
        b" [OPTION] NAME...\nOutput each NAME with its last non-slash component and trailing slashes\nremoved; if NAME contains no /'s, output '.' (meaning the current directory).\n\n  -z, --zero     end each output line with NUL, not newline\n      --help        display this help and exit\n      --version     output version information and exit\n\nExamples:\n  ",
    );
    v.extend_from_slice(p);
    v.extend_from_slice(b" /usr/bin/          -> \"/usr\"\n  ");
    v.extend_from_slice(p);
    v.extend_from_slice(b" dir1/str dir2/str  -> \"dir1\" followed by \"dir2\"\n  ");
    v.extend_from_slice(p);
    v.extend_from_slice(b" stdio.h            -> \".\"\n\n");
    v.extend_from_slice(b"GNU coreutils online help: <https://www.gnu.org/software/coreutils/>\n");
    if !lc_messages_is_en() {
        v.extend_from_slice(TRANSLATION_BUGS_LINE);
    }
    v.extend_from_slice(
        b"Full documentation <https://www.gnu.org/software/coreutils/dirname>\nor available locally via: info '(coreutils) dirname invocation'\n",
    );
    v
}

fn version() -> &'static str {
    "dirname (GNU coreutils) 9.4\n\
Copyright (C) 2023 Free Software Foundation, Inc.\n\
License GPLv3+: GNU GPL version 3 or later <https://gnu.org/licenses/gpl.html>.\n\
This is free software: you are free to change and redistribute it.\n\
There is NO WARRANTY, to the extent permitted by law.\n\
\n\
Written by David MacKenzie and Jim Meyering.\n"
}

fn try_help(p: &[u8]) -> Vec<u8> {
    let mut v = Vec::new();
    v.extend_from_slice(p);
    v.extend_from_slice(b" --help' for more information.\n");
    // "Try 'PROG --help' ..." needs the leading "Try '" too
    let mut out = Vec::new();
    out.extend_from_slice(b"Try '");
    out.append(&mut v);
    out
}

fn fail_bytes(p: &[u8], msg: &[u8]) -> ExitCode {
    let mut err = std::io::stderr().lock();
    let _ = err.write_all(p);
    let _ = err.write_all(b": ");
    let _ = err.write_all(msg);
    let _ = err.write_all(b"\n");
    let _ = err.write_all(&try_help(p));
    ExitCode::from(1)
}

fn fail_str(p: &[u8], msg: &str) -> ExitCode {
    fail_bytes(p, msg.as_bytes())
}

enum LongOpt {
    Zero,
    Help,
    Version,
}

const LONGOPTS: [(&str, LongOpt); 3] = [
    ("zero", LongOpt::Zero),
    ("help", LongOpt::Help),
    ("version", LongOpt::Version),
];

/// Resolve a long option name (possibly an abbreviation) the way
/// getopt_long does. `raw` is the full text after "--" (including any
/// '=value') for diagnostics.
fn resolve_long(name: &[u8], has_eq: bool, raw: &[u8]) -> Result<LongOpt, Vec<u8>> {
    if name.is_empty() {
        if has_eq {
            // "--=x": glibc reports ambiguous with all candidates.
            let mut m = Vec::new();
            m.extend_from_slice(b"option '--");
            m.extend_from_slice(raw);
            m.extend_from_slice(b"' is ambiguous; possibilities: ");
            for (i, (o, _)) in LONGOPTS.iter().enumerate() {
                if i > 0 {
                    m.push(b' ');
                }
                m.extend_from_slice(b"'--");
                m.extend_from_slice(o.as_bytes());
                m.push(b'\'');
            }
            return Err(m);
        }
        // "--" handled by caller; unreachable otherwise.
        return Err(Vec::new());
    }
    let mut matches: Vec<&(&str, LongOpt)> = LONGOPTS
        .iter()
        .filter(|(o, _)| o.as_bytes().starts_with(name))
        .collect();
    if matches.is_empty() {
        let mut m = Vec::new();
        m.extend_from_slice(b"unrecognized option '--");
        m.extend_from_slice(raw);
        m.push(b'\'');
        return Err(m);
    }
    // Exact match wins over prefix ambiguity.
    let chosen = if let Some(exact) = matches.iter().find(|(o, _)| o.as_bytes() == name) {
        *exact
    } else if matches.len() > 1 {
        let mut m = Vec::new();
        m.extend_from_slice(b"option '--");
        m.extend_from_slice(raw);
        m.extend_from_slice(b"' is ambiguous; possibilities: ");
        for (i, (o, _)) in matches.iter().enumerate() {
            if i > 0 {
                m.push(b' ');
            }
            m.extend_from_slice(b"'--");
            m.extend_from_slice(o.as_bytes());
            m.push(b'\'');
        }
        return Err(m);
    } else {
        matches.remove(0)
    };
    if has_eq {
        let mut m = Vec::new();
        m.extend_from_slice(b"option '--");
        m.extend_from_slice(chosen.0.as_bytes());
        m.extend_from_slice(b"' doesn't allow an argument");
        return Err(m);
    }
    Ok(match chosen.1 {
        LongOpt::Zero => LongOpt::Zero,
        LongOpt::Help => LongOpt::Help,
        LongOpt::Version => LongOpt::Version,
    })
}

const TRANSLATION_BUGS_LINE: &[u8] =
    b"Report any translation bugs to <https://translationproject.org/team/>\n";

/// Whether the resolved LC_MESSAGES locale name starts with "en_", which
/// suppresses the translation-bugs line in GNU --help output
/// (coreutils emit_ancillary_info). LC_ALL > LC_MESSAGES > LANG; an
/// "en_*" locale that is not installed resolves to "C" instead.
fn lc_messages_is_en() -> bool {
    let candidate = ["LC_ALL", "LC_MESSAGES", "LANG"]
        .iter()
        .filter_map(std::env::var_os)
        .find(|v| !v.is_empty())
        .map(|v| v.to_string_lossy().into_owned())
        .unwrap_or_else(|| "C".to_string());
    candidate.starts_with("en_") && locale_installed(&candidate)
}

fn locale_installed(name: &str) -> bool {
    use std::sync::OnceLock;
    static LIST: OnceLock<Vec<String>> = OnceLock::new();
    let list = LIST.get_or_init(|| {
        std::process::Command::new("locale")
            .arg("-a")
            .output()
            .map(|o| {
                String::from_utf8_lossy(&o.stdout)
                    .lines()
                    .map(str::to_owned)
                    .collect()
            })
            .unwrap_or_default()
    });
    let want = split_locale(name);
    list.iter()
        .map(|e| split_locale(e.trim()))
        .any(|(l, c)| l == want.0 && c == want.1)
}

fn split_locale(name: &str) -> (String, String) {
    match name.split_once('.') {
        Some((l, c)) => (l.to_string(), normalize_codeset(c)),
        None => (name.to_string(), String::new()),
    }
}

fn normalize_codeset(codeset: &str) -> String {
    codeset
        .chars()
        .filter(|ch| ch.is_ascii_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

fn main() -> ExitCode {
    let p = prog();
    let args: Vec<OsString> = env::args_os().skip(1).collect();
    let args: Vec<Vec<u8>> = args.iter().map(|a| a.as_bytes().to_vec()).collect();

    let mut use_nuls = false;
    let mut operands: Vec<&[u8]> = Vec::new();
    let mut end_opts = false;

    // getopt_long default ordering: options are permuted — they may
    // appear after operands and are still processed in order.
    for a in &args {
        if end_opts || a.len() < 2 || a[0] != b'-' {
            operands.push(a);
            continue;
        }
        if a == b"--" {
            end_opts = true;
            continue;
        }
        if a[1] == b'-' {
            let rest = &a[2..];
            let eqpos = rest.iter().position(|&b| b == b'=');
            let (name, raw) = match eqpos {
                Some(pos) => (&rest[..pos], rest),
                None => (rest, rest),
            };
            match resolve_long(name, eqpos.is_some(), raw) {
                Ok(LongOpt::Zero) => use_nuls = true,
                Ok(LongOpt::Help) => {
                    let mut out = std::io::stdout().lock();
                    let _ = out.write_all(&usage_full(&p));
                    return ExitCode::SUCCESS;
                }
                Ok(LongOpt::Version) => {
                    print!("{}", version());
                    return ExitCode::SUCCESS;
                }
                Err(m) if m.is_empty() => {}
                Err(m) => return fail_bytes(&p, &m),
            }
            continue;
        }
        // short-option cluster, optstring "z"
        let mut bad: Option<u8> = None;
        for &c in &a[1..] {
            match c {
                b'z' => use_nuls = true,
                _ => {
                    bad = Some(c);
                    break;
                }
            }
        }
        if let Some(c) = bad {
            let mut m = Vec::new();
            m.extend_from_slice(b"invalid option -- '");
            m.push(c);
            m.push(b'\'');
            return fail_bytes(&p, &m);
        }
    }

    if operands.is_empty() {
        return fail_str(&p, "missing operand");
    }

    let mut out = std::io::stdout().lock();
    let term = if use_nuls { b'\0' } else { b'\n' };
    for name in operands {
        let _ = out.write_all(&dirname(name));
        let _ = out.write_all(&[term]);
    }
    ExitCode::SUCCESS
}
