use crate::*;

pub(crate) fn load_keymap() -> std::collections::HashMap<char, String> {
    let mut map = std::collections::HashMap::new();
    let cfg = read_config();
    for key in ["remap", "bind"] {
        if let Some(s) = cfg.get(key) {
            for pair in s.split(',') {
                let parts: Vec<&str> = pair.trim().split(':').collect();
                if parts.len() == 2 && !parts[0].is_empty() && !parts[1].is_empty() {
                    if let Some(from) = parts[0].chars().next() {
                        map.insert(from, parts[1].to_string());
                    }
                }
            }
        }
    }
    map
}

pub(crate) fn action_to_code(action: &str) -> Option<KeyCode> {
    let key = match action.to_lowercase().as_str() {
        "search" => '/',
        "tags" => 't',
        "graph" => 'g',
        "tasks" => 'T',
        "recent" => 'o',
        "health" => 'u',
        "outline" => 'O',
        "daily" => 'd',
        "new" => 'n',
        "rename" => 'R',
        "trash" => 'X',
        "vaults" => 'G',
        "help" => '?',
        "back" => 'h',
        "forward" => 'l',
        "reload" => 'r',
        "edit" => 'e',
        "external" => 'E',
        "delete" => 'D',
        "sort" => 's',
        other => return other.chars().next().map(KeyCode::Char),
    };
    Some(KeyCode::Char(key))
}

pub(crate) fn config_path() -> Option<PathBuf> {
    let base = env::var_os("APPDATA")
        .map(PathBuf::from)
        .or_else(|| env::var_os("XDG_CONFIG_HOME").map(PathBuf::from))
        .or_else(|| env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))?;
    Some(base.join("shale").join("config.txt"))
}

pub(crate) fn read_config() -> std::collections::HashMap<String, String> {
    let mut map = std::collections::HashMap::new();
    if let Some(text) = config_path().and_then(|p| fs::read_to_string(p).ok()) {
        for line in text.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            if let Some((k, v)) = line.split_once('=') {
                map.insert(
                    k.trim().to_lowercase(),
                    v.trim().trim_matches('"').to_string(),
                );
            }
        }
    }
    map
}

pub(crate) fn write_config(map: &std::collections::HashMap<String, String>) -> io::Result<PathBuf> {
    let path = config_path()
        .ok_or_else(|| io::Error::new(io::ErrorKind::Other, "no config folder found"))?;
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let mut keys: Vec<&String> = map.keys().collect();
    keys.sort();
    let text: String = keys.iter().map(|k| format!("{k} = {}\n", map[*k])).collect();
    fs::write(&path, text)?;
    Ok(path)
} 

#[allow(dead_code)]
pub(crate) fn self_pane_note<'a>(notes: &'a [Note], idx: Option<usize>) -> Option<&'a Note> {
    idx.and_then(|i| notes.get(i))
}

