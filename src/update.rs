//! The on-demand "is there a newer version?" check behind `check-update`.
//!
//! It runs only when the user asks for it, reads the public list of releases (or
//! tags) of this repository and never downloads or installs anything. The request
//! is made by the system `curl`, so the crate needs no HTTP dependency.

use crate::json::{self, Value};
use std::cmp::Ordering;
use std::fmt;
use std::io::ErrorKind;
use std::process::Command;

const API: &str = "https://api.github.com/repos/chiuta/ecou-spectral-rs";
pub const RELEASES_URL: &str = "https://github.com/chiuta/ecou-spectral-rs/releases";

/// To be shown before anything is sent.
pub const NOTICE: &str = "Contactez api.github.com (GitHub), care va vedea adresa ta IP.";

#[derive(Debug, PartialEq)]
pub enum Outcome {
    /// Nothing published is newer than the running program (its version).
    UpToDate(String),
    /// The newest published version, without the leading `v`.
    Newer(String),
    NothingPublished,
}

impl fmt::Display for Outcome {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Outcome::UpToDate(version) => write!(f, "Ai cea mai nouă versiune ({version})."),
            Outcome::Newer(version) => write!(f, "Există versiunea {version}: {RELEASES_URL}"),
            Outcome::NothingPublished => {
                write!(f, "Nu există încă nicio versiune publicată: {RELEASES_URL}")
            }
        }
    }
}

#[derive(Debug, PartialEq)]
pub enum CheckError {
    /// `curl` is not installed.
    NoCurl,
    /// No answer: offline, DNS, TLS, time-out (with what `curl` said).
    Network(String),
    /// GitHub answered with something other than 200.
    Status(u16),
    BadResponse,
}

impl fmt::Display for CheckError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CheckError::NoCurl => write!(f, "Nu am găsit programul `curl` în sistem.")?,
            CheckError::Network(why) => write!(
                f,
                "Nu am putut contacta api.github.com (ești offline?): {why}"
            )?,
            CheckError::Status(code @ (403 | 429)) => write!(
                f,
                "GitHub refuză momentan cererea (HTTP {code}, probabil limita de cereri anonime)."
            )?,
            CheckError::Status(code) => write!(f, "GitHub a răspuns cu HTTP {code}.")?,
            CheckError::BadResponse => write!(f, "Răspuns neașteptat de la GitHub.")?,
        }
        write!(f, "\nVerifică manual: {RELEASES_URL}")
    }
}

pub struct Response {
    pub status: u16,
    pub body: String,
}

/// Compares `current` with what is published. `fetch` makes one HTTPS GET; the
/// program passes [`curl`].
pub fn check(
    current: &str,
    fetch: impl Fn(&str) -> Result<Response, CheckError>,
) -> Result<Outcome, CheckError> {
    let get = |list: &str| -> Result<String, CheckError> {
        match fetch(&format!("{API}/{list}"))? {
            Response { status: 200, body } => Ok(body),
            Response { status, .. } => Err(CheckError::Status(status)),
        }
    };
    let mut latest = newest(&get("releases?per_page=20")?, "tag_name")?;
    if latest.is_none() {
        latest = newest(&get("tags?per_page=30")?, "name")?;
    }
    // An unreadable `current` would count as older than any published version.
    let running = Version::parse(current);
    Ok(match latest {
        None => Outcome::NothingPublished,
        Some((version, tag)) if Some(&version) > running.as_ref() => {
            Outcome::Newer(tag.strip_prefix('v').unwrap_or(&tag).to_string())
        }
        Some(_) => Outcome::UpToDate(current.to_string()),
    })
}

/// One HTTPS GET through the system `curl`. Redirects are not followed, so no
/// other host than the one in `url` is asked.
pub fn curl(url: &str) -> Result<Response, CheckError> {
    let output = Command::new("curl")
        // `-q` has to come first: a curlrc could change the output format.
        .args(["-q", "--silent", "--show-error", "--proto", "=https"])
        .args(["--connect-timeout", "10", "--max-time", "30"])
        .args(["--header", "Accept: application/vnd.github+json"])
        .args([
            "--user-agent",
            concat!("ecou-spectral-rs/", env!("CARGO_PKG_VERSION")),
        ])
        // curl turns `\n` into a newline: the status goes on a last line of its own.
        .args(["--write-out", "\\n%{http_code}"])
        .arg(url)
        .output()
        .map_err(|error| match error.kind() {
            ErrorKind::NotFound => CheckError::NoCurl,
            _ => CheckError::Network(error.to_string()),
        })?;
    if !output.status.success() {
        let why = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return Err(CheckError::Network(why));
    }
    split_status(&String::from_utf8_lossy(&output.stdout))
}

fn split_status(stdout: &str) -> Result<Response, CheckError> {
    let (body, status) = stdout.rsplit_once('\n').ok_or(CheckError::BadResponse)?;
    Ok(Response {
        status: status.parse().map_err(|_| CheckError::BadResponse)?,
        body: body.to_string(),
    })
}

/// The highest version among the `field` values of a JSON list: `tag_name` for
/// releases (drafts skipped, pre-releases kept) or `name` for tags.
fn newest(body: &str, field: &str) -> Result<Option<(Version, String)>, CheckError> {
    let Some(Value::Array(items)) = json::parse(body) else {
        return Err(CheckError::BadResponse);
    };
    Ok(items
        .iter()
        .filter(|item| item.get("draft") != Some(&Value::Bool(true)))
        .filter_map(|item| {
            let tag = item.get(field)?.as_str()?;
            Some((Version::parse(tag)?, tag.to_string()))
        })
        .max_by(|a, b| a.0.cmp(&b.0)))
}

/// A semantic version, read from a tag shaped like `v?<digit>…`.
#[derive(Debug)]
struct Version {
    core: Vec<u64>,
    pre: Vec<Identifier>,
}

// The variant order matters: numeric identifiers sort before alphanumeric ones.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Identifier {
    Number(u64),
    Text(String),
}

impl Version {
    fn parse(tag: &str) -> Option<Version> {
        let text = tag.strip_prefix('v').unwrap_or(tag);
        if !text.starts_with(|c: char| c.is_ascii_digit()) {
            return None;
        }
        let text = text
            .split_once('+')
            .map_or(text, |(version, _build)| version);
        let (core, pre) = match text.split_once('-') {
            Some((core, pre)) => (core, Some(pre)),
            None => (text, None),
        };
        let core = core.split('.').map(number).collect::<Option<_>>()?;
        let pre = match pre {
            Some(pre) => pre.split('.').map(identifier).collect::<Option<_>>()?,
            None => Vec::new(),
        };
        Some(Version { core, pre })
    }
}

fn number(digits: &str) -> Option<u64> {
    // `str::parse` alone would also accept "+1".
    if !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    digits.parse().ok()
}

fn identifier(part: &str) -> Option<Identifier> {
    if part.is_empty() || !part.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-') {
        return None;
    }
    Some(number(part).map_or_else(|| Identifier::Text(part.to_string()), Identifier::Number))
}

impl Ord for Version {
    fn cmp(&self, other: &Self) -> Ordering {
        let width = self.core.len().max(other.core.len());
        let padded = |v: &Version| {
            (0..width)
                .map(|i| v.core.get(i).copied().unwrap_or(0))
                .collect::<Vec<_>>()
        };
        padded(self)
            .cmp(&padded(other))
            // A release is newer than any of its pre-releases.
            .then_with(|| self.pre.is_empty().cmp(&other.pre.is_empty()))
            .then_with(|| self.pre.cmp(&other.pre))
    }
}

impl PartialOrd for Version {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl PartialEq for Version {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

impl Eq for Version {}

#[cfg(test)]
mod tests {
    use super::*;

    /// Trimmed from GitHub's answer; the notes quote a tag that must not count.
    const RELEASES: &str = r#"[
      {"tag_name": "engine-v9.0.0", "draft": false, "prerelease": false, "body": null},
      {"tag_name": "v0.3.0", "draft": true, "prerelease": false},
      {"tag_name": "v0.2.0-alpha.9", "draft": false, "prerelease": true},
      {"tag_name": "v0.2.0-alpha.10", "draft": false, "prerelease": true,
       "body": "Notes: {\"tag_name\": \"v9.9.9\"}", "author": {"login": "x"}, "assets": []},
      {"tag_name": "v0.1.0", "draft": false, "prerelease": true}
    ]"#;

    const TAGS: &str = r#"[
      {"name": "engine-v9.0.0", "commit": {"sha": "1111111"}},
      {"name": "v0.1.0", "commit": {"sha": "2222222"}},
      {"name": "v0.2.0", "commit": {"sha": "3333333"}}
    ]"#;

    /// A stand-in for `curl`: no test touches the network.
    fn answers(
        releases: &'static str,
        tags: &'static str,
    ) -> impl Fn(&str) -> Result<Response, CheckError> {
        move |url| {
            let body = match url.strip_prefix(API) {
                Some("/releases?per_page=20") => releases,
                Some("/tags?per_page=30") => tags,
                _ => panic!("unexpected URL {url}"),
            };
            Ok(Response {
                status: 200,
                body: body.to_string(),
            })
        }
    }

    fn version(tag: &str) -> Version {
        Version::parse(tag).expect(tag)
    }

    fn newer(version: &str) -> Result<Outcome, CheckError> {
        Ok(Outcome::Newer(version.to_string()))
    }

    fn up_to_date(version: &str) -> Result<Outcome, CheckError> {
        Ok(Outcome::UpToDate(version.to_string()))
    }

    #[test]
    fn versions_order_as_semver() {
        let ascending = [
            "0.1.0",
            "v0.1.1",
            "0.9.0",
            "0.10.0",
            "v1.0.0-alpha",
            "1.0.0-alpha.1",
            "1.0.0-alpha.9",
            "1.0.0-alpha.10",
            "1.0.0-alpha.beta",
            "1.0.0-beta",
            "1.0.0-rc.1",
            "1.0.0",
            "v2.0.0",
        ];
        for pair in ascending.windows(2) {
            assert!(version(pair[0]) < version(pair[1]), "{pair:?}");
        }
        assert_eq!(version("v1.2"), version("1.2.0+build.7"));
    }

    #[test]
    fn other_tags_are_not_versions() {
        for tag in [
            "",
            "v",
            "latest",
            "engine-v9.0.0",
            "release-2",
            "V1.0.0",
            "1..0",
            "1.0.0-",
            "1.x",
            "+1.0",
        ] {
            assert!(Version::parse(tag).is_none(), "{tag:?}");
        }
    }

    #[test]
    fn releases_count_pre_releases_but_not_drafts() {
        // The tag list has a higher 0.2.0, but releases exist, so it is not read.
        let check = |current| check(current, answers(RELEASES, TAGS));
        assert_eq!(check("0.1.1"), newer("0.2.0-alpha.10"));
        assert_eq!(check("0.2.0-alpha.10"), up_to_date("0.2.0-alpha.10"));
        assert_eq!(check("0.2.0"), up_to_date("0.2.0"));
    }

    #[test]
    fn tags_are_the_fallback_without_releases() {
        assert_eq!(check("0.1.1", answers("[]", TAGS)), newer("0.2.0"));
        assert_eq!(check("0.2.0", answers("[]", TAGS)), up_to_date("0.2.0"));
        assert_eq!(
            check("0.1.1", answers("[]", "[]")),
            Ok(Outcome::NothingPublished)
        );
    }

    #[test]
    fn failures_are_errors_not_answers() {
        for body in ["<html></html>", r#"{"message": "Not Found"}"#, "[", ""] {
            assert_eq!(
                check("0.1.1", answers(body, "[]")),
                Err(CheckError::BadResponse),
                "{body:?}"
            );
        }
        let limited = |_: &str| {
            Ok(Response {
                status: 403,
                body: "{}".to_string(),
            })
        };
        assert_eq!(check("0.1.1", limited), Err(CheckError::Status(403)));
        let offline = |_: &str| Err(CheckError::Network("no route".to_string()));
        assert_eq!(
            check("0.1.1", offline),
            Err(CheckError::Network("no route".to_string()))
        );
    }

    #[test]
    fn status_is_read_from_the_last_line() {
        let response = split_status("[\n]\n\n200").ok().unwrap();
        assert_eq!((response.status, response.body.as_str()), (200, "[\n]\n"));
        assert!(split_status("200").is_err());
        assert!(split_status("[]\nabc").is_err());
    }

    #[test]
    fn messages_point_at_the_releases_page() {
        assert_eq!(
            Outcome::Newer("0.2.0".to_string()).to_string(),
            "Există versiunea 0.2.0: https://github.com/chiuta/ecou-spectral-rs/releases"
        );
        assert_eq!(
            Outcome::UpToDate("0.1.1".to_string()).to_string(),
            "Ai cea mai nouă versiune (0.1.1)."
        );
        for error in [
            CheckError::NoCurl,
            CheckError::Network("x".to_string()),
            CheckError::Status(500),
            CheckError::BadResponse,
        ] {
            assert!(error.to_string().ends_with(RELEASES_URL), "{error:?}");
        }
    }
}
