#[test]
fn append_line_creates_parent_and_appends() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("nested").join("zest.log");

    zest::logging::append_line(&path, "first").unwrap();
    zest::logging::append_line(&path, "second").unwrap();

    let contents = std::fs::read_to_string(&path).unwrap();
    assert_eq!(contents, "first\nsecond\n");
}
