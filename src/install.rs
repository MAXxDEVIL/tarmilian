//! Install, apply and uninstall lifecycles.
//!
//! Rendered files are written to `~/.local/state/tarmilian/current/<app>/`
//! and the real config paths are symlinked (or copied) to them. A manifest
//! records the original state of every path we touched so `uninstall` can put
//! things back exactly.

use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};

use crate::apps::{self, AppSpec};
use crate::config::Config;
use crate::hook;
use crate::log::Logger;
use crate::palette::Palette;
use crate::palette::detect::ProviderKind;
use crate::palette::detect::{self, Detection, LoadRequest};
use crate::paths::Paths;
use crate::runner::{CommandRunner, ProcessRunner};
use crate::template::{self, Context as TemplateContext};

pub const MANIFEST_VERSION: u32 = 1;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Manifest {
    pub version: u32,
    pub created_at: String,
    pub provider: Option<String>,
    #[serde(default)]
    pub apps: Vec<AppRecord>,
    #[serde(default)]
    pub hooks: Vec<HookRecord>,
    #[serde(default)]
    pub templates: Vec<PathBuf>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum BackupKind {
    Missing,
    File,
    Symlink,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Backup {
    pub kind: BackupKind,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path: Option<PathBuf>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub link_target: Option<PathBuf>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AppRecord {
    pub name: String,
    pub target: PathBuf,
    pub generated: PathBuf,
    pub mode: String,
    pub backup: Backup,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct HookRecord {
    pub kind: String,
    pub path: PathBuf,
    pub created: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub backup: Option<Backup>,
}

#[derive(Clone, Debug, Default)]
pub struct ApplyOptions {
    pub provider: Option<String>,
    pub colors: Option<PathBuf>,
    pub accent: Option<String>,
    pub apps: Vec<String>,
    pub check: bool,
    pub dry_run: bool,
    pub json: bool,
}

#[derive(Clone, Debug)]
pub struct InstallOptions {
    pub apply: ApplyOptions,
    pub copy: bool,
    pub adopt: bool,
    pub no_hook: bool,
    pub write_hook: bool,
    pub watch_systemd: bool,
    pub force: bool,
}

#[derive(Clone, Debug)]
pub struct UninstallOptions {
    pub purge: bool,
    pub dry_run: bool,
}

#[derive(Clone, Debug, Serialize)]
pub struct AppReport {
    pub name: String,
    pub template: PathBuf,
    pub generated: PathBuf,
    pub target: PathBuf,
    pub mode: String,
    pub changed: bool,
    pub target_kind: String,
    pub warnings: Vec<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct ApplyReport {
    pub provider: String,
    pub palette: String,
    pub mode: String,
    pub apps: Vec<AppReport>,
    pub changed: bool,
}

struct RenderedApp {
    app: AppSpec,
    contents: String,
    warnings: Vec<String>,
}

// ---------------------------------------------------------------------------
// helpers

pub fn timestamp() -> String {
    crate::clock::now().compact()
}

fn now_iso() -> String {
    crate::clock::now().iso()
}

/// Atomic file write: same-directory temp file, then rename.
pub fn write_atomic(path: &Path, contents: &str) -> Result<()> {
    let parent = path
        .parent()
        .ok_or_else(|| anyhow::anyhow!("{} has no parent directory", path.display()))?;
    fs::create_dir_all(parent).with_context(|| format!("failed to create {}", parent.display()))?;

    let mut temp = tempfile::NamedTempFile::new_in(parent)
        .with_context(|| format!("failed to create a temp file in {}", parent.display()))?;
    use std::io::Write;
    temp.write_all(contents.as_bytes())
        .with_context(|| format!("failed to write {}", path.display()))?;
    temp.as_file()
        .sync_all()
        .with_context(|| format!("failed to sync {}", path.display()))?;

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let permissions = fs::Permissions::from_mode(0o644);
        let _ = temp.as_file().set_permissions(permissions);
    }

    temp.persist(path)
        .map_err(|error| error.error)
        .with_context(|| format!("failed to replace {}", path.display()))?;
    Ok(())
}

fn is_our_symlink(target: &Path, generated: &Path) -> bool {
    match fs::read_link(target) {
        Ok(link) => link == generated,
        Err(_) => false,
    }
}

fn target_kind(target: &Path) -> &'static str {
    match fs::symlink_metadata(target) {
        Err(_) => "missing",
        Ok(meta) if meta.file_type().is_symlink() => "symlink",
        Ok(meta) if meta.is_file() => "file",
        Ok(_) => "other",
    }
}

pub fn backup(paths: &Paths, stamp: &str, name: &str, target: &Path) -> Result<Backup> {
    let meta = fs::symlink_metadata(target);
    match meta {
        Err(_) => Ok(Backup {
            kind: BackupKind::Missing,
            path: None,
            link_target: None,
        }),
        Ok(meta) if meta.file_type().is_symlink() => {
            let link = fs::read_link(target)
                .with_context(|| format!("failed to read symlink {}", target.display()))?;
            Ok(Backup {
                kind: BackupKind::Symlink,
                path: None,
                link_target: Some(link),
            })
        }
        Ok(meta) if meta.is_file() => {
            let dir = paths.backups_dir().join(stamp);
            fs::create_dir_all(&dir)
                .with_context(|| format!("failed to create {}", dir.display()))?;
            let filename = target
                .file_name()
                .and_then(|value| value.to_str())
                .unwrap_or("config");
            let destination = dir.join(format!("{name}-{filename}"));
            fs::copy(target, &destination).with_context(|| {
                format!(
                    "failed to back up {} to {}",
                    target.display(),
                    destination.display()
                )
            })?;
            Ok(Backup {
                kind: BackupKind::File,
                path: Some(destination),
                link_target: None,
            })
        }
        Ok(_) => bail!(
            "{} exists but is not a regular file or symlink; refusing to touch it",
            target.display()
        ),
    }
}

fn restore_backup(target: &Path, backup: &Backup) -> Result<()> {
    if let Some(parent) = target.parent() {
        fs::create_dir_all(parent).ok();
    }
    // Remove whatever is there now (only files/symlinks; directories are left).
    if let Ok(meta) = fs::symlink_metadata(target) {
        if meta.is_dir() {
            bail!("{} is a directory; refusing to remove it", target.display());
        }
        let _ = fs::remove_file(target);
    }
    match backup.kind {
        BackupKind::Missing => Ok(()),
        BackupKind::File => {
            let source = backup
                .path
                .as_ref()
                .ok_or_else(|| anyhow::anyhow!("backup record has no file path"))?;
            fs::copy(source, target).with_context(|| {
                format!(
                    "failed to restore {} from {}",
                    target.display(),
                    source.display()
                )
            })?;
            Ok(())
        }
        BackupKind::Symlink => {
            let link = backup
                .link_target
                .as_ref()
                .ok_or_else(|| anyhow::anyhow!("backup record has no link target"))?;
            #[cfg(unix)]
            std::os::unix::fs::symlink(link, target).with_context(|| {
                format!(
                    "failed to restore symlink {} -> {}",
                    target.display(),
                    link.display()
                )
            })?;
            Ok(())
        }
    }
}

fn place_target(target: &Path, generated: &Path, copy: bool) -> Result<()> {
    if let Some(parent) = target.parent() {
        fs::create_dir_all(parent)
            .with_context(|| format!("failed to create {}", parent.display()))?;
    }

    if copy {
        let contents = fs::read_to_string(generated)
            .with_context(|| format!("failed to read {}", generated.display()))?;
        write_atomic(target, &contents)?;
        return Ok(());
    }

    if is_our_symlink(target, generated) {
        return Ok(());
    }

    if let Ok(meta) = fs::symlink_metadata(target) {
        if meta.is_dir() {
            bail!(
                "{} is a directory; refusing to replace it",
                target.display()
            );
        }
        fs::remove_file(target)
            .with_context(|| format!("failed to remove old target {}", target.display()))?;
    }

    #[cfg(unix)]
    std::os::unix::fs::symlink(generated, target).with_context(|| {
        format!(
            "failed to link {} -> {}",
            target.display(),
            generated.display()
        )
    })?;
    Ok(())
}

pub fn load_manifest(paths: &Paths) -> Result<Option<Manifest>> {
    let path = paths.manifest_file();
    if !path.is_file() {
        return Ok(None);
    }
    let text = fs::read_to_string(&path)
        .with_context(|| format!("failed to read manifest {}", path.display()))?;
    let manifest: Manifest = serde_json::from_str(&text)
        .with_context(|| format!("failed to parse manifest {}", path.display()))?;
    Ok(Some(manifest))
}

pub fn save_manifest(paths: &Paths, manifest: &Manifest) -> Result<()> {
    let text = serde_json::to_string_pretty(manifest)?;
    write_atomic(&paths.manifest_file(), &format!("{text}\n"))
}

fn select_apps(paths: &Paths, config: &Config, filter: &[String]) -> Vec<AppSpec> {
    let apps = apps::builtin_apps(paths, config);
    if filter.is_empty() {
        return apps;
    }
    apps.into_iter()
        .filter(|app| filter.iter().any(|name| name == &app.name))
        .collect()
}

fn request_from(options: &ApplyOptions, config: &Config, paths: &Paths) -> LoadRequest {
    LoadRequest {
        provider: options
            .provider
            .as_deref()
            .or(config.provider.as_deref())
            .and_then(|value| detect::parse_provider(value).ok()),
        colors: options.colors.clone().or_else(|| config.colors_path(paths)),
        accent: options.accent.clone().or_else(|| config.accent.clone()),
    }
}

pub fn detection_for(
    paths: &Paths,
    config: &Config,
    options: &ApplyOptions,
    runner: &dyn CommandRunner,
) -> Result<Detection> {
    if let Some(value) = options.provider.as_deref() {
        // Reject typos here so we do not silently fall back to auto-detect.
        detect::parse_provider(value)?;
    }
    detect::detect(paths, &request_from(options, config, paths), runner)
}

fn render_apps(
    paths: &Paths,
    config: &Config,
    palette: &Palette,
    provider: &str,
    filter: &[String],
) -> Result<Vec<RenderedApp>> {
    let context = TemplateContext::from_palette(palette, provider);
    let mut rendered = Vec::new();

    for app in select_apps(paths, config, filter) {
        let source = apps::template_contents(&app)?;
        let output = template::render(&source, &context, false)
            .with_context(|| format!("failed to render template {}", app.template.display()))?;
        rendered.push(RenderedApp {
            app,
            contents: output.text,
            warnings: output.warnings,
        });
    }

    if rendered.is_empty() {
        bail!(
            "no apps selected (available: starship, fastfetch, plus any [[apps.extra]] in config.toml)"
        );
    }
    Ok(rendered)
}

// ---------------------------------------------------------------------------
// apply

#[derive(Clone, Debug)]
pub struct RenderedPreview {
    pub name: String,
    pub contents: String,
}

/// Render every selected app without touching the filesystem.
pub fn render_preview(
    paths: &Paths,
    config: &Config,
    detection: &Detection,
    filter: &[String],
) -> Result<Vec<RenderedPreview>> {
    let rendered = render_apps(
        paths,
        config,
        &detection.palette,
        detection.kind.as_str(),
        filter,
    )?;
    Ok(rendered
        .into_iter()
        .map(|item| RenderedPreview {
            name: item.app.name,
            contents: item.contents,
        })
        .collect())
}

/// Stable fingerprint of the current palette and its rendering, used by watch.
pub fn fingerprint(paths: &Paths, config: &Config, options: &ApplyOptions) -> Result<String> {
    let runner = ProcessRunner;
    let detection = detection_for(paths, config, options, &runner)?;
    let preview = render_preview(paths, config, &detection, &options.apps)?;
    let mut fingerprint = format!(
        "{}|{}|{}|{}",
        detection.kind,
        detection.palette.name,
        detection.palette.mode,
        detection.palette.accent.hex()
    );
    for item in preview {
        fingerprint.push_str(&item.name);
        fingerprint.push('\n');
        fingerprint.push_str(&item.contents);
        fingerprint.push('\0');
    }
    Ok(fingerprint)
}

pub fn apply(
    paths: &Paths,
    config: &Config,
    logger: &Logger,
    options: &ApplyOptions,
) -> Result<ApplyReport> {
    let runner = ProcessRunner;
    let detection = detection_for(paths, config, options, &runner)?;
    let palette = &detection.palette;

    let manifest = load_manifest(paths)?;

    // With an existing install, default to the apps that install manages.
    let mut filter = options.apps.clone();
    if filter.is_empty() {
        if let Some(manifest) = &manifest {
            filter = manifest.apps.iter().map(|app| app.name.clone()).collect();
        }
    }

    let rendered = render_apps(paths, config, palette, detection.kind.as_str(), &filter)?;

    let installed = manifest.as_ref();

    let mut reports = Vec::new();
    let mut changed = false;

    for item in &rendered {
        let generated = item.app.generated(paths);
        let existing = fs::read_to_string(&generated).ok();
        let file_changed = existing.as_deref() != Some(item.contents.as_str());

        if !item.warnings.is_empty() {
            for warning in &item.warnings {
                logger.warn(format!("{}: {warning}", item.app.name));
            }
        }

        let record = installed.and_then(|manifest| {
            manifest
                .apps
                .iter()
                .find(|record| record.name == item.app.name)
        });
        // An installed record always wins; otherwise follow the config default.
        let mode = record.map(|record| record.mode.clone()).unwrap_or_else(|| {
            if config.apply.copy() {
                "copy".to_string()
            } else {
                "link".to_string()
            }
        });

        let kind = if let Some(record) = record {
            if record.mode == "copy" {
                if fs::read_to_string(&record.target).ok().as_deref()
                    == Some(item.contents.as_str())
                {
                    "file"
                } else {
                    target_kind(&record.target)
                }
            } else {
                target_kind(&record.target)
            }
        } else {
            target_kind(&item.app.target)
        };

        if options.check {
            changed |= file_changed;
            if let Some(record) = record {
                if record.mode == "copy" {
                    let target_contents = fs::read_to_string(&record.target).ok();
                    changed |= target_contents.as_deref() != Some(item.contents.as_str());
                } else {
                    changed |= !is_our_symlink(&record.target, &record.generated);
                }
            }
        } else if options.dry_run {
            changed |= file_changed;
            logger.action(format!(
                "render {} -> {}",
                item.app.name,
                generated.display()
            ));
            if let Some(record) = record {
                if record.mode == "link" && !is_our_symlink(&record.target, &record.generated) {
                    logger.action(format!(
                        "link {} -> {}",
                        record.target.display(),
                        record.generated.display()
                    ));
                }
            }
        } else {
            if file_changed {
                write_atomic(&generated, &item.contents)?;
                changed = true;
                logger.detail(format!("rendered {}", generated.display()));
            }
            if let Some(record) = record {
                let copy = record.mode == "copy";
                if copy {
                    let target_contents = fs::read_to_string(&record.target).ok();
                    if target_contents.as_deref() != Some(item.contents.as_str()) {
                        place_target(&record.target, &record.generated, true)?;
                        changed = true;
                        logger.detail(format!("copied {}", record.target.display()));
                    }
                } else if !is_our_symlink(&record.target, &record.generated) {
                    place_target(&record.target, &record.generated, false)?;
                    changed = true;
                    logger.info(format!(
                        "re-linked {} -> {}",
                        record.target.display(),
                        record.generated.display()
                    ));
                }
            }
        }

        reports.push(AppReport {
            name: item.app.name.clone(),
            template: item.app.template.clone(),
            generated,
            target: record
                .map(|record| record.target.clone())
                .unwrap_or_else(|| item.app.target.clone()),
            mode,
            changed: file_changed,
            target_kind: kind.to_string(),
            warnings: item.warnings.clone(),
        });
    }

    if !options.check && !options.dry_run && changed {
        logger.detail(format!(
            "applied {} from {} ({})",
            palette.name,
            detection.source.display(),
            detection.kind
        ));
    }

    Ok(ApplyReport {
        provider: detection.kind.as_str().to_string(),
        palette: palette.name.clone(),
        mode: palette.mode.to_string(),
        apps: reports,
        changed,
    })
}

// ---------------------------------------------------------------------------
// install

pub fn install(
    paths: &Paths,
    config: &Config,
    logger: &Logger,
    options: &InstallOptions,
) -> Result<ApplyReport> {
    let runner = ProcessRunner;
    let detection = detection_for(paths, config, &options.apply, &runner)?;
    let palette = &detection.palette;

    logger.info(format!(
        "provider: {} ({})",
        detection.kind,
        detection.source.display()
    ));
    logger.info(format!(
        "palette: {} [{}] accent {}",
        palette.name,
        palette.mode,
        palette.accent.hex()
    ));

    seed_templates(paths, config, logger, options)?;

    let mut manifest = load_manifest(paths)?.unwrap_or_else(|| Manifest {
        version: MANIFEST_VERSION,
        created_at: now_iso(),
        provider: Some(detection.kind.as_str().to_string()),
        apps: Vec::new(),
        hooks: Vec::new(),
        templates: Vec::new(),
    });
    manifest.version = MANIFEST_VERSION;
    manifest.provider = Some(detection.kind.as_str().to_string());

    let rendered = render_apps(
        paths,
        config,
        palette,
        detection.kind.as_str(),
        &options.apply.apps,
    )?;
    let mut reports = Vec::new();
    let stamp = timestamp();

    for item in &rendered {
        let generated = item.app.generated(paths);
        let existing_record = manifest
            .apps
            .iter()
            .find(|record| record.name == item.app.name)
            .cloned();

        let (backup_record, target, mode) = if let Some(record) = existing_record {
            (record.backup, record.target, record.mode)
        } else {
            let backup = if options.apply.dry_run {
                Backup {
                    kind: BackupKind::Missing,
                    path: None,
                    link_target: None,
                }
            } else {
                backup(paths, &stamp, &item.app.name, &item.app.target)?
            };
            let mode = if options.copy {
                "copy".to_string()
            } else {
                "link".to_string()
            };
            (backup, item.app.target.clone(), mode)
        };

        if options.apply.dry_run {
            logger.action(format!(
                "render {} -> {}",
                item.app.name,
                generated.display()
            ));
            logger.action(format!("back up {}", target.display()));
            logger.action(format!(
                "{mode} {} -> {}",
                target.display(),
                generated.display()
            ));
        } else {
            write_atomic(&generated, &item.contents)?;
            place_target(&target, &generated, mode == "copy")?;
            logger.info(format!(
                "{}: {} -> {}",
                item.app.name,
                target.display(),
                generated.display()
            ));
        }

        for warning in &item.warnings {
            logger.warn(format!("{}: {warning}", item.app.name));
        }

        let record = AppRecord {
            name: item.app.name.clone(),
            target: target.clone(),
            generated: generated.clone(),
            mode: mode.clone(),
            backup: backup_record,
        };
        if let Some(slot) = manifest
            .apps
            .iter_mut()
            .find(|existing| existing.name == item.app.name)
        {
            *slot = record;
        } else {
            manifest.apps.push(record);
        }

        reports.push(AppReport {
            name: item.app.name.clone(),
            template: item.app.template.clone(),
            generated,
            target,
            mode,
            changed: true,
            target_kind: "configured".into(),
            warnings: item.warnings.clone(),
        });
    }

    if !options.no_hook {
        match detection.kind {
            ProviderKind::Omarchy => {
                let record = hook::install_omarchy_hook(paths, logger, options.apply.dry_run)?;
                if let Some(record) = record {
                    merge_hook(&mut manifest, record);
                }
            }
            ProviderKind::Wallust if options.write_hook => {
                let record = hook::install_wallust_hook(paths, logger, options.apply.dry_run)?;
                if let Some(record) = record {
                    merge_hook(&mut manifest, record);
                }
            }
            ProviderKind::Wallust => logger.info(
                "wallust: no hook written. Re-run with --write-hook to add one, or use `tarmilian watch`.",
            ),
            other => logger.detail(format!(
                "{other}: no native theme-change hook; use `tarmilian watch` for continuous updates."
            )),
        }
    }

    if options.watch_systemd {
        let record = hook::install_systemd_unit(paths, logger, options.apply.dry_run)?;
        if let Some(record) = record {
            merge_hook(&mut manifest, record);
        }
    }

    if !options.apply.dry_run {
        save_manifest(paths, &manifest)?;
        logger.info(
            "installed. Changes are recorded in the manifest; run `tarmilian uninstall` to revert.",
        );
    }

    Ok(ApplyReport {
        provider: detection.kind.as_str().to_string(),
        palette: palette.name.clone(),
        mode: palette.mode.to_string(),
        apps: reports,
        changed: true,
    })
}

fn merge_hook(manifest: &mut Manifest, record: HookRecord) {
    let HookRecord {
        kind,
        path,
        created: new_created,
        backup: new_backup,
    } = record;

    if let Some(existing) = manifest
        .hooks
        .iter_mut()
        .find(|existing| existing.kind == kind && existing.path == path)
    {
        existing.created = existing.created || new_created;
        existing.backup = new_backup.or_else(|| existing.backup.take());
    } else {
        manifest.hooks.push(HookRecord {
            kind,
            path,
            created: new_created,
            backup: new_backup,
        });
    }
}

fn seed_templates(
    paths: &Paths,
    _config: &Config,
    logger: &Logger,
    options: &InstallOptions,
) -> Result<()> {
    if options.adopt {
        let mut adopted = Vec::new();
        for (name, target) in [
            ("starship", "starship.toml.tpl"),
            ("fastfetch", "fastfetch.jsonc.tpl"),
        ] {
            let source = paths.omarchy_templates_dir().join(target);
            if !source.is_file() {
                continue;
            }
            let destination = paths.templates_dir().join(target);
            if options.apply.dry_run {
                logger.action(format!(
                    "adopt {} -> {}",
                    source.display(),
                    destination.display()
                ));
                continue;
            }
            if let Some(parent) = destination.parent() {
                fs::create_dir_all(parent)?;
            }
            if destination.exists() && !options.force {
                logger.warn(format!(
                    "{} already exists; keeping it (use --force to overwrite from the Omarchy template)",
                    destination.display()
                ));
                continue;
            }
            fs::copy(&source, &destination).with_context(|| {
                format!(
                    "failed to adopt {} into {}",
                    source.display(),
                    destination.display()
                )
            })?;
            adopted.push((name, source));
            logger.info(format!(
                "adopted {} template -> {}",
                name,
                destination.display()
            ));
        }
        if adopted.is_empty() {
            logger.detail("nothing to adopt from ~/.config/omarchy/themed");
        }

        // Seed built-ins for apps that had no Omarchy template to adopt.
        for path in apps::seed_templates(paths, false, options.apply.dry_run)? {
            if options.apply.dry_run {
                logger.action(format!("write template {}", path.display()));
            } else {
                logger.detail(format!("wrote template {}", path.display()));
            }
        }
        return Ok(());
    }

    let written = apps::seed_templates(paths, options.force, options.apply.dry_run)?;
    for path in written {
        if options.apply.dry_run {
            logger.action(format!("write template {}", path.display()));
        } else {
            logger.detail(format!("wrote template {}", path.display()));
        }
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// uninstall

pub fn uninstall(paths: &Paths, logger: &Logger, options: &UninstallOptions) -> Result<()> {
    let Some(manifest) = load_manifest(paths)? else {
        bail!(
            "nothing to uninstall: {} does not exist",
            paths.manifest_file().display()
        );
    };

    for app in &manifest.apps {
        if options.dry_run {
            logger.action(format!("restore {}", app.target.display()));
        } else {
            restore_backup(&app.target, &app.backup)?;
            logger.info(format!("restored {}", app.target.display()));
        }
    }

    for record in &manifest.hooks {
        if options.dry_run {
            logger.action(format!(
                "remove {} hook {}",
                record.kind,
                record.path.display()
            ));
            continue;
        }
        if record.kind == "wallust" {
            hook::remove_wallust_hook(&record.path)?;
            logger.info(format!(
                "removed wallust hook from {}",
                record.path.display()
            ));
            continue;
        }
        if record.created && (record.path.is_file() || record.path.is_symlink()) {
            let _ = fs::remove_file(&record.path);
            logger.info(format!(
                "removed {} hook {}",
                record.kind,
                record.path.display()
            ));
        }
        if let Some(backup) = &record.backup {
            restore_backup(&record.path, backup)?;
            logger.info(format!("restored {}", record.path.display()));
        }
    }

    if !options.dry_run {
        let _ = fs::remove_file(paths.manifest_file());
        let _ = fs::remove_dir_all(paths.current_dir());
        logger.info("uninstalled.");
    }

    if options.purge {
        if options.dry_run {
            logger.action(format!("remove {}", paths.tarmilian_config_dir().display()));
            logger.action(format!("remove {}", paths.state_dir().display()));
        } else {
            let _ = fs::remove_dir_all(paths.tarmilian_config_dir());
            let _ = fs::remove_dir_all(paths.state_dir());
            logger.info("purged configuration, templates, state and backups.");
        }
    }

    Ok(())
}
