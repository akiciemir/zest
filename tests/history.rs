#[test]
fn records_search_newest_first_dedup_max5() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("history.json");
    let mut history = Vec::new();
    for q in ["one", "two", "three", "four", "five", "six", "one"] {
        history = zest::history::record_search(&path, q).unwrap();
    }
    assert_eq!(history, vec!["one", "six", "five", "four", "three"]);
    assert_eq!(zest::history::load_history(&path).len(), 5);
}

#[test]
fn ignores_empty_and_invalid_history() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("history.json");
    assert!(
        zest::history::record_search(&path, "   ")
            .unwrap()
            .is_empty()
    );
    std::fs::write(&path, "not json").unwrap();
    assert!(zest::history::load_history(&path).is_empty());
}

#[test]
fn normalizes_existing_history_to5() {
    let history = vec!["1", "2", "3", "4", "5", "6", "", "2"]
        .into_iter()
        .map(String::from)
        .collect();
    assert_eq!(
        zest::history::normalize_history(history),
        vec!["1", "2", "3", "4", "5"]
    );
}

#[test]
fn save_history_writes_normalized_max5() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("history.json");
    let history = vec![
        "one", "two", "three", "four", "five", "six", "seven", // 7 entries
        "ONE",   // case-insensitive duplicate
        " two ", // trimmed duplicate
        "   ",   // blank
        "",      // empty
    ]
    .into_iter()
    .map(String::from)
    .collect::<Vec<_>>();
    zest::history::save_history(&path, &history).unwrap();
    let saved: Vec<String> =
        serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    assert_eq!(saved, vec!["one", "two", "three", "four", "five"]);
}

#[test]
fn empty_query_shows_last5_and_nonempty_filters() {
    let history = vec![
        "Calculator".to_string(),
        "Code".to_string(),
        "Terminal".to_string(),
    ];
    assert_eq!(zest::history::visible_history(&history, "").len(), 3);
    assert_eq!(zest::history::visible_history(&history, "code").len(), 1);
}
