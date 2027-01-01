// SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial

use crate::output::spinner::{Spinner, Style};
use crate::output::{brand_bold, ok_bold, println_safe, warn_bold};
use std::io::Read;
use std::path::PathBuf;
use std::process::Stdio;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::time::{Duration, Instant};

const GITHUB_API_URL: &str =
    "https://api.github.com/repos/oxyzenQ-systems/cosmostrix/releases/latest";
const RELEASES_URL: &str = "https://github.com/oxyzenQ-systems/cosmostrix/releases/latest";

/// NIGHT-hunter-7 (owner hunt 2026-09-05): error when no HTTP fetcher is
/// installed. Actionable on purpose — names both accepted tools AND the
/// manual URL, so a curl-less system (Alpine/busybox, minimal containers,
/// older Windows, hardened distros) never hits a dead end.
const NO_FETCHER_MSG: &str = "neither curl nor wget is available on PATH; install either via your package manager, or check the latest release manually at https://github.com/oxyzenQ-systems/cosmostrix/releases/latest";

/// Canonical GitHub API URL for update checks (exposed for metadata tests).
#[cfg(test)]
pub(crate) const CANONICAL_GITHUB_API_URL: &str = GITHUB_API_URL;

/// Canonical releases URL (exposed for metadata tests).
#[cfg(test)]
pub(crate) const CANONICAL_RELEASES_URL: &str = RELEASES_URL;

/// Canonical no-fetcher error (exposed for metadata tests).
#[cfg(test)]
pub(crate) const CANONICAL_NO_FETCHER_MSG: &str = NO_FETCHER_MSG;

#[derive(Debug, PartialEq, Eq)]
enum UpdateStatus {
    UpToDate,
    UpdateAvailable,
    CurrentIsNewer,
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
struct SemVer {
    major: u64,
    minor: u64,
    patch: u64,
}

impl SemVer {
    fn parse(version: &str) -> Option<Self> {
        let version = version.trim();
        let version = version.strip_prefix('v').unwrap_or(version);
        let version = version
            .split_once('-')
            .map_or(version, |(stable, _)| stable);
        let mut parts = version.split('.');
        let major = parts.next()?.parse().ok()?;
        let minor = parts.next()?.parse().ok()?;
        let patch = parts.next()?.parse().ok()?;
        if parts.next().is_some() {
            return None;
        }
        Some(Self {
            major,
            minor,
            patch,
        })
    }
}

fn normalize_version(version: &str) -> String {
    let version = version.trim();
    if version.starts_with('v') {
        version.to_string()
    } else {
        format!("v{version}")
    }
}

fn compare_versions(current: &str, latest: &str) -> UpdateStatus {
    match (SemVer::parse(current), SemVer::parse(latest)) {
        (Some(current), Some(latest)) if current == latest => UpdateStatus::UpToDate,
        (Some(current), Some(latest)) if current > latest => UpdateStatus::CurrentIsNewer,
        _ => UpdateStatus::UpdateAvailable,
    }
}

fn extract_tag_name(json: &str) -> Option<String> {
    let key = "\"tag_name\"";
    let rest = json.get(json.find(key)? + key.len()..)?;
    let rest = rest.trim_start().strip_prefix(':')?.trim_start();
    let rest = rest.strip_prefix('"')?;
    let end = rest.find('"')?;
    Some(rest[..end].to_string())
}

fn curl_failure(code: i32) -> &'static str {
    match code {
        6 => "DNS resolution failed",
        7 => "connection refused",
        28 => "network request timed out",
        35 => "SSL/TLS handshake failed",
        _ => "network request failed",
    }
}

/// GNU wget exit classes: 8 = the server responded 4xx/5xx (wget with
/// `-O -` only exits 0 on success responses), 4 = network failure.
/// busybox wget (Alpine) collapses every failure to 1 — the generic
/// arm keeps the message accurate for both implementations.
fn wget_failure(code: i32) -> &'static str {
    match code {
        8 => "GitHub API returned an unexpected error",
        _ => "network request failed",
    }
}

fn http_failure(code: u16) -> &'static str {
    match code {
        403 => "GitHub API request was rate-limited or forbidden",
        404 => "no latest GitHub release found for oxyzenQ-systems/cosmostrix",
        _ => "GitHub API returned an unexpected error",
    }
}

/// curl argv for the release check. `--disable` rides first on purpose:
/// as the first argument it stops curl from reading `~/.curlrc` (or
/// `$CURL_HOME/.curlrc`), so a `url`, `output` or `insecure` line in a
/// hostile rc file cannot add a second request, redirect the body or
/// switch TLS verification off. The `--write-out "\n%{http_code}"`
/// suffix appends the HTTP status as a final line so non-200 responses
/// are classified exactly (rate-limit 403, no-release 404).
fn curl_args() -> [&'static str; 11] {
    [
        "--disable",
        "--silent",
        "--max-time",
        "15",
        "--header",
        "Accept: application/vnd.github+json",
        "--header",
        "User-Agent: cosmostrix",
        "--write-out",
        "\n%{http_code}",
        GITHUB_API_URL,
    ]
}

/// wget argv for the release check — the NIGHT-hunter-7 fallback for
/// systems without curl. Flag set is the intersection of GNU wget and
/// busybox wget so Alpine/containers work unchanged: `-q` silent,
/// `-O -` body to stdout, `-T 15` network timeout.
///
/// Two bounds live outside the argv. The child runs with `WGETRC`
/// pointing at an empty owner-only file (see [`empty_wgetrc`]) so
/// `~/.wgetrc` cannot add headers, URLs or `check_certificate = off`;
/// and the parent kills the child at [`FETCH_TOTAL_CAP`], which covers
/// GNU wget's default retry loop (`--tries`/`--waitretry` are NOT
/// busybox-portable, so the cap cannot be expressed with portable flags).
fn wget_args() -> [&'static str; 10] {
    [
        "-q",
        "-O",
        "-",
        "-T",
        "15",
        "--header",
        "Accept: application/vnd.github+json",
        "--header",
        "User-Agent: cosmostrix",
        GITHUB_API_URL,
    ]
}

/// Response cap for the release check. GitHub's release document is a
/// few KiB; 1 MiB leaves room for a long release body without letting a
/// hostile peer buffer unbounded data in memory.
const MAX_RESPONSE_BYTES: u64 = 1 << 20;

/// Hard wall-clock cap on one fetcher child, on top of the tool's own
/// network timeout: curl stops at `--max-time 15`, and the cap also ends
/// a wget that keeps retrying or a child that ignores its flags.
const FETCH_TOTAL_CAP: Duration = Duration::from_secs(20);

/// Longest release tag the report shows.
const MAX_TAG_LEN: usize = 64;

const RESPONSE_TOO_LARGE_MSG: &str = "GitHub API response exceeded the 1 MiB size cap";

/// Why a fetcher child produced no usable body.
#[derive(Debug)]
enum FetchError {
    /// The tool is not installed on this machine.
    NotFound,
    /// The child was still running at the total-time cap and was killed.
    TimedOut,
    /// The child produced more than `MAX_RESPONSE_BYTES`.
    Oversized,
    /// The child could not be spawned or its stdout could not be read.
    Spawn(std::io::Error),
    /// The child exited on its own with a non-zero status.
    Failed(i32),
}

/// Run one fetcher child and return what it wrote to stdout, bounded on
/// both axes: at most `MAX_RESPONSE_BYTES` are kept (the child is killed
/// as soon as it crosses the cap) and the child is killed at `cap`
/// whatever it is doing. `extra_env` adds one variable to the child's
/// environment; stderr is discarded (the exit status carries the
/// failure class).
fn run_tool_capped(
    tool: &str,
    args: &[&str],
    extra_env: Option<(&str, &str)>,
    cap: Duration,
) -> Result<Vec<u8>, FetchError> {
    let spawn_error = |e: std::io::Error| {
        if e.kind() == std::io::ErrorKind::NotFound {
            FetchError::NotFound
        } else {
            FetchError::Spawn(e)
        }
    };
    // Spelled std::process::Command on purpose: the scope census pins the
    // child-process sites by that pattern, and this is one of them.
    let mut command = std::process::Command::new(tool);
    command
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    if let Some((key, value)) = extra_env {
        command.env(key, value);
    }
    let mut child = command.spawn().map_err(spawn_error)?;
    let pipe = child.stdout.take().ok_or_else(|| {
        FetchError::Spawn(std::io::Error::other("fetcher stdout was not captured"))
    })?;

    // The reader owns the pipe and the watchdog owns the child; the two
    // never share a handle. One byte past the cap is read so an
    // oversized response is told apart from one that ends at the limit.
    let oversized = Arc::new(AtomicBool::new(false));
    let reader_flag = Arc::clone(&oversized);
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let mut buffer = Vec::new();
        let _ = pipe.take(MAX_RESPONSE_BYTES + 1).read_to_end(&mut buffer);
        if buffer.len() as u64 > MAX_RESPONSE_BYTES {
            reader_flag.store(true, Ordering::Release);
        }
        let _ = tx.send(buffer);
    });

    let started = Instant::now();
    let watchdog_flag = Arc::clone(&oversized);
    let watchdog = std::thread::spawn(move || {
        loop {
            match child.try_wait() {
                Ok(Some(status)) => return Some(status),
                Ok(None) => {}
                Err(_) => return None,
            }
            if watchdog_flag.load(Ordering::Acquire) || started.elapsed() >= cap {
                let _ = child.kill();
                let _ = child.wait();
                return None;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
    });

    // The reader ends at EOF, which follows the child's exit or kill.
    // The extra two seconds only bound a pipe that a grandchild keeps
    // open; the verdict is the watchdog's either way.
    let stdout = rx
        .recv_timeout(cap + Duration::from_secs(2))
        .unwrap_or_default();
    let status = watchdog.join().unwrap_or(None);
    if oversized.load(Ordering::Acquire) {
        return Err(FetchError::Oversized);
    }
    match status {
        None => Err(FetchError::TimedOut),
        Some(status) if status.success() => Ok(stdout),
        Some(status) => Err(FetchError::Failed(status.code().unwrap_or(-1))),
    }
}

/// An empty, owner-only file for wget to use as its `WGETRC`. GNU wget
/// makes `WGETRC` mandatory reading: a path it cannot access ends the
/// run (`/dev/null` is refused as "Permission denied", a missing path as
/// "No such file or directory" — both verified on wget 1.25), so a real
/// empty file is the one reliable way to keep `~/.wgetrc` out of the
/// request. The caller removes the file after the fetch.
fn empty_wgetrc() -> Result<PathBuf, FetchError> {
    use std::sync::atomic::{AtomicU32, Ordering as AtomicOrdering};
    static COUNTER: AtomicU32 = AtomicU32::new(0);
    let nonce = (std::process::id() as u128) << 96
        ^ (COUNTER.fetch_add(1, AtomicOrdering::Relaxed) as u128) << 64
        ^ Instant::now().elapsed().as_nanos();
    let path = std::env::temp_dir().join(format!("cosmostrix-wgetrc-{nonce:x}"));
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    // Owner-only on unix: a wgetrc other users may write is a wgetrc
    // other users may poison.
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    options.open(&path).map_err(FetchError::Spawn)?;
    Ok(path)
}

/// Run one fetcher child under the production cap.
fn run_tool(
    tool: &str,
    args: &[&str],
    extra_env: Option<(&str, &str)>,
) -> Result<Vec<u8>, FetchError> {
    run_tool_capped(tool, args, extra_env, FETCH_TOTAL_CAP)
}

/// The release tag as the report shows it: the numeric core GitHub
/// publishes (`v100.4.0`), plus a pre-release suffix only when the
/// suffix is plain version characters. Anything else — control bytes,
/// escape sequences, a tag that is not a version — is dropped or the
/// whole tag is refused, so the network-supplied string that reaches
/// the terminal is always `v<digits>.<digits>.<digits>` at heart.
fn display_tag(tag: &str) -> Option<String> {
    let version = SemVer::parse(tag)?;
    let core = format!("v{}.{}.{}", version.major, version.minor, version.patch);
    let suffix = tag
        .trim()
        .trim_start_matches('v')
        .split_once('-')
        .map_or("", |(_, suffix)| suffix);
    let mut shown = core.clone();
    if !suffix.is_empty()
        && core.len() + 1 + suffix.len() <= MAX_TAG_LEN
        && suffix
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '+' | '_'))
    {
        shown.push('-');
        shown.push_str(suffix);
    }
    Some(shown)
}

/// Parse the curl stdout (body + trailing status line) and return the
/// release JSON body. No reporting — the caller owns the user-facing
/// output once the fetch window closes.
fn curl_body(stdout: &[u8]) -> Result<String, String> {
    let raw = String::from_utf8(stdout.to_vec())
        .map_err(|_| "response was not valid UTF-8".to_string())?;
    let (body, status) = raw
        .rsplit_once('\n')
        .ok_or_else(|| "GitHub API response was malformed".to_string())?;
    let status = status.trim().parse::<u16>().unwrap_or(0);
    if status != 200 {
        return Err(http_failure(status).to_string());
    }

    Ok(body.to_string())
}

/// Compare `current_version` against the latest release tag in `body`
/// and print the user-facing update report.
///
/// Output shape law (night-cafe-3, owner parity directive 2026-11-13):
/// the report rides the zelynic update-check shape FIELD FOR FIELD —
/// the sibling prints `━━━ zelynic Update Check ━━━` in bold brand
/// purple, one blank line, then its `  {:<11} {}` field rows with
/// UNCOLORED labels, ending on the Source line (no usage pointer).
/// cosmostrix previously printed a bare `cosmostrix update check`
/// title with grey labels and a trailing usage note — a different
/// shape from the sibling on every line. The banner and the field
/// rows come from the shared report canon (`banner_line` /
/// `field_line`), so this surface cannot drift from the restyled
/// diagnostics reports; the Status verdict keeps the semantic tier —
/// bold ok green for a current install, bold warning yellow when an
/// update is available, plain text when the install is newer than the
/// latest release (a development build ahead of the tag is neither
/// verdict) — the exact verdict grammar the sibling's update check
/// uses.
fn report_update_status(current_version: &str, body: &str) -> Result<(), String> {
    let latest_tag = extract_tag_name(body)
        .ok_or_else(|| "could not parse latest release tag from GitHub response".to_string())?;
    // The tag arrives over the network: only its shape-checked form is
    // compared and printed (night-oQs-1).
    let latest_tag = display_tag(&latest_tag)
        .ok_or_else(|| "latest release tag on GitHub is not a version tag".to_string())?;
    let status = match compare_versions(current_version, &latest_tag) {
        UpdateStatus::UpToDate => ok_bold("up to date"),
        UpdateStatus::UpdateAvailable => warn_bold("update available"),
        UpdateStatus::CurrentIsNewer => "current is newer than latest release".to_string(),
    };

    println_safe!(
        "{}",
        brand_bold(&crate::output::report::banner_line(
            "cosmostrix Update Check"
        ))
    );
    println_safe!();
    println_safe!(
        "{}",
        crate::output::report::field_line("Current", &normalize_version(current_version), 11)
    );
    println_safe!(
        "{}",
        crate::output::report::field_line("Latest", &normalize_version(&latest_tag), 11)
    );
    println_safe!(
        "{}",
        crate::output::report::field_line("Status", &status, 11)
    );
    println_safe!(
        "{}",
        crate::output::report::field_line("Source", RELEASES_URL, 11)
    );

    Ok(())
}

/// Fetch the latest release tag and report the update status.
///
/// Fetcher strategy (NIGHT-hunter-7, owner hunt 2026-09-05): curl first —
/// its `--write-out` contract gives the exact HTTP status code. When the
/// OS has no curl on PATH (Alpine busybox, minimal containers, hardened
/// or older systems), fall back to wget instead of failing: `wget -q -O -`
/// only exits 0 on success-class responses, so the exit status carries
/// the failure class. When neither tool exists, the error is actionable
/// (names both tools and the manual releases URL) instead of a dead end.
pub(crate) fn check_update(current_version: &str) -> Result<(), String> {
    // Loading lane law (night-ux-orion-1): the network fetch is the
    // one indeterminate wait in the CLI - a silent fetch is
    // indistinguishable from a hang, so it narrates: a DNA helix on
    // a capable terminal (two anti-parallel strands, the request
    // out and the answer back), the ASCII dash on a plain one, and
    // nothing at all when the answer lands inside the lazy
    // threshold (100 ms). The machine finishes on every path before
    // the verdict prints: the only slow step is the fetcher child
    // below, so the arm/finish bracket wraps exactly that call and
    // the remaining error paths are instant CPU work. The report
    // below prints onto a clean line.
    let body = {
        let indicator = Spinner::arm("Fetching latest release info", Style::Helix);
        let fetched = fetch_latest_body();
        indicator.finish();
        fetched?
    };
    report_update_status(current_version, &body)
}

/// Run the fetcher chain (curl first, wget fallback) and return the
/// release JSON body. Parses the curl status contract; performs no
/// reporting — the caller owns the user-facing output once the wait
/// window closes.
/// The one-line form of a fetch failure.
fn describe(error: &FetchError) -> String {
    match error {
        FetchError::NotFound => "the fetcher is not installed".to_string(),
        FetchError::TimedOut => "the fetcher exceeded the total-time cap".to_string(),
        FetchError::Oversized => RESPONSE_TOO_LARGE_MSG.to_string(),
        FetchError::Spawn(e) => e.to_string(),
        FetchError::Failed(code) => format!("the fetcher exited with status {code}"),
    }
}

/// Run the fetcher chain (curl first, wget fallback) and return the
/// release JSON body. Both children run under a size cap and a
/// total-time cap (see [`run_tool_capped`]), curl starts with
/// `--disable` so no `.curlrc` applies, and wget runs with `WGETRC` on
/// an empty file (see [`empty_wgetrc`]) so no `~/.wgetrc` applies. Parses the curl status
/// contract; performs no reporting — the caller owns the user-facing
/// output once the wait window closes.
fn fetch_latest_body() -> Result<String, String> {
    match run_tool("curl", &curl_args(), None) {
        Ok(stdout) => return curl_body(&stdout),
        // curl not installed — fall through to the wget fallback.
        Err(FetchError::NotFound) => {}
        Err(FetchError::TimedOut) => return Err("network request timed out".to_string()),
        Err(FetchError::Oversized) => return Err(RESPONSE_TOO_LARGE_MSG.to_string()),
        Err(FetchError::Spawn(e)) => return Err(format!("failed to run curl: {e}")),
        Err(FetchError::Failed(code)) => return Err(curl_failure(code).to_string()),
    }

    let wgetrc = match empty_wgetrc() {
        Ok(path) => path,
        Err(e) => return Err(format!("failed to prepare wget: {}", describe(&e))),
    };
    let wgetrc_text = wgetrc.to_string_lossy().into_owned();
    let fetched = run_tool("wget", &wget_args(), Some(("WGETRC", &wgetrc_text)));
    let _ = std::fs::remove_file(&wgetrc);
    match fetched {
        Ok(stdout) => {
            String::from_utf8(stdout).map_err(|_| "response was not valid UTF-8".to_string())
        }
        Err(FetchError::NotFound) => Err(NO_FETCHER_MSG.to_string()),
        Err(FetchError::TimedOut) => Err("network request timed out".to_string()),
        Err(FetchError::Oversized) => Err(RESPONSE_TOO_LARGE_MSG.to_string()),
        Err(FetchError::Spawn(e)) => Err(format!("failed to run wget: {e}")),
        Err(FetchError::Failed(code)) => Err(wget_failure(code).to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_tag_name() {
        assert_eq!(
            extract_tag_name(r#"{"tag_name":"v3.0.0"}"#),
            Some("v3.0.0".to_string())
        );
    }

    #[test]
    fn compares_versions() {
        assert_eq!(compare_versions("3.0.0", "v3.0.0"), UpdateStatus::UpToDate);
        assert_eq!(
            compare_versions("2.9.0", "v3.0.0"),
            UpdateStatus::UpdateAvailable
        );
        assert_eq!(
            compare_versions("3.1.0", "v3.0.0"),
            UpdateStatus::CurrentIsNewer
        );
    }

    /// NIGHT-hunter-7: the curl argv contract — rc files disabled (the
    /// first argument, the only position curl honors), silent, 15 s
    /// total-time cap, GitHub JSON accept + UA, and the trailing http_code
    /// line that `curl_body` parses. Any drift here breaks status parsing.
    #[test]
    fn curl_args_contract() {
        assert_eq!(
            curl_args(),
            [
                "--disable",
                "--silent",
                "--max-time",
                "15",
                "--header",
                "Accept: application/vnd.github+json",
                "--header",
                "User-Agent: cosmostrix",
                "--write-out",
                "\n%{http_code}",
                CANONICAL_GITHUB_API_URL,
            ]
        );
    }

    /// NIGHT-hunter-7: the wget argv contract — busybox/GNU intersection
    /// (no retry flags, no server-response flag): status classification
    /// relies on the exit code, not a parsed status line.
    #[test]
    fn wget_args_contract() {
        let args = wget_args();
        assert_eq!(
            args,
            [
                "-q",
                "-O",
                "-",
                "-T",
                "15",
                "--header",
                "Accept: application/vnd.github+json",
                "--header",
                "User-Agent: cosmostrix",
                CANONICAL_GITHUB_API_URL,
            ]
        );
        // The fallback must not depend on GNU-only flags.
        for flag in args {
            assert!(
                !flag.starts_with("--tries")
                    && !flag.starts_with("--waitretry")
                    && !flag.starts_with("--server-response"),
                "wget argv contains a GNU-only flag: {flag}"
            );
        }
    }

    /// NIGHT-hunter-7: wget exit-code classification — server error vs
    /// generic network failure (busybox collapses to 1).
    #[test]
    fn wget_failure_classifies_exit_codes() {
        assert_eq!(wget_failure(8), "GitHub API returned an unexpected error");
        assert_eq!(wget_failure(1), "network request failed");
        assert_eq!(wget_failure(4), "network request failed");
    }

    /// NIGHT-hunter-7: the both-missing error must stay actionable —
    /// name the fallback tool AND the manual URL.
    #[test]
    fn no_fetcher_message_is_actionable() {
        assert!(CANONICAL_NO_FETCHER_MSG.contains("wget"));
        assert!(CANONICAL_NO_FETCHER_MSG.contains(CANONICAL_RELEASES_URL));
    }

    /// NIGHT-hunter-7: curl output parsing — trailing status line split
    /// and non-200 classification (the parse side of the fetch/parse/
    /// report split; the report side is `report_update_status`).
    #[test]
    fn curl_body_parses_status_and_body() {
        // Simulated curl stdout: JSON body + trailing http_code line.
        assert_eq!(
            curl_body(b"{\"tag_name\":\"v9.9.9\"}\n200").unwrap(),
            "{\"tag_name\":\"v9.9.9\"}"
        );

        assert_eq!(
            curl_body(b"{\"message\":\"Not Found\"}\n404"),
            Err("no latest GitHub release found for oxyzenQ-systems/cosmostrix".to_string())
        );
    }

    /// night-oQs-1: the report only ever shows a shape-checked tag — the
    /// numeric core, plus a pre-release suffix made of version characters.
    #[test]
    fn display_tag_keeps_the_core_and_clean_suffixes_only() {
        assert_eq!(display_tag("v100.4.0").as_deref(), Some("v100.4.0"));
        assert_eq!(display_tag("100.4.0").as_deref(), Some("v100.4.0"));
        assert_eq!(
            display_tag("v100.0.0-nightly.1").as_deref(),
            Some("v100.0.0-nightly.1")
        );
        // A suffix carrying a terminal escape loses the suffix, not the report.
        assert_eq!(
            display_tag("v1.2.3-\u{1b}]52;c;SGVsbG8=").as_deref(),
            Some("v1.2.3")
        );
        // An oversized suffix is dropped.
        let long = format!("v1.2.3-{}", "a".repeat(MAX_TAG_LEN));
        assert_eq!(display_tag(&long).as_deref(), Some("v1.2.3"));
        // A tag that is not a version is refused outright.
        assert_eq!(display_tag("latest"), None);
        assert_eq!(display_tag(""), None);
    }

    fn sh(script: &'static str) -> (&'static str, [&'static str; 2]) {
        ("sh", ["-c", script])
    }

    /// night-oQs-1: the bounded runner — plain output, the size cap, the
    /// time cap and the missing-tool class, each on a real child.
    #[test]
    fn run_tool_capped_bounds_size_and_time() {
        let cap = Duration::from_millis(500);
        let (tool, args) = sh("printf body");
        assert_eq!(run_tool_capped(tool, &args, None, cap).unwrap(), b"body");

        let (tool, args) = sh("head -c 2000000 /dev/zero");
        assert!(matches!(
            run_tool_capped(tool, &args, None, cap),
            Err(FetchError::Oversized)
        ));

        let (tool, args) = sh("sleep 30");
        let started = Instant::now();
        assert!(matches!(
            run_tool_capped(tool, &args, None, Duration::from_millis(200)),
            Err(FetchError::TimedOut)
        ));
        assert!(
            started.elapsed() < Duration::from_secs(5),
            "the cap must kill the child"
        );

        assert!(matches!(
            run_tool_capped("cosmostrix-no-such-fetcher", &[], None, cap),
            Err(FetchError::NotFound)
        ));

        let (tool, args) = sh("exit 7");
        assert!(matches!(
            run_tool_capped(tool, &args, None, cap),
            Err(FetchError::Failed(7))
        ));

        // The extra environment reaches the child.
        let (tool, args) = sh("printf '%s' \"$WGETRC\"");
        assert_eq!(
            run_tool_capped(tool, &args, Some(("WGETRC", "/dev/null")), cap).unwrap(),
            b"/dev/null"
        );
    }
}
