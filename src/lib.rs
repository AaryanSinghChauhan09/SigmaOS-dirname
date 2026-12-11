//! dirname — strip the last component of a pathname.
//!
//! Semantics follow POSIX/GNU dirname:
//! - Trailing slashes are ignored before removing the last component.
//! - If nothing remains, the result is "." (except all-slash input -> "/").
//! - Multiple consecutive slashes are treated as one separator.

#![forbid(unsafe_code)]

/// Compute dirname(NAME).
pub fn dirname(name: &str) -> String {
    let bytes = name.as_bytes();
    let mut end = bytes.len();
    // skip trailing slashes
    while end > 0 && bytes[end - 1] == b'/' {
        end -= 1;
    }
    // skip the last component
    while end > 0 && bytes[end - 1] != b'/' {
        end -= 1;
    }
    // skip separator run
    while end > 0 && bytes[end - 1] == b'/' {
        end -= 1;
    }
    if end == 0 {
        // No directory component remains.
        if name.starts_with('/') {
            "/".to_string()
        } else {
            ".".to_string()
        }
    } else {
        name[..end].to_string()
    }
}
