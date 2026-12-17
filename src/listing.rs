use std::time::SystemTime;

use quick_xml::Reader;
use quick_xml::escape::unescape;
use quick_xml::events::Event;

use crate::address::percent_decode;

#[derive(Debug, PartialEq, Clone)]
pub struct Entry {
    pub name: String,
    pub size: u64,
    pub modified: Option<SystemTime>,
}

impl Entry {
    pub fn is_scan(&self) -> bool {
        is_scan(&self.name)
    }
}

pub fn is_scan(name: &str) -> bool {
    match name.strip_suffix(".pdf") {
        Some(stem) => stem.len() == 10 && stem.bytes().all(|b| b.is_ascii_digit()),
        None => false,
    }
}

#[derive(Default)]
struct Response {
    href: String,
    size: u64,
    modified: Option<SystemTime>,
    collection: bool,
}

pub fn parse_listing(xml: &str) -> Result<Vec<Entry>, String> {
    let mut reader = Reader::from_str(xml);
    let mut entries = Vec::new();
    let mut response = Response::default();
    let mut text = String::new();
    let mut multistatus = false;
    loop {
        match reader.read_event() {
            Err(_) => return Err("unreadable listing".to_string()),
            Ok(Event::Eof) => break,
            Ok(Event::Start(element)) => {
                multistatus |= element.local_name().as_ref() == "multistatus";
                text.clear();
            }
            Ok(Event::Empty(element)) if element.local_name().as_ref() == "collection" => {
                response.collection = true;
            }
            Ok(Event::Text(raw)) => text.push_str(&raw.into_inner()),
            Ok(Event::GeneralRef(name)) => text.push_str(&format!("&{};", name.into_inner())),
            Ok(Event::End(element)) => {
                let value = unescape(&text)
                    .map_err(|e| e.to_string())?
                    .trim()
                    .to_string();
                match element.local_name().as_ref() {
                    "href" => response.href = value,
                    "getcontentlength" => response.size = value.parse().unwrap_or(0),
                    "getlastmodified" => response.modified = httpdate::parse_http_date(&value).ok(),
                    "collection" => response.collection = true,
                    "response" => {
                        let done = std::mem::take(&mut response);
                        if !done.collection {
                            entries.push(Entry {
                                name: file_name(&done.href),
                                size: done.size,
                                modified: done.modified,
                            });
                        }
                    }
                    _ => {}
                }
                text.clear();
            }
            Ok(_) => {}
        }
    }
    if !multistatus {
        return Err("unreadable listing".to_string());
    }
    entries.sort_by_key(|entry| std::cmp::Reverse(entry.modified));
    Ok(entries)
}

fn file_name(href: &str) -> String {
    let path = href.split('?').next().unwrap_or(href);
    percent_decode(path.rsplit('/').next().unwrap_or(path))
}
