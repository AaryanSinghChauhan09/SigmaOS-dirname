// SPDX-License-Identifier: GPL-3.0-or-later
//! Faithful port of the dirname(1) core: gnulib `last_component` /
//! `dir_len` (POSIX flavour — FILE_SYSTEM_PREFIX_LEN is 0 and
//! DOUBLE_SLASH_IS_DISTINCT_ROOT is 0 on Linux) as used by GNU
//! coreutils dirname.
#![forbid(unsafe_code)]

/// Offset of the last component's first byte, mirroring gnulib
/// `last_component`: skip leading slashes, then the start of the last
/// non-empty component is the byte after the last slash-run.
fn last_component(file: &[u8]) -> usize {
    let mut base = 0;
    while base < file.len() && file[base] == b'/' {
        base += 1;
    }
    let mut last_was_slash = false;
    let mut p = base;
    while p < file.len() {
        if file[p] == b'/' {
            last_was_slash = true;
        } else if last_was_slash {
            base = p;
            last_was_slash = false;
        }
        p += 1;
    }
    base
}

/// Length of the dirname prefix of `file`, mirroring gnulib `dir_len`.
/// Returns 0 when the name has no directory component (caller prints ".").
pub fn dir_len(file: &[u8]) -> usize {
    // FILE_SYSTEM_PREFIX_LEN(file) == 0; on Linux
    // DOUBLE_SLASH_IS_DISTINCT_ROOT == 0, so a leading slash run counts
    // as a prefix of length 1.
    let prefix = usize::from(!file.is_empty() && file[0] == b'/');
    let mut length = last_component(file);
    while prefix < length && file[length - 1] == b'/' {
        length -= 1;
    }
    length
}

/// The bytes dirname prints for `file`: `file[..dir_len]` or `"."`.
pub fn dirname(file: &[u8]) -> Vec<u8> {
    let len = dir_len(file);
    if len == 0 {
        b".".to_vec()
    } else {
        file[..len].to_vec()
    }
}
