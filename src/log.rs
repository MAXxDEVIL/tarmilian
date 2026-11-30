//! Human output on stderr plus an append-only log file under the state dir.

use std::fs::OpenOptions;
use std::io::Write;
use std::path::{Path, PathBuf};

#[derive(Debug)]
pub struct Logger {
    file: Option<PathBuf>,
    quiet: bool,
    verbose: u8,
}

impl Logger {
    pub fn new(file: Option<PathBuf>, quiet: bool, verbose: u8) -> Self {
        if let Some(path) = &file {
            if let Some(parent) = path.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
        }
        Self {
            file,
            quiet,
            verbose,
        }
    }

    fn stamp(&self) -> String {
        crate::clock::now().iso()
    }

    fn write_file(&self, level: &str, message: &str) {
        let Some(path) = &self.file else {
            return;
        };
        if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(path) {
            let _ = writeln!(file, "{} {level:<5} {message}", self.stamp());
        }
    }

    pub fn info(&self, message: impl AsRef<str>) {
        let message = message.as_ref();
        self.write_file("info", message);
        if !self.quiet {
            eprintln!("{message}");
        }
    }

    pub fn warn(&self, message: impl AsRef<str>) {
        let message = message.as_ref();
        self.write_file("warn", message);
        if !self.quiet {
            eprintln!("warning: {message}");
        }
    }

    pub fn error(&self, message: impl AsRef<str>) {
        let message = message.as_ref();
        self.write_file("error", message);
        eprintln!("error: {message}");
    }

    /// Only shown when the user asked for more detail.
    pub fn detail(&self, message: impl AsRef<str>) {
        let message = message.as_ref();
        self.write_file("debug", message);
        if !self.quiet && self.verbose > 0 {
            eprintln!("{message}");
        }
    }

    pub fn action(&self, message: impl AsRef<str>) {
        let message = message.as_ref();
        self.write_file("plan", message);
        if !self.quiet {
            eprintln!("would {message}");
        }
    }

    pub fn path(&self) -> Option<&Path> {
        self.file.as_deref()
    }
}
