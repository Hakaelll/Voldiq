use std::{ffi::OsString, path::PathBuf};
use tauri::Manager;
use voldiq_core::developer::{CacheLocation, Category};
mod npm_config;
mod pip_config;
mod pnpm_config;

pub(super) fn cache_locations(app: &tauri::AppHandle) -> Vec<CacheLocation> {
    #[cfg(windows)]
    let pip_directories = voldiq_core::windows::pip_configuration_directories().ok();
    #[cfg(not(windows))]
    let pip_directories = None;
    let home = app.path().home_dir().ok();
    let local = app.path().local_data_dir().ok();
    let locations =
        resolve_cache_locations_with_pip(home.clone(), local.clone(), pip_directories, |name| {
            std::env::var_os(name)
        });
    #[cfg(windows)]
    let locations = {
        let mut locations = locations;
        locations.extend(voldiq_core::developer::go_cache_locations(
            home.as_deref(),
            local.as_deref(),
            app.path().data_dir().ok().as_deref(),
            |name| std::env::var_os(name),
        ));
        locations
    };
    locations
}

fn resolve_cache_locations_with_pip(
    home: Option<PathBuf>,
    local: Option<PathBuf>,
    pip_directories: Option<[PathBuf; 2]>,
    environment: impl Fn(&str) -> Option<OsString>,
) -> Vec<CacheLocation> {
    let cargo = configured_path(
        environment("CARGO_HOME"),
        home.as_ref().map(|path| path.join(".cargo")),
    );
    let npm = npm_config::cache_location(home.as_ref(), local.as_ref(), &environment);
    let pip = pip_config::cache_locations(
        home.as_ref(),
        local.as_ref(),
        pip_directories.as_ref(),
        &environment,
    );
    let gradle = configured_path(
        environment("GRADLE_USER_HOME"),
        home.as_ref().map(|path| path.join(".gradle")),
    );
    let packages = configured_path(
        environment("NUGET_PACKAGES"),
        home.as_ref().map(|path| path.join(".nuget/packages")),
    );
    let nuget_http = configured_path(
        environment("NUGET_HTTP_CACHE_PATH"),
        local.as_ref().map(|path| path.join("NuGet/v3-cache")),
    );
    let nuget_plugins = configured_path(
        environment("NUGET_PLUGINS_CACHE_PATH"),
        local.as_ref().map(|path| path.join("NuGet/plugins-cache")),
    );
    let mut locations = Vec::new();
    for (path, tool, category) in [
        (npm, "npm", Category::Cache),
        (
            gradle.map(|path| path.join("caches")),
            "Gradle",
            Category::Cache,
        ),
        (packages, "NuGet", Category::Dependencies),
        (nuget_http, "NuGet", Category::Cache),
        (nuget_plugins, "NuGet", Category::Cache),
    ] {
        if let Some(path) = path.and_then(|path| path.canonicalize().ok()) {
            locations.push(CacheLocation {
                path,
                tool,
                category,
            });
        }
    }
    if let Some(cargo) = cargo.and_then(|path| path.canonicalize().ok()) {
        for (relative, category) in [
            ("registry", Category::Cache),
            ("git", Category::Cache),
            ("registry/src", Category::Dependencies),
            ("git/checkouts", Category::Dependencies),
            ("registry/cache", Category::Cache),
            ("registry/index", Category::Cache),
            ("git/db", Category::Cache),
        ] {
            let expected = cargo.join(relative);
            if let Ok(path) = expected.canonicalize()
                && path == expected
                && path.is_dir()
            {
                locations.push(CacheLocation {
                    path,
                    tool: "Cargo",
                    category,
                });
            }
        }
    }
    for path in pip {
        if let Ok(path) = path.canonicalize() {
            locations.push(CacheLocation {
                path,
                tool: "pip",
                category: Category::Cache,
            });
        }
    }
    locations.extend(pnpm_config::cache_locations(
        home.as_ref(),
        local.as_ref(),
        &environment,
    ));
    locations
}

fn configured_path(value: Option<OsString>, default: Option<PathBuf>) -> Option<PathBuf> {
    match value.filter(|value| !value.is_empty()) {
        Some(value) => {
            let path = PathBuf::from(value);
            path.is_absolute().then_some(path)
        }
        None => default,
    }
}
