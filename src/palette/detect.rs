//! Provider discovery and palette loading.

use std::env;
use std::fmt;
use std::path::PathBuf;
use std::str::FromStr;

use anyhow::{Result, bail};

use super::{Palette, base16, file, gnome, json, kde, omarchy};
use crate::paths::Paths;
use crate::runner::CommandRunner;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ProviderKind {
    Omarchy,
    Kde,
    Gnome,
    Wallust,
    Pywal,
    Base16,
    File,
}

impl ProviderKind {
    pub const ALL: [ProviderKind; 7] = [
        ProviderKind::Omarchy,
        ProviderKind::Kde,
        ProviderKind::Gnome,
        ProviderKind::Wallust,
        ProviderKind::Pywal,
        ProviderKind::Base16,
        ProviderKind::File,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            ProviderKind::Omarchy => "omarchy",
            ProviderKind::Kde => "kde",
            ProviderKind::Gnome => "gnome",
            ProviderKind::Wallust => "wallust",
            ProviderKind::Pywal => "pywal",
            ProviderKind::Base16 => "base16",
            ProviderKind::File => "file",
        }
    }
}

impl fmt::Display for ProviderKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for ProviderKind {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "omarchy" => Ok(ProviderKind::Omarchy),
            "kde" | "plasma" => Ok(ProviderKind::Kde),
            "gnome" => Ok(ProviderKind::Gnome),
            "wallust" => Ok(ProviderKind::Wallust),
            "pywal" | "pywal16" => Ok(ProviderKind::Pywal),
            "base16" | "flavours" => Ok(ProviderKind::Base16),
            "file" => Ok(ProviderKind::File),
            other => bail!(
                "unknown provider {other:?} (expected one of: omarchy, kde, gnome, wallust, pywal, base16, file)"
            ),
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct LoadRequest {
    pub provider: Option<ProviderKind>,
    pub colors: Option<PathBuf>,
    pub accent: Option<String>,
}

#[derive(Clone, Debug)]
pub struct Candidate {
    pub kind: ProviderKind,
    pub source: PathBuf,
    pub available: bool,
    pub note: Option<String>,
}

#[derive(Clone, Debug)]
pub struct Detection {
    pub kind: ProviderKind,
    pub source: PathBuf,
    pub palette: Palette,
    pub candidates: Vec<Candidate>,
}

fn desktop_env() -> String {
    let mut value = String::new();
    for key in [
        "XDG_CURRENT_DESKTOP",
        "XDG_SESSION_DESKTOP",
        "KDE_FULL_SESSION",
    ] {
        if let Ok(entry) = env::var(key) {
            value.push(' ');
            value.push_str(&entry);
        }
    }
    value.to_ascii_lowercase()
}

/// Enumerate the providers that could apply on this machine.
pub fn candidates(paths: &Paths, runner: &dyn CommandRunner) -> Vec<Candidate> {
    let desktop = desktop_env();
    let mut list = Vec::new();

    let omarchy = paths.omarchy_colors();
    list.push(Candidate {
        kind: ProviderKind::Omarchy,
        source: omarchy.clone(),
        available: omarchy.is_file(),
        note: None,
    });

    let kdeglobals = paths.kdeglobals();
    list.push(Candidate {
        kind: ProviderKind::Kde,
        source: kdeglobals.clone(),
        available: desktop.contains("kde") && kdeglobals.is_file(),
        note: Some("needs a KDE session".into()),
    });

    list.push(Candidate {
        kind: ProviderKind::Gnome,
        source: PathBuf::from("gsettings"),
        available: desktop.contains("gnome"),
        note: Some("needs a GNOME session".into()),
    });

    let wallust = paths.wallust_palette();
    list.push(Candidate {
        kind: ProviderKind::Wallust,
        source: wallust.clone(),
        available: wallust.is_file(),
        note: None,
    });

    let pywal = paths.pywal_palette();
    list.push(Candidate {
        kind: ProviderKind::Pywal,
        source: pywal.clone(),
        available: pywal.is_file(),
        note: None,
    });

    let scheme = base16::find_current(paths, runner);
    list.push(Candidate {
        kind: ProviderKind::Base16,
        source: scheme.clone().unwrap_or_else(|| paths.flavours_dir()),
        available: scheme.is_some(),
        note: Some("needs flavours with a current scheme".into()),
    });

    list.push(Candidate {
        kind: ProviderKind::File,
        source: PathBuf::from("--colors <path>"),
        available: false,
        note: Some("pass --colors or set colors in config.toml".into()),
    });

    list
}

pub fn detect(
    paths: &Paths,
    request: &LoadRequest,
    runner: &dyn CommandRunner,
) -> Result<Detection> {
    let candidates = candidates(paths, runner);

    let explicit = request
        .colors
        .clone()
        .map(|path| (ProviderKind::File, path))
        .or_else(|| request.provider.map(|kind| (kind, PathBuf::new())));

    let (kind, source, mut palette) = if let Some((kind, path)) = explicit {
        match kind {
            ProviderKind::File => {
                if path.as_os_str().is_empty() {
                    bail!(
                        "the file provider needs a palette: pass --colors <path> or set colors in config.toml"
                    );
                }
                (ProviderKind::File, path.clone(), file::load(&path)?)
            }
            ProviderKind::Base16 => {
                let path = if path.is_file() {
                    path
                } else {
                    base16::find_current(paths, runner).ok_or_else(|| {
                        anyhow::anyhow!(
                            "no base16 scheme selected; run `flavours current` or pass --colors"
                        )
                    })?
                };
                (ProviderKind::Base16, path.clone(), base16::load(&path)?)
            }
            ProviderKind::Omarchy => {
                let path = paths.omarchy_colors();
                (ProviderKind::Omarchy, path.clone(), omarchy::load(&path)?)
            }
            ProviderKind::Wallust => {
                let path = paths.wallust_palette();
                (
                    ProviderKind::Wallust,
                    path.clone(),
                    json::load(&path, "wallust")?,
                )
            }
            ProviderKind::Pywal => {
                let path = paths.pywal_palette();
                (
                    ProviderKind::Pywal,
                    path.clone(),
                    json::load(&path, "pywal")?,
                )
            }
            ProviderKind::Kde => (ProviderKind::Kde, paths.kdeglobals(), kde::load(paths)?),
            ProviderKind::Gnome => (
                ProviderKind::Gnome,
                PathBuf::from("gsettings"),
                gnome::load(paths, runner)?,
            ),
        }
    } else {
        let candidate = candidates
            .iter()
            .find(|candidate| candidate.available)
            .ok_or_else(|| {
                anyhow::anyhow!(
                    "no palette provider detected; tried omarchy, kde, gnome, wallust, pywal, base16 and file. Run `tarmilian doctor` for details"
                )
            })?;
        let kind = candidate.kind;
        match kind {
            ProviderKind::Omarchy => {
                let path = candidate.source.clone();
                (kind, path.clone(), omarchy::load(&path)?)
            }
            ProviderKind::Kde => (kind, candidate.source.clone(), kde::load(paths)?),
            ProviderKind::Gnome => (kind, candidate.source.clone(), gnome::load(paths, runner)?),
            ProviderKind::Wallust => (
                kind,
                candidate.source.clone(),
                json::load(&candidate.source, "wallust")?,
            ),
            ProviderKind::Pywal => (
                kind,
                candidate.source.clone(),
                json::load(&candidate.source, "pywal")?,
            ),
            ProviderKind::Base16 => (
                kind,
                candidate.source.clone(),
                base16::load(&candidate.source)?,
            ),
            ProviderKind::File => unreachable!("file provider is never auto-selected"),
        }
    };

    if kind == ProviderKind::Omarchy {
        if let Some(theme) = paths.omarchy_theme_name() {
            palette.name = format!("{theme} (Omarchy)");
        }
    }

    if let Some(accent) = &request.accent {
        palette.set_accent(accent);
    }

    Ok(Detection {
        kind,
        source,
        palette,
        candidates,
    })
}

/// Try to make a provider name out of a user-supplied string.
pub fn parse_provider(value: &str) -> Result<ProviderKind> {
    ProviderKind::from_str(value)
}
