use std::io;
use std::path::Path;

pub const MAX_HISTORY: usize = 5;

pub fn load_history(path: &Path) -> Vec<String> {
    let Ok(raw) = std::fs::read_to_string(path) else {
        return Vec::new();
    };
    serde_json::from_str::<Vec<String>>(&raw)
        .map(normalize_history)
        .unwrap_or_default()
}

pub fn save_history(path: &Path, history: &[String]) -> io::Result<()> {
    let json = serde_json::to_string(&normalize_history(history.to_vec()))
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(path, json)
}

pub fn record_search(path: &Path, query: &str) -> io::Result<Vec<String>> {
    let query = query.trim();
    let mut history = load_history(path);
    if !query.is_empty() {
        history.insert(0, query.to_string());
        history = normalize_history(history);
        save_history(path, &history)?;
    }
    Ok(history)
}

pub fn normalize_history(history: Vec<String>) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for item in history {
        let item = item.trim().to_string();
        if item.is_empty() {
            continue;
        }
        let key = item.to_lowercase();
        if out.iter().any(|existing| existing.to_lowercase() == key) {
            continue;
        }
        out.push(item);
        if out.len() >= MAX_HISTORY {
            break;
        }
    }
    out
}

pub fn visible_history<'a>(history: &'a [String], query: &str) -> Vec<&'a String> {
    let query = query.trim().to_lowercase();
    if query.is_empty() {
        return history.iter().take(MAX_HISTORY).collect();
    }
    history
        .iter()
        .filter(|h| h.to_lowercase().contains(&query))
        .collect()
}
