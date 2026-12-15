// SPDX-License-Identifier: GPL-3.0-or-later
//! Integration tests for the SigmaOS `dirname` port.

use pretty_assertions::assert_eq;
use sigmaos_dirname::{dir_len, dirname};
use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::process::CommandExt;
use std::process::{Command, Output};

fn our_dirname(args: &[&[u8]]) -> Output {
    let mut c = Command::new(env!("CARGO_BIN_EXE_dirname"));
    c.arg0("dirname");
    for a in args {
        c.arg(OsStr::from_bytes(a));
    }
    c.output().unwrap()
}

fn gnu_dirname(args: &[&[u8]]) -> Output {
    let mut c = Command::new("dirname");
    c.arg0("dirname");
    for a in args {
        c.arg(OsStr::from_bytes(a));
    }
    c.output().unwrap()
}

fn dn(s: &str) -> Vec<u8> {
    dirname(s.as_bytes())
}

#[test]
fn simple_path() {
    assert_eq!(dn("/usr/bin/cat"), b"/usr/bin");
    assert_eq!(dn("foo/bar"), b"foo");
}

#[test]
fn no_slash_is_dot() {
    assert_eq!(dn("cat"), b".");
    assert_eq!(dn(""), b".");
}

#[test]
fn root_is_root() {
    assert_eq!(dn("/"), b"/");
    assert_eq!(dn("//"), b"/");
    assert_eq!(dn("///"), b"/");
}

#[test]
fn trailing_slashes_ignored() {
    assert_eq!(dn("foo/bar/"), b"foo");
    assert_eq!(dn("/a/b//"), b"/a");
    assert_eq!(dn("a/"), b".");
    assert_eq!(dn("a//"), b".");
}

#[test]
fn consecutive_separators() {
    assert_eq!(dn("a//b"), b"a");
    assert_eq!(dn("a///b///"), b"a");
    assert_eq!(dn("//a/b"), b"//a");
    assert_eq!(dn("//a"), b"/");
}

#[test]
fn deep_path() {
    assert_eq!(dn("/a/b/c/d"), b"/a/b/c");
}

#[test]
fn relative_single_component_with_slash() {
    assert_eq!(dn("./foo"), b".");
    assert_eq!(dn("../foo"), b"..");
}

#[test]
fn dir_len_edges() {
    assert_eq!(dir_len(b""), 0);
    assert_eq!(dir_len(b"/"), 1);
    assert_eq!(dir_len(b"a"), 0);
    assert_eq!(dir_len(b"a/b"), 1);
}

#[test]
fn non_utf8_names() {
    assert_eq!(dirname(b"a/\xff\xfe"), b"a");
    assert_eq!(dirname(b"\xff"), b".");
}

#[test]
fn gnu_parity_operands() {
    for args in [
        &[b"a/b/c".as_slice()][..],
        &[b"/".as_slice(), b"a/b/".as_slice(), b"".as_slice()][..],
        &[b"//a/b".as_slice(), b"x".as_slice()][..],
        &[b"-z".as_slice(), b"a/b".as_slice(), b"c".as_slice()][..],
        &[b"--".as_slice(), b"-x".as_slice()][..],
        &[b"a".as_slice(), b"-z".as_slice(), b"b/c".as_slice()][..],
    ] {
        let ours = our_dirname(args);
        let gnu = gnu_dirname(args);
        assert_eq!(ours.status.code(), gnu.status.code(), "rc for {args:?}");
        assert_eq!(ours.stdout, gnu.stdout, "stdout for {args:?}");
        assert_eq!(ours.stderr, gnu.stderr, "stderr for {args:?}");
    }
}

#[test]
fn gnu_parity_diagnostics() {
    for args in [
        &[b"-x".as_slice()][..],
        &[b"--bogus".as_slice()][..],
        &[b"--zero=x".as_slice()][..],
        &[b"--=x".as_slice()][..],
        &[b"---".as_slice()][..],
        &[][..],
    ] {
        let ours = our_dirname(args);
        let gnu = gnu_dirname(args);
        assert_eq!(ours.status.code(), gnu.status.code(), "rc for {args:?}");
        assert_eq!(ours.stderr, gnu.stderr, "stderr for {args:?}");
    }
}

#[test]
fn help_and_version_parity() {
    for opt in [&b"--help"[..], &b"--version"[..], &b"-h"[..]] {
        let ours = our_dirname(&[opt]);
        let gnu = gnu_dirname(&[opt]);
        assert_eq!(ours.status.code(), gnu.status.code());
        assert_eq!(ours.stdout, gnu.stdout, "stdout for {opt:?}");
    }
}
