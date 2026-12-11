use pretty_assertions::assert_eq;
use sigmaos_dirname::dirname;

#[test]
fn simple_path() {
    assert_eq!(dirname("/usr/bin/cat"), "/usr/bin");
    assert_eq!(dirname("foo/bar"), "foo");
}

#[test]
fn no_slash_is_dot() {
    assert_eq!(dirname("cat"), ".");
    assert_eq!(dirname(""), ".");
}

#[test]
fn root_is_root() {
    assert_eq!(dirname("/"), "/");
    assert_eq!(dirname("//"), "/");
    assert_eq!(dirname("///"), "/");
}

#[test]
fn trailing_slashes_ignored() {
    assert_eq!(dirname("foo/bar/"), "foo");
    assert_eq!(dirname("/a/b//"), "/a");
}

#[test]
fn consecutive_separators() {
    assert_eq!(dirname("a//b"), "a");
    assert_eq!(dirname("a///b///"), "a");
}

#[test]
fn deep_path() {
    assert_eq!(dirname("/a/b/c/d"), "/a/b/c");
}

#[test]
fn relative_single_component_with_slash() {
    assert_eq!(dirname("./foo"), ".");
    assert_eq!(dirname("../foo"), "..");
}
