use std::time::SystemTime;

use humane_rust::{TimeOptions, distance_in_time, human_size};

use crate::listing::Entry;

pub fn format_listing(address: &str, entries: &[Entry], now: SystemTime) -> String {
    if entries.is_empty() {
        return format!("No files at {address}\n");
    }
    let rows: Vec<(&str, String, String)> = entries
        .iter()
        .map(|entry| {
            let age = distance_in_time(entry.modified, now, &TimeOptions::default());
            (entry.name.as_str(), human_size(entry.size), age)
        })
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
    let heading = format!("Available Files at {address}\n");
    rows.iter().fold(heading, |listing, (name, size, age)| {
        listing + &format!("{name:<name_width$}  {size:>size_width$}  {age}\n")
    })
}

pub fn display_dir(dir: &std::path::Path, home: &std::path::Path) -> String {
    let shown = match dir.strip_prefix(home) {
        Ok(rest) if rest.as_os_str().is_empty() => "~".to_string(),
        Ok(rest) => format!("~/{}", rest.display()),
        Err(_) => dir.display().to_string(),
    };
    if shown.ends_with('/') {
        shown
    } else {
        format!("{shown}/")
    }
}
