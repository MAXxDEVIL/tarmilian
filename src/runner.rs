//! Small command runner abstraction so desktop providers can be tested
//! without the real desktop installed.

use std::collections::HashMap;
use std::process::Command;

use anyhow::{Context, Result, bail};

pub trait CommandRunner {
    fn output(&self, program: &str, args: &[&str]) -> Result<String>;
}

#[derive(Debug, Default)]
pub struct ProcessRunner;

impl CommandRunner for ProcessRunner {
    fn output(&self, program: &str, args: &[&str]) -> Result<String> {
        let output = Command::new(program)
            .args(args)
            .output()
            .with_context(|| format!("failed to run {program}"))?;
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            bail!("{program} exited with {}: {}", output.status, stderr.trim());
        }
        Ok(String::from_utf8_lossy(&output.stdout).into_owned())
    }
}

/// A runner backed by a table of canned process output, for tests.
#[derive(Debug, Default)]
pub struct MockRunner {
    outputs: HashMap<(String, Vec<String>), String>,
}

impl MockRunner {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with(mut self, program: &str, args: &[&str], output: &str) -> Self {
        self.outputs.insert(
            (
                program.to_string(),
                args.iter().map(|arg| (*arg).to_string()).collect(),
            ),
            output.to_string(),
        );
        self
    }
}

impl CommandRunner for MockRunner {
    fn output(&self, program: &str, args: &[&str]) -> Result<String> {
        let key = (
            program.to_string(),
            args.iter()
                .map(|arg| (*arg).to_string())
                .collect::<Vec<_>>(),
        );
        self.outputs
            .get(&key)
            .cloned()
            .with_context(|| format!("no canned output for {program} {args:?}"))
    }
}
