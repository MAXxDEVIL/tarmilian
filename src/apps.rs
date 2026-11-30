//! Built-in apps and resolution of templates/targets.

use std::fs;
use std::path::PathBuf;

use anyhow::{Context, Result};

use crate::config::Config;
use crate::paths::Paths;

pub const STARSHIP_TEMPLATE: &str = include_str!("assets/starship.toml.tpl");
pub const FASTFETCH_TEMPLATE: &str = include_str!("assets/fastfetch.jsonc.tpl");

#[derive(Clone, Debug)]
pub struct AppSpec {
    pub name: String,
    pub template: PathBuf,
    pub target: PathBuf,
    pub builtin: Option<&'static str>,
}

impl AppSpec {
    /// Generated file under `state/current/<app>/<target filename>`.
    pub fn generated(&self, paths: &Paths) -> PathBuf {
        let filename = self
            .target
            .file_name()
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from(&self.name));
        paths.current_dir().join(&self.name).join(filename)
    }
}

pub fn builtin_apps(paths: &Paths, config: &Config) -> Vec<AppSpec> {
    let templates = paths.templates_dir();

    let mut apps = Vec::new();

    let starship_template = config
        .apps
        .starship
        .template
        .as_deref()
        .map(|value| paths.resolve(value, &templates))
        .unwrap_or_else(|| templates.join("starship.toml.tpl"));
    let starship_target = config
        .apps
        .starship
        .target
        .as_deref()
        .map(|value| paths.expand(value))
        .unwrap_or_else(|| paths.config.join("starship.toml"));
    if config.apps.starship.enabled() {
        apps.push(AppSpec {
            name: "starship".into(),
            template: starship_template,
            target: starship_target,
            builtin: Some(STARSHIP_TEMPLATE),
        });
    }

    let fastfetch_template = config
        .apps
        .fastfetch
        .template
        .as_deref()
        .map(|value| paths.resolve(value, &templates))
        .unwrap_or_else(|| templates.join("fastfetch.jsonc.tpl"));
    let fastfetch_target = config
        .apps
        .fastfetch
        .target
        .as_deref()
        .map(|value| paths.expand(value))
        .unwrap_or_else(|| paths.config.join("fastfetch/config.jsonc"));

    if config.apps.fastfetch.enabled() {
        apps.push(AppSpec {
            name: "fastfetch".into(),
            template: fastfetch_template,
            target: fastfetch_target,
            builtin: Some(FASTFETCH_TEMPLATE),
        });
    }

    for extra in config.apps.extra.iter().filter(|app| app.enabled()) {
        apps.push(AppSpec {
            name: extra.name.clone(),
            template: paths.resolve(&extra.template, &templates),
            target: paths.expand(&extra.target),
            builtin: None,
        });
    }

    apps
}

/// Built-in app definitions regardless of enable/disable, for `init`.
pub fn all_builtins(paths: &Paths) -> Vec<(&'static str, PathBuf, &'static str)> {
    let templates = paths.templates_dir();
    vec![
        (
            "starship",
            templates.join("starship.toml.tpl"),
            STARSHIP_TEMPLATE,
        ),
        (
            "fastfetch",
            templates.join("fastfetch.jsonc.tpl"),
            FASTFETCH_TEMPLATE,
        ),
    ]
}

/// Write missing built-in templates; returns the paths that were created.
pub fn seed_templates(paths: &Paths, force: bool, dry_run: bool) -> Result<Vec<PathBuf>> {
    let mut written = Vec::new();
    for (_, path, contents) in all_builtins(paths) {
        if path.exists() && !force {
            continue;
        }
        written.push(path.clone());
        if dry_run {
            continue;
        }
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)
                .with_context(|| format!("failed to create {}", parent.display()))?;
        }
        fs::write(&path, contents)
            .with_context(|| format!("failed to write template {}", path.display()))?;
    }
    Ok(written)
}

/// Load a template, falling back to the embedded default.
pub fn template_contents(app: &AppSpec) -> Result<String> {
    if app.template.is_file() {
        return fs::read_to_string(&app.template)
            .with_context(|| format!("failed to read template {}", app.template.display()));
    }
    if let Some(builtin) = app.builtin {
        return Ok(builtin.to_string());
    }
    anyhow::bail!(
        "template {} does not exist for app {}",
        app.template.display(),
        app.name
    )
}
