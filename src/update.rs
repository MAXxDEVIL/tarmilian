//! Opt-in check for newer GitHub releases.
//!
//! Nothing here runs during `install`, `apply`, `status` or `watch`. Only
//! `tarmilian version --check` performs a network request; the result is cached
//! in the state directory so `status` can mention it without surprising the
//! user with an outbound connection.

use std::fs;

use anyhow::{Context, Result, bail};
use semver::Version;
use serde::{Deserialize, Serialize};

use crate::clock::{self, from_unix};
use crate::install::write_atomic;
use crate::paths::Paths;
use crate::runner::CommandRunner;

const REPOSITORY: &str = "MAXxDEVIL/tarmilian";
const RELEASES_API: &str = "https://api.github.com/repos/MAXxDEVIL/tarmilian/releases/latest";
const CACHE_TTL_SECS: i64 = 24 * 60 * 60;
const CONNECT_TIMEOUT_SECS: &str = "4";
const TOTAL_TIMEOUT_SECS: &str = "6";

#[derive(Debug, Clone, Serialize, Deserialize)]
struct GithubRelease {
    tag_name: String,
    #[serde(default)]
    html_url: Option<String>,
    #[serde(default)]
    published_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Cache {
    checked_at: i64,
    latest: String,
    #[serde(default)]
    url: Option<String>,
    #[serde(default)]
    published_at: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Source {
    /// No check has been run yet.
    Unchecked,
    /// A previous check was read from disk. No request was made.
    Cache,
    /// The result came from this invocation.
    Network,
}

#[derive(Clone, Debug, Serialize)]
pub struct Report {
    pub current: String,
    pub latest: Option<String>,
    pub url: Option<String>,
    pub published_at: Option<String>,
    pub update_available: bool,
    pub checked_at: Option<String>,
    pub checked_at_unix: Option<i64>,
    pub stale: bool,
    pub source: Source,
}

pub fn current_version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

/// A one-line description used by `version` and `status`.
pub fn summary(report: &Report) -> String {
    let Some(latest) = &report.latest else {
        return "not checked (run `tarmilian version --check`)".to_string();
    };

    let mut text = if report.update_available {
        format!("{latest} available")
    } else {
        "up to date".to_string()
    };

    if report.update_available {
        if let Some(url) = &report.url {
            text.push_str(&format!(" — {url}"));
        }
    }

    if let Some(checked) = &report.checked_at {
        if report.stale {
            text.push_str(&format!(
                " (cached {checked}; run `tarmilian version --check` again)"
            ));
        } else {
            text.push_str(&format!(" (checked {checked})"));
        }
    }
    text
}

/// Read the cached result, if any. Never touches the network.
pub fn cached(paths: &Paths) -> Report {
    match read_cache(paths) {
        Some(cache) => Report {
            current: current_version().to_string(),
            latest: Some(cache.latest.clone()),
            url: cache.url,
            published_at: cache.published_at,
            update_available: is_newer(&cache.latest, current_version()),
            checked_at: Some(from_unix(cache.checked_at).iso()),
            checked_at_unix: Some(cache.checked_at),
            stale: !fresh(cache.checked_at),
            source: Source::Cache,
        },
        None => Report {
            current: current_version().to_string(),
            latest: None,
            url: None,
            published_at: None,
            update_available: false,
            checked_at: None,
            checked_at_unix: None,
            stale: false,
            source: Source::Unchecked,
        },
    }
}

/// Ask the GitHub API for the latest release and refresh the cache.
pub fn check(paths: &Paths, runner: &dyn CommandRunner) -> Result<Report> {
    let release = fetch(runner)?;
    let tag = release.tag_name.trim().to_string();
    let latest = parse_version(&tag)
        .with_context(|| format!("the latest release tag {tag:?} is not a version"))?;
    let current =
        Version::parse(current_version()).expect("CARGO_PKG_VERSION is a semantic version");
    let checked_at = clock::now_secs();

    let cache = Cache {
        checked_at,
        latest: latest.to_string(),
        url: release.html_url.or_else(|| {
            Some(format!(
                "https://github.com/{REPOSITORY}/releases/tag/{tag}"
            ))
        }),
        published_at: release.published_at,
    };
    write_cache(paths, &cache)?;

    Ok(Report {
        current: current_version().to_string(),
        latest: Some(cache.latest.clone()),
        url: cache.url,
        published_at: cache.published_at,
        update_available: latest > current,
        checked_at: Some(from_unix(checked_at).iso()),
        checked_at_unix: Some(checked_at),
        stale: false,
        source: Source::Network,
    })
}

fn read_cache(paths: &Paths) -> Option<Cache> {
    let text = fs::read_to_string(paths.update_cache_file()).ok()?;
    let cache: Cache = serde_json::from_str(&text).ok()?;
    if cache.latest.trim().is_empty() || cache.checked_at <= 0 {
        return None;
    }
    Some(cache)
}

fn write_cache(paths: &Paths, cache: &Cache) -> Result<()> {
    let json = serde_json::to_string_pretty(cache)?;
    write_atomic(&paths.update_cache_file(), &(json + "\n"))
}

fn fetch(runner: &dyn CommandRunner) -> Result<GithubRelease> {
    let user_agent = format!("tarmilian/{}", current_version());
    let curl = curl_arguments(&user_agent);
    match run(runner, "curl", &curl) {
        Ok(body) => parse_release(&body),
        Err(curl_error) => {
            let wget = wget_arguments(&user_agent);
            match run(runner, "wget", &wget) {
                Ok(body) => parse_release(&body),
                Err(wget_error) => bail!(
                    "could not query {RELEASES_API}: curl: {curl_error:#}; wget: {wget_error:#}"
                ),
            }
        }
    }
}

fn run(runner: &dyn CommandRunner, program: &str, args: &[String]) -> Result<String> {
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    runner.output(program, &args)
}

fn curl_arguments(user_agent: &str) -> Vec<String> {
    [
        "--silent",
        "--show-error",
        "--fail",
        "--location",
        "--connect-timeout",
        CONNECT_TIMEOUT_SECS,
        "--max-time",
        TOTAL_TIMEOUT_SECS,
        "--header",
        "Accept: application/vnd.github+json",
        "--header",
        &format!("User-Agent: {user_agent}"),
        RELEASES_API,
    ]
    .iter()
    .map(|value| (*value).to_string())
    .collect()
}

fn wget_arguments(user_agent: &str) -> Vec<String> {
    [
        "--quiet",
        "--tries=1",
        "--timeout=6",
        "--header=Accept: application/vnd.github+json",
        &format!("--header=User-Agent: {user_agent}"),
        "-O",
        "-",
        RELEASES_API,
    ]
    .iter()
    .map(|value| (*value).to_string())
    .collect()
}

fn parse_release(body: &str) -> Result<GithubRelease> {
    let release: GithubRelease =
        serde_json::from_str(body).context("GitHub returned an unexpected release payload")?;
    if release.tag_name.trim().is_empty() {
        bail!("GitHub returned a release without a tag name");
    }
    Ok(release)
}

fn parse_version(text: &str) -> Option<Version> {
    Version::parse(text.trim().trim_start_matches('v')).ok()
}

fn is_newer(latest: &str, current: &str) -> bool {
    match (parse_version(latest), parse_version(current)) {
        (Some(latest), Some(current)) => latest > current,
        _ => false,
    }
}

fn fresh(checked_at: i64) -> bool {
    let now = clock::now_secs();
    checked_at <= now && now - checked_at < CACHE_TTL_SECS
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::runner::MockRunner;
    use tempfile::TempDir;

    #[test]
    fn compares_semver_tags() {
        assert!(is_newer("v0.2.0", "0.1.0"));
        assert!(is_newer("1.0.0", "0.99.9"));
        assert!(!is_newer("v0.1.0", "0.1.0"));
        // A pre-release sorts before its final release.
        assert!(!is_newer("0.1.0-beta.1", "0.1.0"));
        assert!(is_newer("0.1.0", "0.1.0-beta.1"));
        assert!(!is_newer("not-a-version", "0.1.0"));
    }

    #[test]
    fn cache_round_trips_and_is_marked_stale() {
        let temp = TempDir::new().unwrap();
        let paths = Paths::with_root(temp.path());
        let now = clock::now_secs();
        write_cache(
            &paths,
            &Cache {
                checked_at: now,
                latest: "99.0.0".to_string(),
                url: Some("https://example.test/release".to_string()),
                published_at: None,
            },
        )
        .unwrap();

        let report = cached(&paths);
        assert_eq!(report.current, current_version());
        assert_eq!(report.latest.as_deref(), Some("99.0.0"));
        assert!(report.update_available);
        assert_eq!(report.source, Source::Cache);
        assert!(!report.stale);

        write_cache(
            &paths,
            &Cache {
                checked_at: now - CACHE_TTL_SECS - 1,
                latest: "0.1.0".to_string(),
                url: None,
                published_at: None,
            },
        )
        .unwrap();
        assert!(cached(&paths).stale);
    }

    #[test]
    fn check_uses_the_runner_and_refreshes_the_cache() {
        let temp = TempDir::new().unwrap();
        let paths = Paths::with_root(temp.path());
        let user_agent = format!("tarmilian/{}", current_version());
        let args = curl_arguments(&user_agent);
        let refs: Vec<&str> = args.iter().map(String::as_str).collect();
        let runner = MockRunner::new().with(
            "curl",
            &refs,
            r#"{"tag_name":"v99.0.0","html_url":"https://example.test/tarmilian-99"}"#,
        );

        let report = check(&paths, &runner).unwrap();
        assert!(report.update_available);
        assert_eq!(report.latest.as_deref(), Some("99.0.0"));
        assert_eq!(report.source, Source::Network);
        assert!(!report.stale);
        assert_eq!(
            report.url.as_deref(),
            Some("https://example.test/tarmilian-99")
        );

        let cached = cached(&paths);
        assert_eq!(cached.latest.as_deref(), Some("99.0.0"));
        assert_eq!(cached.source, Source::Cache);
        assert!(cached.update_available);
    }

    #[test]
    fn unchecked_report_has_no_network_fallbacks() {
        let temp = TempDir::new().unwrap();
        let paths = Paths::with_root(temp.path());
        let report = cached(&paths);
        assert_eq!(report.source, Source::Unchecked);
        assert!(report.latest.is_none());
        assert!(summary(&report).contains("not checked"));
    }
}
