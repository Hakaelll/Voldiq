use super::{CacheLocation, Category};
use crate::{Error, agents};
use std::{
    ffi::OsString,
    io::{self, Read},
    path::{Path, PathBuf},
};

const MAX_ENV_BYTES: u64 = 65_536;

pub fn go_cache_locations(
    home: Option<&Path>,
    local: Option<&Path>,
    roaming: Option<&Path>,
    environment: impl Fn(&str) -> Option<OsString>,
) -> Vec<CacheLocation> {
    let nonempty = |key| environment(key).filter(|value| !value.is_empty());
    let user_directory = |key, fallback: Option<&Path>| {
        nonempty(key)
            .map(PathBuf::from)
            .or_else(|| fallback.map(Path::to_owned))
    };
    let file = match nonempty("GOENV") {
        Some(value) if value == "off" => Ok(None),
        Some(value) => read_settings(Path::new(&value)),
        None => user_directory("APPDATA", roaming)
            .ok_or(())
            .and_then(|root| read_settings(&root.join("go/env"))),
    };
    let configured = |key| -> Result<Option<OsString>, ()> {
        if let Some(value) = nonempty(key) {
            return Ok(Some(value));
        }
        Ok(file
            .as_ref()
            .map_err(|_| ())?
            .as_deref()
            .and_then(|text| setting(text, key))
            .map(OsString::from))
    };
    let modules = configured("GOMODCACHE")
        .ok()
        .and_then(|value| match value {
            Some(value) => Some(PathBuf::from(value)),
            None => match configured("GOPATH").ok()? {
                Some(paths) => std::env::split_paths(&paths)
                    .next()
                    .filter(|path| path.is_absolute())
                    .map(|path| path.join("pkg/mod")),
                None => user_directory("USERPROFILE", home).map(|root| root.join("go/pkg/mod")),
            },
        })
        .and_then(local_directory);
    let build_cache = configured("GOCACHE")
        .ok()
        .and_then(|value| match value {
            Some(value) => Some(PathBuf::from(value)),
            None => user_directory("LOCALAPPDATA", local).map(|root| root.join("go-build")),
        })
        .and_then(local_directory);
    if let (Some(modules), Some(cache)) = (&modules, &build_cache)
        && (modules.starts_with(cache) || cache.starts_with(modules))
    {
        return Vec::new();
    }
    [
        (modules, Category::Dependencies),
        (build_cache, Category::Cache),
    ]
    .into_iter()
    .filter_map(|(path, category)| {
        Some(CacheLocation {
            path: path?,
            tool: "Go",
            category,
        })
    })
    .collect()
}

fn setting<'a>(text: &'a str, key: &str) -> Option<&'a str> {
    text.split('\n')
        .filter_map(|line| line.split_once('='))
        .filter(|(name, _)| *name == key)
        .map(|(_, value)| value)
        .next_back()
        .filter(|value| !value.is_empty())
}

fn read_settings(path: &Path) -> Result<Option<String>, ()> {
    let pin = match agents::pin_path(path) {
        Ok(pin) => pin,
        Err(Error::Io(error)) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(_) => return Err(()),
    };
    let file = pin.open_file_content().map_err(|_| ())?;
    if file.metadata().map_err(|_| ())?.len() > MAX_ENV_BYTES {
        return Err(());
    }
    let mut text = String::new();
    file.take(MAX_ENV_BYTES + 1)
        .read_to_string(&mut text)
        .map_err(|_| ())?;
    (text.len() as u64 <= MAX_ENV_BYTES)
        .then_some(Some(text))
        .ok_or(())
}

fn local_directory(path: PathBuf) -> Option<PathBuf> {
    if !path.is_absolute() || path.parent().is_none() {
        return None;
    }
    let pin = agents::pin_directory(&path).ok()?;
    // Match the extended Windows path representation stored by the scanner.
    pin.path().canonicalize().ok()
}
