use std::path::{MAIN_SEPARATOR, Path};
use std::time::SystemTime;

use humane_rust::{TimeOptions, distance_in_time, human_size};

use crate::listing::Entry;

pub fn age(entry: &Entry, now: SystemTime) -> String {
    let options = TimeOptions {
        when_nil: "an unknown time".to_string(),
        ..TimeOptions::default()
    };
    distance_in_time(entry.modified, now, &options)
}

pub fn format_listing(address: &str, entries: &[Entry], now: SystemTime) -> String {
    if entries.is_empty() {
        return format!("No files at {address}\n");
    }
    let rows: Vec<(&str, String, String)> = entries
        .iter()
        .map(|entry| (entry.name.as_str(), human_size(entry.size), age(entry, now)))
        .collect();
    let name_width = rows
        .iter()
        .map(|row| row.0.chars().count())
        .max()
        .unwrap_or(0);
    let size_width = rows
        .iter()
        .map(|row| row.1.chars().count())
        .max()
        .unwrap_or(0);
    let heading = format!("Available files at {address}\n");
    rows.iter().fold(heading, |listing, (name, size, age)| {
        listing + &format!("{name:<name_width$}  {size:>size_width$}  {age}\n")
    })
}

pub fn display_dir(dir: &Path, home: &Path) -> String {
    let shown = match dir.strip_prefix(home) {
        Ok(rest) if rest.as_os_str().is_empty() => "~".to_string(),
        Ok(rest) => format!("~{MAIN_SEPARATOR}{}", rest.display()),
        Err(_) => dir.display().to_string(),
    };
    if shown.ends_with(['/', MAIN_SEPARATOR]) {
        shown
    } else {
        format!("{shown}{MAIN_SEPARATOR}")
    }
}
