//! `tarmilian watch`: re-apply whenever the palette or its rendering changes.
//!
//! Polling a few small files is cheap, works for every provider (including
//! GNOME's `gsettings`), and needs no platform-specific watcher.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::sleep;
use std::time::Duration;

use anyhow::{Context, Result};

use crate::config::Config;
use crate::install::{self, ApplyOptions};
use crate::log::Logger;
use crate::paths::Paths;

#[derive(Clone, Debug)]
pub struct WatchOptions {
    pub apply: ApplyOptions,
    pub once: bool,
    pub interval_ms: u64,
}

pub fn watch(
    paths: &Paths,
    config: &Config,
    logger: &Logger,
    options: &WatchOptions,
) -> Result<i32> {
    let stop = Arc::new(AtomicBool::new(false));
    for signal in [signal_hook::consts::SIGINT, signal_hook::consts::SIGTERM] {
        signal_hook::flag::register(signal, Arc::clone(&stop))
            .context("failed to install a signal handler")?;
    }

    let mut last: Option<String> = None;
    let mut first = true;
    let mut failed = false;

    if !options.once {
        logger.info(format!(
            "watching for palette changes every {} ms (Ctrl-C to stop)",
            options.interval_ms
        ));
    }

    while !stop.load(Ordering::Relaxed) {
        let result = (|| -> Result<bool> {
            let fingerprint = install::fingerprint(paths, config, &options.apply)?;
            if !first && last.as_deref() == Some(fingerprint.as_str()) {
                return Ok(false);
            }
            let report = install::apply(paths, config, logger, &options.apply)?;
            last = Some(fingerprint);
            if first {
                logger.info(format!(
                    "watching {} via {} ({} [{}])",
                    report.palette, report.provider, report.palette, report.mode
                ));
            } else {
                logger.info(format!(
                    "palette changed: re-applied {} [{}]",
                    report.palette, report.mode
                ));
            }
            Ok(true)
        })();

        match result {
            Ok(_) => failed = false,
            Err(error) => {
                failed = true;
                logger.error(format!("{error:#}"));
            }
        }
        first = false;

        if options.once {
            break;
        }
        sleep(Duration::from_millis(options.interval_ms.max(100)));
    }

    if !options.once {
        logger.info("stopped watching.");
    }
    Ok(if options.once && failed { 2 } else { 0 })
}
