//! Download primitives for ai-tool: stream to a temp file, verify SHA-256, atomic rename.
//! MVP: no resume yet; safe temp file + atomic replace.

use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};

pub struct DownloadReport {
    pub path: PathBuf,
    pub bytes: u64,
    pub sha256: String,
}

pub fn sha256_file(path: &Path) -> io::Result<String> {
    let mut file = File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 64 * 1024];
    loop {
        let n = file.read(&mut buf)?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok(hex(&hasher.finalize()))
}

fn hex(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        out.push_str(&format!("{:02x}", b));
    }
    out
}

/// Download `url` to `dest`.
///
/// Streams to `<dest>.part`, verifies optional lowercase/uppercase SHA-256,
/// then renames over `dest`. This avoids leaving a half-written destination file.
pub fn download(
    url: &str,
    dest: &Path,
    expected_sha256: Option<&str>,
) -> Result<DownloadReport, String> {
    if let Some(parent) = dest.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent).map_err(|e| format!("create parent: {e}"))?;
        }
    }
    let part = PathBuf::from(format!("{}.part", dest.to_string_lossy()));
    let _ = fs::remove_file(&part);

    let response = ureq::get(url)
        .set("User-Agent", "ai-tool/0.1")
        .timeout(std::time::Duration::from_secs(120))
        .call()
        .map_err(|e| format!("http request failed: {e}"))?;

    let mut reader = response.into_reader();
    let mut file = File::create(&part).map_err(|e| format!("create temp: {e}"))?;
    let mut hasher = Sha256::new();
    let mut bytes = 0u64;
    let mut buf = [0u8; 64 * 1024];
    loop {
        let n = reader
            .read(&mut buf)
            .map_err(|e| format!("read response: {e}"))?;
        if n == 0 {
            break;
        }
        file.write_all(&buf[..n])
            .map_err(|e| format!("write temp: {e}"))?;
        hasher.update(&buf[..n]);
        bytes += n as u64;
    }
    file.flush().map_err(|e| format!("flush temp: {e}"))?;
    drop(file);

    let actual = hex(&hasher.finalize());
    if let Some(expected) = expected_sha256 {
        if !actual.eq_ignore_ascii_case(expected.trim()) {
            let _ = fs::remove_file(&part);
            return Err(format!(
                "sha256 mismatch: expected {expected}, got {actual}"
            ));
        }
    }
    fs::rename(&part, dest).map_err(|e| format!("atomic rename: {e}"))?;

    Ok(DownloadReport {
        path: dest.to_path_buf(),
        bytes,
        sha256: actual,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sha256_known_value() {
        let dir = std::env::temp_dir().join(format!("ai-tool-dl-test-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let p = dir.join("abc.bin");
        fs::write(&p, b"abc").unwrap();
        assert_eq!(
            sha256_file(&p).unwrap(),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        fs::remove_dir_all(&dir).unwrap();
    }
}
