use std::fs;
use std::path::PathBuf;

pub fn home() -> PathBuf {
    std::env::home_dir().unwrap_or_else(|| PathBuf::from("."))
}

fn server_file() -> PathBuf {
    home().join(".config").join("cujo").join("server")
}

pub fn saved_server() -> Option<String> {
    let saved = fs::read_to_string(server_file()).ok()?;
    let saved = saved.trim();
    (!saved.is_empty()).then(|| saved.to_string())
}

pub fn save_server(address: &str) -> Result<(), String> {
    let file = server_file();
    if let Some(dir) = file.parent() {
        fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    fs::write(&file, format!("{address}\n")).map_err(|e| e.to_string())
}
