//! The only module that reads and writes files: the defaults on the first start, then every
//! config of the plugin's folder.

use std::collections::BTreeMap;
use std::fs;
use std::io::{self, Write as _};
use std::path::Path;

use serde::de::DeserializeOwned;

use crate::config::{self, Settings};

const CONFIG: &str = include_str!("../defaults/config.toml");
const FIRST_JOIN: &str = include_str!("../defaults/first-join.toml");
const DEFAULT_JOIN: &str = include_str!("../defaults/default.toml");
const DEMO: &str = include_str!("../defaults/demo.toml");

pub const MESSAGE_CONFIGS: &str = "message-configs";
pub const JOIN_QUIT_CONFIGS: &str = "join-quit-configs";

/// The largest config file read.
const LARGEST: u64 = 1024 * 1024;

fn write_new(path: &Path, text: &str) -> io::Result<()> {
    match fs::File::create_new(path) {
        Ok(mut file) => file.write_all(text.as_bytes()),
        Err(e) if e.kind() == io::ErrorKind::AlreadyExists => Ok(()),
        Err(e) => Err(e),
    }
}

/// Writes what is missing: the two main files, and an example into an empty config folder.
pub fn write_defaults(dir: &Path) -> io::Result<()> {
    fs::create_dir_all(dir)?;
    write_new(&dir.join("config.toml"), CONFIG)?;
    write_new(&dir.join("first-join.toml"), FIRST_JOIN)?;
    let folders = [
        (MESSAGE_CONFIGS, "demo.toml", DEMO),
        (JOIN_QUIT_CONFIGS, "default.toml", DEFAULT_JOIN),
    ];
    for (folder, name, text) in folders {
        let folder = dir.join(folder);
        fs::create_dir_all(&folder)?;
        if toml_files(&folder)?.is_empty() {
            write_new(&folder.join(name), text)?;
        }
    }
    Ok(())
}

/// The names (without `.toml`) of the config files of a folder.
fn toml_files(folder: &Path) -> io::Result<Vec<String>> {
    let mut names = Vec::new();
    for entry in fs::read_dir(folder)? {
        let path = entry?.path();
        if path.extension().is_some_and(|e| e == "toml") && path.is_file() {
            names.extend(path.file_stem().map(|s| s.to_string_lossy().into_owned()));
        }
    }
    names.sort();
    Ok(names)
}

fn read_text(path: &Path) -> Result<String, String> {
    let size = fs::metadata(path).map_err(|e| e.to_string())?.len();
    if size > LARGEST {
        return Err("larger than 1 MiB".to_owned());
    }
    fs::read_to_string(path).map_err(|e| e.to_string())
}

fn read<T: DeserializeOwned>(path: &Path) -> Result<T, String> {
    config::parse(&read_text(path)?)
}

/// The configs of a folder; a file that cannot be used is left out and reported.
fn read_folder<T: DeserializeOwned>(
    dir: &Path,
    folder: &str,
    problems: &mut Vec<String>,
) -> BTreeMap<String, T> {
    let mut out = BTreeMap::new();
    let path = dir.join(folder);
    let names = match toml_files(&path) {
        Ok(names) => names,
        Err(e) => {
            problems.push(format!("{folder}: {e}"));
            return out;
        }
    };
    for name in names {
        if !config::usable_name(&name) {
            problems.push(format!(
                "{folder}/{name}.toml: the name may have only a-z, 0-9, _ and - (at most 40)"
            ));
            continue;
        }
        match read::<T>(&path.join(format!("{name}.toml"))) {
            Ok(file) => {
                out.insert(name, file);
            }
            Err(e) => problems.push(format!("{folder}/{name}.toml: {e}")),
        }
    }
    out
}

/// Every setting, with what could not be used. Fails only without a usable `config.toml`.
pub fn load(dir: &Path) -> Result<(Settings, Vec<String>), String> {
    write_defaults(dir).map_err(|e| format!("cannot write the default files: {e}"))?;
    let mut problems = Vec::new();
    let main = read(&dir.join("config.toml")).map_err(|e| format!("config.toml: {e}"))?;
    let messages = read_folder(dir, MESSAGE_CONFIGS, &mut problems);
    let before = problems.len();
    let first_join = read(&dir.join("first-join.toml")).unwrap_or_else(|e| {
        problems.push(format!("first-join.toml: {e}"));
        Default::default()
    });
    let joins = read_folder(dir, JOIN_QUIT_CONFIGS, &mut problems);
    let broken = problems.len() > before;
    let settings = Settings {
        main,
        first_join,
        messages,
        joins,
        broken,
    };
    Ok((settings, problems))
}

/// A language file: keys and their patterns.
fn language(path: &Path) -> Result<String, String> {
    let text = read_text(path)?;
    match serde_json::from_str::<BTreeMap<String, String>>(&text) {
        Ok(_) => Ok(text),
        Err(e) => Err(e.to_string()),
    }
}

/// The operator's language files (`lang/<locale>.json`) with their text.
pub fn own_texts(dir: &Path) -> Vec<(String, Result<String, String>)> {
    let Ok(entries) = fs::read_dir(dir.join("lang")) else {
        return Vec::new();
    };
    entries
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|e| e == "json"))
        .filter_map(|p| {
            let locale = p.file_stem()?.to_str()?.to_owned();
            Some((locale, language(&p)))
        })
        .collect()
}

#[cfg(test)]
mod tests;
