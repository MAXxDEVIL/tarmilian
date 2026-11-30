//! `status` and `doctor`: what is detected, what is installed, what drifted.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::Result;
use serde::Serialize;

use crate::config::Config;
use crate::install::{self, ApplyOptions};
use crate::log::Logger;
use crate::palette::detect::{self, Candidate};
use crate::paths::Paths;
use crate::runner::ProcessRunner;
use crate::update;

#[derive(Serialize)]
struct CandidateStatus {
    provider: String,
    source: String,
    available: bool,
    note: Option<String>,
}

#[derive(Serialize)]
struct AppStatus {
    name: String,
    target: String,
    generated: String,
    mode: String,
    target_kind: String,
    drift: bool,
}

#[derive(Serialize)]
struct HookStatus {
    kind: String,
    path: String,
    present: bool,
}

#[derive(Serialize)]
struct StatusReport {
    provider: Option<String>,
    source: Option<String>,
    palette: Option<String>,
    mode: Option<String>,
    installed: bool,
    manifest: String,
    apps: Vec<AppStatus>,
    hooks: Vec<HookStatus>,
    candidates: Vec<CandidateStatus>,
    drift: bool,
    update: update::Report,
    error: Option<String>,
}

fn candidate_status(candidate: &Candidate) -> CandidateStatus {
    CandidateStatus {
        provider: candidate.kind.as_str().to_string(),
        source: candidate.source.display().to_string(),
        available: candidate.available,
        note: candidate.note.clone(),
    }
}

fn kind_of(path: &Path) -> &'static str {
    match fs::symlink_metadata(path) {
        Err(_) => "missing",
        Ok(meta) if meta.file_type().is_symlink() => "symlink",
        Ok(meta) if meta.is_file() => "file",
        Ok(_) => "other",
    }
}

pub fn status(paths: &Paths, config: &Config, logger: &Logger, json: bool) -> Result<i32> {
    let runner = ProcessRunner;
    let candidates = detect::candidates(paths, &runner);
    let options = ApplyOptions::default();
    let manifest = install::load_manifest(paths)?;

    let mut report = StatusReport {
        provider: None,
        source: None,
        palette: None,
        mode: None,
        installed: manifest.is_some(),
        manifest: paths.manifest_file().display().to_string(),
        apps: Vec::new(),
        hooks: Vec::new(),
        candidates: candidates.iter().map(candidate_status).collect(),
        drift: false,
        update: update::cached(paths),
        error: None,
    };

    let detection = match install::detection_for(paths, config, &options, &runner) {
        Ok(detection) => Some(detection),
        Err(error) => {
            report.error = Some(format!("{error:#}"));
            None
        }
    };

    if let Some(detection) = &detection {
        report.provider = Some(detection.kind.as_str().to_string());
        report.source = Some(detection.source.display().to_string());
        report.palette = Some(detection.palette.name.clone());
        report.mode = Some(detection.palette.mode.to_string());
    }

    if let (Some(manifest), Some(detection)) = (&manifest, &detection) {
        let rendered = install::render_preview(paths, config, detection, &[])?;
        for record in &manifest.apps {
            let expected = rendered
                .iter()
                .find(|item| item.name == record.name)
                .map(|item| item.contents.as_str());
            let drift = match expected {
                Some(contents) => fs::read_to_string(&record.generated)
                    .map(|existing| existing != contents)
                    .unwrap_or(true),
                None => false,
            };
            report.drift |= drift;

            let target_ok = if record.mode == "copy" {
                expected
                    .map(|contents| {
                        fs::read_to_string(&record.target).ok().as_deref() == Some(contents)
                    })
                    .unwrap_or(true)
            } else {
                fs::read_link(&record.target)
                    .map(|link| link == record.generated)
                    .unwrap_or(false)
            };
            report.drift |= !target_ok;

            report.apps.push(AppStatus {
                name: record.name.clone(),
                target: record.target.display().to_string(),
                generated: record.generated.display().to_string(),
                mode: record.mode.clone(),
                target_kind: kind_of(&record.target).to_string(),
                drift,
            });
        }
        for record in &manifest.hooks {
            report.hooks.push(HookStatus {
                kind: record.kind.clone(),
                path: record.path.display().to_string(),
                present: record.path.is_file(),
            });
        }
    }

    if json {
        println!("{}", serde_json::to_string_pretty(&report)?);
        return Ok(0);
    }

    logger.info("tarmilian status");
    match (&report.provider, &report.source) {
        (Some(provider), Some(source)) => {
            println!("provider  {provider}  ({source})");
            if let Some(palette) = &report.palette {
                println!(
                    "palette   {palette} [{}]",
                    report.mode.clone().unwrap_or_default()
                );
            }
        }
        _ => println!(
            "provider  none detected{}",
            report
                .error
                .as_deref()
                .map(|error| format!(": {error}"))
                .unwrap_or_default()
        ),
    }

    println!(
        "installed {}",
        if report.installed {
            "yes"
        } else {
            "no (run `tarmilian install`)"
        }
    );
    println!(
        "version   {}  {}",
        report.update.current,
        update::summary(&report.update)
    );

    if !report.apps.is_empty() {
        println!("\napps");
        for app in &report.apps {
            let state = if app.drift { "DRIFT" } else { "ok" };
            println!(
                "  {:<10} {}  target: {}  mode: {}  [{}]",
                app.name, state, app.target_kind, app.mode, app.target
            );
        }
    }

    if !report.hooks.is_empty() {
        println!("\nhooks");
        for hook in &report.hooks {
            println!(
                "  {:<8} {}  {}",
                hook.kind,
                if hook.present { "present" } else { "MISSING" },
                hook.path
            );
        }
    }

    println!("\ncandidates");
    for candidate in &report.candidates {
        println!(
            "  {:<8} {:<7} {}{}",
            candidate.provider,
            if candidate.available { "ready" } else { "-" },
            candidate.source,
            candidate
                .note
                .as_deref()
                .map(|note| format!("  ({note})"))
                .unwrap_or_default()
        );
    }

    if report.drift {
        println!("\nrendered configs are out of date; run `tarmilian apply` to refresh them.");
    }

    Ok(0)
}

// ---------------------------------------------------------------------------
// doctor

#[derive(Serialize)]
struct Check {
    name: String,
    ok: bool,
    required: bool,
    detail: String,
}

#[derive(Serialize)]
struct DoctorReport {
    ok: bool,
    checks: Vec<Check>,
}

fn which(name: &str) -> Option<PathBuf> {
    let path = env::var_os("PATH")?;
    for directory in env::split_paths(&path) {
        let candidate = directory.join(name);
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}

fn check(name: &str, ok: bool, required: bool, detail: impl Into<String>) -> Check {
    Check {
        name: name.to_string(),
        ok,
        required,
        detail: detail.into(),
    }
}

pub fn doctor(paths: &Paths, config: &Config, logger: &Logger, json: bool) -> Result<i32> {
    let runner = ProcessRunner;
    let mut checks = Vec::new();

    checks.push(check(
        "config",
        true,
        false,
        if paths.config_file().is_file() {
            format!("{}", paths.config_file().display())
        } else {
            "no config.toml; using defaults".to_string()
        },
    ));

    let templates = paths.templates_dir();
    for (name, file) in [
        ("starship template", "starship.toml.tpl"),
        ("fastfetch template", "fastfetch.jsonc.tpl"),
    ] {
        let path = templates.join(file);
        checks.push(check(
            name,
            path.is_file(),
            false,
            if path.is_file() {
                path.display().to_string()
            } else {
                "missing; embedded default will be used".to_string()
            },
        ));
    }

    let detection = install::detection_for(paths, config, &ApplyOptions::default(), &runner);
    checks.push(match &detection {
        Ok(detection) => check(
            "palette provider",
            true,
            true,
            format!(
                "{} from {} ({} {})",
                detection.kind,
                detection.source.display(),
                detection.palette.name,
                detection.palette.mode
            ),
        ),
        Err(error) => check("palette provider", false, true, format!("{error:#}")),
    });

    for binary in ["starship", "fastfetch"] {
        checks.push(match which(binary) {
            Some(path) => check(binary, true, false, path.display().to_string()),
            None => check(
                binary,
                false,
                false,
                "not on PATH; tarmilian still renders its config".to_string(),
            ),
        });
    }

    if let Ok(detection) = &detection {
        if detection.kind.as_str() == "omarchy" {
            let hook = paths.omarchy_hooks_dir().join("50-tarmilian");
            checks.push(check(
                "omarchy hook",
                hook.is_file(),
                false,
                if hook.is_file() {
                    hook.display().to_string()
                } else {
                    "missing; run `tarmilian install`".to_string()
                },
            ));
        }
    }

    let update_tool = which("curl").or_else(|| which("wget"));
    checks.push(check(
        "update check",
        update_tool.is_some(),
        false,
        match update_tool {
            Some(path) => format!("{}; `tarmilian version --check`", path.display()),
            None => "neither curl nor wget found; `version --check` unavailable".to_string(),
        },
    ));

    let state_dir = paths.state_dir();
    let writable = fs::create_dir_all(&state_dir)
        .map(|_| {
            tempfile::NamedTempFile::new_in(&state_dir)
                .map(|_| true)
                .unwrap_or(false)
        })
        .unwrap_or(false);
    checks.push(check(
        "state directory",
        writable,
        true,
        state_dir.display().to_string(),
    ));

    let ok = checks.iter().all(|check| check.ok || !check.required);
    let report = DoctorReport { ok, checks };

    if json {
        println!("{}", serde_json::to_string_pretty(&report)?);
    } else {
        logger.info("tarmilian doctor");
        for check in &report.checks {
            let mark = if check.ok {
                "ok"
            } else if check.required {
                "FAIL"
            } else {
                "warn"
            };
            println!("  {:<18} {:<4}  {}", check.name, mark, check.detail);
        }
        println!(
            "\n{}",
            if ok {
                "all required checks passed"
            } else {
                "some required checks failed"
            }
        );
    }

    Ok(if ok { 0 } else { 2 })
}
