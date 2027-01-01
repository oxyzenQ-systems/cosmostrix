// SPDX-FileCopyrightText: 2025-2027 rezky_nightky (oxyzenQ)
// SPDX-License-Identifier: AGPL-3.0-only OR LicenseRef-Commercial
//
// night-netrunner-Z1: the D5 commit-signature stamp lane (port of
// the zelynic night-solid-defense-2 lane, the estate's mature
// reference). The supply-chain gap this closes: D0-D2 prove the
// ownership claim and D3/D4 prove the artifact's own bytes, but
// NOTHING bound the claimed commit (the `commit` line in `sig`) to
// a signature — a MITM'd release channel could swap the whole
// binary and the ladder would still read its own claims back. This
// lane verifies, at build time, that the commit the binary is built
// from carries a GPG signature made by the pinned maintainer key,
// and stamps the verdict for the runtime `sig` ladder's D5 row to
// report.

use std::path::PathBuf;

/// The maintainer's pinned primary key fingerprint — the single
/// source of truth BOTH sides read (this file via build.rs, the
/// runtime policy in `src/diagnostics/sig_commit_sig.rs` through the
/// same include), so the pin can never drift between the lane that
/// verifies and the lane that reports. No trailing newline in the
/// file: the include is the value, byte for byte.
const PINNED_FPR: &str = include_str!("../assets/gpg/pinned-maintainer-fpr.txt");

/// The armored public key the verifier imports — the repo's own
/// copy, never a keyserver fetch at build time (a network fetch
/// would make every build depend on a third party AND on the
/// channel the pin exists to protect; the file is ordinary tracked
/// source inside the signed asset set, so tampering with it is a
/// visible diff AND a signature.b3sum failure).
const PINNED_KEY: &str = "assets/gpg/maintainer-9877FF11433117A3.asc";

/// Stamp the `COSMOSTRIX_VCS_COMMIT_SIG` env the runtime D5 row reads.
///
/// The stamp grammar is `<state>[:<evidence-fpr>]` — one line, env
/// safe, exactly the states the runtime policy knows:
///
///   verified:<fpr>     HEAD's commit signature verified against the
///                      pinned public key (the fpr is the PRIMARY
///                      key's, the one the runtime compares to the
///                      pin; a signing-subkey signature carries the
///                      primary in VALIDSIG's last field).
///   wrong-key:<fpr>    cryptographically valid, but made by a key
///                      that is NOT the pinned maintainer key — the
///                      MITM shape.
///   no-key[:<fpr>]     a signature exists but the pinned key does
///                      not cover it (gpg: NO_PUBKEY) — the signer
///                      is unknown to the pin. The tamper shape the
///                      swap-a-binary attack actually produces.
///   bad-signature      a signature exists and FAILED the crypto
///                      check (BADSIG / revoked / expired / the
///                      unsupported-algorithm ERRSIG class).
///   unsigned           HEAD's commit object carries no gpgsig
///                      header — detected WITHOUT gpg (the commit
///                      object itself answers), so the common
///                      unsigned case never spawns a keyring.
///   no-vcs             no git checkout answered (registry tarball
///                      builds) — nothing to verify, stated as
///                      such, never guessed.
///   unavailable        git or gpg could not run on this machine —
///                      the verifier's own degraded state.
///
/// Fail-closed is the LAW here (the zelynic D4 missing-stamp
/// precedent): a build that cannot state a verdict stamps the honest
/// degraded state, and the runtime row FAILS on everything except a
/// verified match — never a silent pass.
pub(crate) fn stamp_commit_signature() {
    let manifest_dir =
        PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    println!("cargo:rerun-if-changed={PINNED_KEY}");
    println!(
        "cargo:rerun-if-changed={}",
        manifest_dir
            .join("assets/gpg/pinned-maintainer-fpr.txt")
            .display()
    );
    let state = classify_head_signature(&manifest_dir);
    println!("cargo:rustc-env=COSMOSTRIX_VCS_COMMIT_SIG={state}");
}

/// The full classification, one pass, pure over the shell facts (the
/// probe-verified status shapes live in the classifier's comments).
fn classify_head_signature(manifest_dir: &std::path::Path) -> String {
    // The commit object itself answers the unsigned question — no
    // keyring, no gpg, one git probe (the empirical shape: a signed
    // commit carries a `gpgsig ` header line, continuations indented).
    let commit_object = match git_stdout(manifest_dir, &["cat-file", "commit", "HEAD"]) {
        Some(text) => text,
        None => return "no-vcs".to_string(),
    };
    if !commit_object
        .lines()
        .any(|line| line.starts_with("gpgsig "))
    {
        return "unsigned".to_string();
    }

    // A signature exists: verify it against a keyring that contains
    // ONLY the pinned public key — an isolated throwaway GNUPGHOME,
    // never the building user's keyring (which could contain, and
    // thus vouch for, anyone's key).
    let key_path = manifest_dir.join(PINNED_KEY);
    let key_bytes = match std::fs::read(&key_path) {
        Ok(bytes) => bytes,
        Err(_) => return "no-key".to_string(),
    };
    let home = match make_temp_keyring(&key_bytes) {
        Some(home) => home,
        None => return "unavailable".to_string(),
    };
    let verdict = verify_in_keyring(manifest_dir, &home);
    let _ = std::fs::remove_dir_all(&home);
    // night-oQs-1: a verified signature binds HEAD, not this tree. When
    // tracked files carry uncommitted changes the built bytes are not
    // the signed commit, and the stamp says so. Untracked files are not
    // counted: compiling one needs a tracked change that declares it.
    if verdict.starts_with("verified:") && has_tracked_changes(manifest_dir) {
        return "dirty".to_string();
    }
    verdict
}

/// `git status --porcelain --untracked-files=no` is non-empty: the
/// tracked sources differ from HEAD. A status that cannot be read is
/// not treated as a change.
fn has_tracked_changes(dir: &std::path::Path) -> bool {
    git_stdout(dir, &["status", "--porcelain", "--untracked-files=no"])
        .is_some_and(|out| !out.trim().is_empty())
}

/// Wall-clock cap on every build-time child (git, gpg). A child still
/// running at the cap is killed and its answer is a missing answer.
const SPAWN_CAP: std::time::Duration = std::time::Duration::from_secs(10);

/// One reader thread per piped stream, so a child that fills either
/// pipe never blocks on the other.
fn spawn_reader<R: std::io::Read + Send + 'static>(
    mut reader: R,
) -> std::sync::mpsc::Receiver<Vec<u8>> {
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let mut buffer = Vec::new();
        let _ = reader.read_to_end(&mut buffer);
        let _ = tx.send(buffer);
    });
    rx
}

/// Run a command to completion with its output captured, giving up at
/// [`SPAWN_CAP`]: a hung or lingering git or gpg then costs this build
/// its verdict (`None`) instead of hanging every build.
pub(super) fn output_with_timeout(
    mut command: std::process::Command,
) -> Option<std::process::Output> {
    command
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped());
    let mut child = command.spawn().ok()?;
    let stdout = spawn_reader(child.stdout.take()?);
    let stderr = spawn_reader(child.stderr.take()?);
    let started = std::time::Instant::now();
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) => {}
            Err(_) => return None,
        }
        if started.elapsed() >= SPAWN_CAP {
            let _ = child.kill();
            let _ = child.wait();
            return None;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    };
    // The child is gone, so both pipes end; the bound only covers a
    // grandchild that inherited one and keeps it open.
    let grace = std::time::Duration::from_secs(2);
    Some(std::process::Output {
        status,
        stdout: stdout.recv_timeout(grace).ok()?,
        stderr: stderr.recv_timeout(grace).ok()?,
    })
}

/// A git command run in `dir` whose repository search stops at `dir`'s
/// parent: a source tree that is not itself a repository (a registry
/// tarball unpacked under a git-managed home) no longer borrows the
/// signature state and sha of an unrelated repository above it.
pub(super) fn git_command(dir: &std::path::Path) -> std::process::Command {
    let mut command = std::process::Command::new("git");
    command.current_dir(dir);
    if let Some(parent) = dir.parent().filter(|p| !p.as_os_str().is_empty()) {
        command.env("GIT_CEILING_DIRECTORIES", parent);
    }
    command
}

/// Run one git command in the manifest dir, `None` when git is
/// absent or the command fails (a missing answer is a missing
/// answer, never a guess).
fn git_stdout(dir: &std::path::Path, args: &[&str]) -> Option<String> {
    let mut command = git_command(dir);
    command.args(args);
    let out = output_with_timeout(command)?;
    if !out.status.success() {
        return None;
    }
    String::from_utf8(out.stdout).ok()
}

/// Create a 0700 temporary GNUPGHOME holding exactly the pinned
/// public key. `None` when gpg is absent or refuses the import —
/// the verifier's own honest "cannot verify" state.
fn make_temp_keyring(key_bytes: &[u8]) -> Option<PathBuf> {
    // night-oQs-1: an unpredictable name plus an exclusive create. The
    // old PID-only name was predictable, and remove_dir_all followed by
    // create_dir_all adopted whatever another user had placed there.
    let nonce = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |since| since.as_nanos());
    let home = std::env::temp_dir().join(format!(
        "cosmostrix-sig-verify-{:x}-{:x}",
        std::process::id(),
        nonce
    ));
    std::fs::create_dir(&home).ok()?;
    // 0700 on unix (gpg refuses a group/world-readable GNUPGHOME);
    // a no-op on windows, where the throwaway dir under the per-user
    // temp root carries the ACL of its parent and gpg does not check
    // unix mode bits. The lane only ever verifies on unix runners and
    // the owner's machines; a windows host without gpg lands in the
    // honest "unavailable" state below either way.
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&home, std::fs::Permissions::from_mode(0o700)).ok()?;
    }
    let key_file = home.join("pinned.asc");
    std::fs::write(&key_file, key_bytes).ok()?;
    let mut command = std::process::Command::new("gpg");
    command
        .args(["--homedir", home.to_str()?, "--batch", "--quiet"])
        .arg("--import")
        .arg(&key_file);
    let import = output_with_timeout(command)?;
    if !import.status.success() {
        let _ = std::fs::remove_dir_all(&home);
        return None;
    }
    Some(home)
}

/// `git verify-commit --raw HEAD` inside the isolated keyring, then
/// classify from gpg's status lines (the shapes recorded live in the
/// zelynic night-solid-defense-2 probe, re-verified against this
/// repo's HEAD 089badd — signed by the tag subkey
/// C7F8B07418899C4E whose VALIDSIG carried the pre-migration primary
/// F5324E0967F104D58CE025F347A50AEF4B65AAC2 as the last 40-hex
/// field; the pinned key moved to the LTS master in
/// night-cyber-blade-1, the status-line shapes did not):
///
///   verified, exit 0:
///     [GNUPG:] GOODSIG <keyid> <name>
///     [GNUPG:] VALIDSIG <signer-fpr> <date> <ts> ... <primary-fpr>
///   foreign signer, exit 1:
///     [GNUPG:] ERRSIG <keyid> 22 10 00 <ts> 9 <full-fpr>
///     [GNUPG:] NO_PUBKEY <keyid>
///   (unsigned never reaches here — cat-file answered first)
fn verify_in_keyring(dir: &std::path::Path, home: &std::path::Path) -> String {
    let mut command = git_command(dir);
    command
        .env("GNUPGHOME", home)
        .args(["verify-commit", "--raw", "HEAD"]);
    let out = output_with_timeout(command);
    let out = match out {
        Some(out) => out,
        None => return "unavailable".to_string(),
    };
    let stderr = String::from_utf8_lossy(&out.stderr);
    let mut validsig_signer = None;
    let mut validsig_primary = None;
    let mut errsig_fpr = None;
    let mut saw_no_pubkey = false;
    let mut saw_bad = false;
    for line in stderr.lines() {
        let rest = match line.strip_prefix("[GNUPG:] ") {
            Some(rest) => rest,
            None => continue,
        };
        let tokens: Vec<&str> = rest.split_whitespace().collect();
        match tokens.first().copied() {
            Some("VALIDSIG") if tokens.len() > 1 => {
                validsig_signer = Some(tokens[1].to_string());
                // The PRIMARY key's fpr rides the LAST field when a
                // subkey signed (GnuPG's status contract); a primary
                // signature repeats the same fpr there. gpg 2.4.7
                // emits an extra field between class and primary (the
                // zelynic rig caught the parser reading a bare "00"
                // as the primary), so the primary is located by
                // SHAPE — the last 40-hex token — not by a
                // version-fragile index.
                validsig_primary = tokens
                    .iter()
                    .rev()
                    .find(|t| t.len() == 40 && t.bytes().all(|b| b.is_ascii_hexdigit()))
                    .map(|s| s.to_string());
            }
            Some("NO_PUBKEY") => saw_no_pubkey = true,
            Some("ERRSIG") if tokens.len() >= 8 => {
                errsig_fpr = Some(tokens[7].to_string());
            }
            Some("BADSIG") | Some("EXPKEYSIG") | Some("REVKEYSIG") => saw_bad = true,
            _ => {}
        }
    }
    if let (Some(signer), primary) = (validsig_signer, validsig_primary) {
        let primary = primary.unwrap_or_else(|| signer.clone());
        if signer == PINNED_FPR || primary == PINNED_FPR {
            return format!("verified:{primary}");
        }
        return format!("wrong-key:{signer}");
    }
    if saw_no_pubkey {
        return match errsig_fpr {
            Some(fpr) => format!("no-key:{fpr}"),
            None => "no-key".to_string(),
        };
    }
    if saw_bad || errsig_fpr.is_some() {
        return "bad-signature".to_string();
    }
    // A signed commit whose verification produced no verdict line at
    // all (exit noise, a gpg that answered nothing) is a broken
    // verification, and broken fails closed — never a silent pass.
    "bad-signature".to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The pin this lane verifies against is the estate master key —
    /// the same value the runtime policy pins (one include, one
    /// file, zero drift by construction; this test pins the VALUE so
    /// a key rotation cannot land silently).
    #[test]
    fn pinned_fpr_is_the_estate_master_key() {
        assert_eq!(PINNED_FPR, "42A3798A67CAA831A6B3A9269877FF11433117A3");
    }
}
