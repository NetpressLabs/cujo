use std::fs;
use std::io;
use std::path::Path;
use std::time::Duration;

use ureq::Agent;
use ureq::http::Request;

use crate::address::{base_url, file_url};
use crate::listing::{Entry, parse_listing};

pub struct Server {
    address: String,
    base: String,
    agent: Agent,
}

pub enum Download {
    Saved,
    AlreadyThere,
}

impl Server {
    pub fn new(address: &str) -> Self {
        let agent = Agent::config_builder()
            .allow_non_standard_methods(true)
            .timeout_connect(Some(Duration::from_secs(5)))
            .build()
            .into();
        Server {
            address: address.to_string(),
            base: base_url(address),
            agent,
        }
    }

    pub fn list(&self) -> Result<Vec<Entry>, String> {
        let request = Request::builder()
            .method("PROPFIND")
            .uri(&self.base)
            .header("Depth", "1")
            .body(())
            .map_err(|e| e.to_string())?;
        let mut response = self.agent.run(request).map_err(|e| self.failed(e))?;
        let xml = response
            .body_mut()
            .read_to_string()
            .map_err(|e| self.failed(e))?;
        parse_listing(&xml)
    }

    pub fn download(&self, entry: &Entry, dir: &Path) -> Result<Download, String> {
        let path = dir.join(&entry.name);
        if fs::metadata(&path).is_ok_and(|meta| meta.len() == entry.size) {
            return Ok(Download::AlreadyThere);
        }
        let partial = dir.join(format!(".{}.part", entry.name));
        let result = self.save(entry, &partial);
        match result {
            Ok(()) => fs::rename(&partial, &path).map_err(|e| e.to_string())?,
            Err(_) => {
                let _ = fs::remove_file(&partial);
            }
        }
        result.map(|()| Download::Saved)
    }

    fn save(&self, entry: &Entry, partial: &Path) -> Result<(), String> {
        let url = file_url(&self.base, &entry.name);
        let mut response = self.agent.get(&url).call().map_err(|e| self.failed(e))?;
        let mut file = fs::File::create(partial).map_err(|e| e.to_string())?;
        let written = io::copy(&mut response.body_mut().as_reader(), &mut file)
            .map_err(|e| format!("download of {} stopped: {e}", entry.name))?;
        if written != entry.size {
            return Err(format!(
                "download of {} was {written} bytes, not {}",
                entry.name, entry.size
            ));
        }
        file.sync_all().map_err(|e| e.to_string())
    }

    pub fn delete(&self, name: &str) -> Result<(), String> {
        let url = file_url(&self.base, name);
        self.agent.delete(&url).call().map_err(|e| self.failed(e))?;
        Ok(())
    }

    fn failed(&self, error: ureq::Error) -> String {
        match error {
            ureq::Error::StatusCode(code) => format!("{} answered {code}", self.address),
            other => format!("couldn't reach {}: {other}", self.address),
        }
    }
}
