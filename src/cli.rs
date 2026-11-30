//! Command-line interface.

use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use clap::{Args, Parser, Subcommand};

use crate::apps;
use crate::config::Config;
use crate::install::{self, ApplyOptions, InstallOptions, UninstallOptions};
use crate::log::Logger;
use crate::palette::detect::{self, LoadRequest};
use crate::paths::Paths;
use crate::runner::ProcessRunner;
use crate::status;
use crate::template::{self, Context as TemplateContext};
use crate::update;
use crate::watch::{self, WatchOptions};

const PROVIDERS: &str = "omarchy, wallust, pywal, base16, kde, gnome, file (default: auto-detect)";

#[derive(Parser, Debug)]
#[command(
    name = "tarmilian",
    version,
    about = "Make your shell prompt and system info follow your desktop palette",
    long_about = "tarmilian renders theme-aware configs (Starship, Fastfetch and anything \
                  you add) from the palette your desktop already uses, then keeps them in \
                  sync when the palette changes.",
    propagate_version = true
)]
pub struct Cli {
    /// Use an alternate config file instead of ~/.config/tarmilian/config.toml.
    #[arg(long, global = true, value_name = "PATH")]
    pub config: Option<PathBuf>,

    /// Suppress human output (errors are still printed).
    #[arg(long, short, global = true)]
    pub quiet: bool,

    /// Increase log detail (repeat for more).
    #[arg(long, short, global = true, action = clap::ArgAction::Count)]
    pub verbose: u8,

    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand, Debug)]
pub enum Command {
    /// Back up existing configs, render the palette, link them and install the hook.
    Install(InstallArgs),
    /// Restore backups and remove everything install added.
    Uninstall(UninstallArgs),
    /// Re-render the current palette into the managed state directory.
    Apply(ApplyArgs),
    /// Show the detected provider, installed apps and drift.
    Status {
        #[arg(long)]
        json: bool,
    },
    /// Diagnose provider detection, templates, binaries and permissions.
    Doctor {
        #[arg(long)]
        json: bool,
    },
    /// Write the built-in templates to ~/.config/tarmilian/templates.
    Init {
        /// Overwrite templates that already exist.
        #[arg(long)]
        force: bool,
        /// Show what would be written without writing.
        #[arg(long)]
        dry_run: bool,
    },
    /// Render a single template to stdout or a file.
    Render(RenderArgs),
    /// Keep re-applying whenever the desktop palette changes.
    Watch(WatchArgs),
    /// Print version and build information, optionally checking for updates.
    Version(VersionArgs),
}

#[derive(Args, Debug, Default)]
pub struct VersionArgs {
    /// Check GitHub for a newer release (one HTTPS request, cached for 24 hours).
    #[arg(long)]
    pub check: bool,

    /// Print a machine-readable report.
    #[arg(long)]
    pub json: bool,
}

#[derive(Args, Debug, Default)]
pub struct PaletteArgs {
    /// Force a provider instead of auto-detecting one.
    #[arg(long, value_name = "NAME", help = PROVIDERS)]
    pub provider: Option<String>,

    /// Read colors from an explicit file (TOML, JSON or YAML).
    #[arg(long, value_name = "PATH")]
    pub colors: Option<PathBuf>,

    /// Override the accent with a palette key (color4) or a literal color.
    #[arg(long, value_name = "COLOR")]
    pub accent: Option<String>,
}

impl PaletteArgs {
    fn apply_options(&self) -> ApplyOptions {
        ApplyOptions {
            provider: self.provider.clone(),
            colors: self.colors.clone(),
            accent: self.accent.clone(),
            ..ApplyOptions::default()
        }
    }
}

#[derive(Args, Debug)]
pub struct InstallArgs {
    #[command(flatten)]
    pub palette: PaletteArgs,

    /// Install only these apps (repeatable; default: all enabled).
    #[arg(long = "app", value_name = "APP")]
    pub apps: Vec<String>,

    /// Copy rendered files instead of symlinking them.
    #[arg(long, conflicts_with = "link")]
    pub copy: bool,

    /// Symlink rendered files (the default).
    #[arg(long)]
    pub link: bool,

    /// Migrate the templates currently used by Omarchy's themed/ directory.
    #[arg(long)]
    pub adopt: bool,

    /// Do not install any desktop hook.
    #[arg(long)]
    pub no_hook: bool,

    /// Add a [hooks] entry to wallust.toml (wallust provider only).
    #[arg(long)]
    pub write_hook: bool,

    /// Write a systemd user unit for `tarmilian watch` (not enabled).
    #[arg(long)]
    pub watch_systemd: bool,

    /// Print planned actions without changing anything.
    #[arg(long)]
    pub dry_run: bool,

    /// Overwrite templates that already exist.
    #[arg(long)]
    pub force: bool,
}

#[derive(Args, Debug)]
pub struct UninstallArgs {
    /// Also remove ~/.config/tarmilian and all state/backups.
    #[arg(long)]
    pub purge: bool,

    /// Print planned actions without changing anything.
    #[arg(long)]
    pub dry_run: bool,
}

#[derive(Args, Debug)]
pub struct ApplyArgs {
    #[command(flatten)]
    pub palette: PaletteArgs,

    /// Apply only these apps (repeatable).
    #[arg(long = "app", value_name = "APP")]
    pub apps: Vec<String>,

    /// Exit 4 if the rendered files are out of date; change nothing.
    #[arg(long)]
    pub check: bool,

    /// Show what would change without writing.
    #[arg(long)]
    pub dry_run: bool,

    /// Print a machine-readable report.
    #[arg(long)]
    pub json: bool,
}

#[derive(Args, Debug)]
pub struct RenderArgs {
    /// Template to render; use - to read stdin.
    #[arg(long, value_name = "PATH")]
    pub template: PathBuf,

    #[command(flatten)]
    pub palette: PaletteArgs,

    /// Write the result here instead of stdout.
    #[arg(long, value_name = "PATH")]
    pub out: Option<PathBuf>,

    /// Fail on unknown tokens instead of leaving them as-is.
    #[arg(long)]
    pub strict: bool,

    /// Print a JSON object with the output and warnings.
    #[arg(long)]
    pub json: bool,
}

#[derive(Args, Debug)]
pub struct WatchArgs {
    #[command(flatten)]
    pub palette: PaletteArgs,

    /// Watch only these apps (repeatable).
    #[arg(long = "app", value_name = "APP")]
    pub apps: Vec<String>,

    /// Apply once and exit.
    #[arg(long)]
    pub once: bool,

    /// Poll interval in milliseconds (default: [watch] interval_ms).
    #[arg(long, value_name = "MS")]
    pub interval: Option<u64>,
}

pub fn run() -> i32 {
    let cli = Cli::parse();
    let paths = Paths::detect();
    let logger = Logger::new(Some(paths.log_file()), cli.quiet, cli.verbose);

    let config = match Config::load(&paths, cli.config.as_deref()) {
        Ok(config) => config,
        Err(error) => {
            logger.error(format!("{error:#}"));
            return 2;
        }
    };

    let is_render = matches!(cli.command, Command::Render(_));

    match dispatch(cli.command, &paths, &config, &logger) {
        Ok(code) => code,
        Err(error) => {
            logger.error(format!("{error:#}"));
            if is_render { 3 } else { 2 }
        }
    }
}

fn dispatch(command: Command, paths: &Paths, config: &Config, logger: &Logger) -> Result<i32> {
    match command {
        Command::Install(args) => install_command(paths, config, logger, args),
        Command::Uninstall(args) => {
            install::uninstall(
                paths,
                logger,
                &UninstallOptions {
                    purge: args.purge,
                    dry_run: args.dry_run,
                },
            )?;
            Ok(0)
        }
        Command::Apply(args) => apply_command(paths, config, logger, args),
        Command::Status { json } => status::status(paths, config, logger, json),
        Command::Doctor { json } => status::doctor(paths, config, logger, json),
        Command::Init { force, dry_run } => {
            let written = apps::seed_templates(paths, force, dry_run)?;
            if written.is_empty() {
                logger.info(format!(
                    "templates already exist in {} (use --force to overwrite)",
                    paths.templates_dir().display()
                ));
            } else {
                for path in written {
                    if dry_run {
                        logger.action(format!("write template {}", path.display()));
                    } else {
                        logger.info(format!("wrote {}", path.display()));
                    }
                }
            }
            Ok(0)
        }
        Command::Render(args) => render_command(paths, config, logger, args),
        Command::Watch(args) => {
            let mut apply = args.palette.apply_options();
            apply.apps = args.apps;
            watch::watch(
                paths,
                config,
                logger,
                &WatchOptions {
                    apply,
                    once: args.once,
                    interval_ms: args.interval.unwrap_or(config.watch.interval_ms),
                },
            )
        }
        Command::Version(args) => version_command(paths, logger, args),
    }
}

fn version_command(paths: &Paths, logger: &Logger, args: VersionArgs) -> Result<i32> {
    let report = if args.check {
        match update::check(paths, &ProcessRunner) {
            Ok(report) => report,
            Err(error) => {
                if args.json {
                    let payload = serde_json::json!({
                        "name": "tarmilian",
                        "version": update::current_version(),
                        "commit": option_env!("TARMILLIAN_COMMIT"),
                        "rustc": option_env!("TARMILLIAN_RUSTC"),
                        "license": "MIT",
                        "homepage": env!("CARGO_PKG_REPOSITORY"),
                        "update": null,
                        "error": format!("{error:#}"),
                    });
                    println!("{}", serde_json::to_string_pretty(&payload)?);
                } else {
                    logger.error(format!("update check failed: {error:#}"));
                }
                return Ok(2);
            }
        }
    } else {
        update::cached(paths)
    };

    if args.json {
        let payload = serde_json::json!({
            "name": "tarmilian",
            "version": report.current,
            "commit": option_env!("TARMILLIAN_COMMIT"),
            "rustc": option_env!("TARMILLIAN_RUSTC"),
            "license": "MIT",
            "homepage": env!("CARGO_PKG_REPOSITORY"),
            "update": &report,
        });
        println!("{}", serde_json::to_string_pretty(&payload)?);
        return Ok(0);
    }

    println!("tarmilian {}", report.current);
    println!(
        "commit:   {}",
        option_env!("TARMILLIAN_COMMIT").unwrap_or("unknown")
    );
    println!(
        "rustc:    {}",
        option_env!("TARMILLIAN_RUSTC").unwrap_or("unknown")
    );
    println!("license:  MIT");
    println!("homepage: {}", env!("CARGO_PKG_REPOSITORY"));
    println!("update:   {}", update::summary(&report));
    Ok(0)
}

fn install_command(
    paths: &Paths,
    config: &Config,
    logger: &Logger,
    args: InstallArgs,
) -> Result<i32> {
    let mut apply = args.palette.apply_options();
    apply.apps = args.apps;
    apply.dry_run = args.dry_run;

    let report = install::install(
        paths,
        config,
        logger,
        &InstallOptions {
            apply,
            copy: args.copy && !args.link,
            adopt: args.adopt,
            no_hook: args.no_hook,
            write_hook: args.write_hook,
            watch_systemd: args.watch_systemd,
            force: args.force,
        },
    )?;

    if args.dry_run {
        return Ok(0);
    }

    logger.info(format!(
        "ready: {} [{}] via {} ({} app{})",
        report.palette,
        report.mode,
        report.provider,
        report.apps.len(),
        if report.apps.len() == 1 { "" } else { "s" }
    ));
    Ok(0)
}

fn apply_command(paths: &Paths, config: &Config, logger: &Logger, args: ApplyArgs) -> Result<i32> {
    let mut options = args.palette.apply_options();
    options.apps = args.apps;
    options.check = args.check;
    options.dry_run = args.dry_run;
    options.json = args.json;

    let report = install::apply(paths, config, logger, &options)?;

    if args.json {
        println!("{}", serde_json::to_string_pretty(&report)?);
        return Ok(if args.check && report.changed { 4 } else { 0 });
    }

    if args.check {
        if report.changed {
            logger.info(format!(
                "drift detected: {} would change (run `tarmilian apply`)",
                report
                    .apps
                    .iter()
                    .filter(|app| app.changed)
                    .map(|app| app.name.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            ));
            return Ok(4);
        }
        logger.info("up to date");
        return Ok(0);
    }

    if args.dry_run {
        return Ok(0);
    }

    if report.changed {
        logger.info(format!(
            "applied {} [{}] via {}",
            report.palette, report.mode, report.provider
        ));
    } else {
        logger.info(format!(
            "{} [{}] is already up to date",
            report.palette, report.mode
        ));
    }
    Ok(0)
}

fn render_command(
    paths: &Paths,
    _config: &Config,
    _logger: &Logger,
    args: RenderArgs,
) -> Result<i32> {
    let request = LoadRequest {
        provider: args
            .palette
            .provider
            .as_deref()
            .and_then(|value| detect::parse_provider(value).ok()),
        colors: args.palette.colors.clone(),
        accent: args.palette.accent.clone(),
    };
    if let Some(provider) = args.palette.provider.as_deref() {
        detect::parse_provider(provider)?;
    }

    let detection = detect::detect(paths, &request, &ProcessRunner)?;

    let source = if args.template == Path::new("-") {
        let mut buffer = String::new();
        std::io::stdin()
            .read_to_string(&mut buffer)
            .context("failed to read the template from stdin")?;
        buffer
    } else {
        fs::read_to_string(&args.template)
            .with_context(|| format!("failed to read template {}", args.template.display()))?
    };

    let context = TemplateContext::from_palette(&detection.palette, detection.kind.as_str());
    let rendered = template::render(&source, &context, args.strict)?;

    for warning in &rendered.warnings {
        eprintln!("warning: {warning}");
    }

    if let Some(out) = args.out {
        install::write_atomic(&out, &rendered.text)?;
        return Ok(0);
    }

    if args.json {
        let payload = serde_json::json!({
            "provider": detection.kind.as_str(),
            "palette": detection.palette.name,
            "mode": detection.palette.mode.as_str(),
            "output": rendered.text,
            "warnings": rendered.warnings,
        });
        println!("{}", serde_json::to_string_pretty(&payload)?);
    } else {
        print!("{}", rendered.text);
    }
    Ok(0)
}
