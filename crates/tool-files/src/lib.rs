//! Filesystem primitives for ai-tool. No external dependencies.

use std::fs::{self, File};
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

/// Recursively find files whose file name contains `needle` (case-insensitive).
/// Symlinked directories are not followed. Results are sorted.
pub fn find(root: &Path, needle: &str, limit: usize) -> io::Result<Vec<PathBuf>> {
    if !root.exists() {
        return Err(io::Error::new(io::ErrorKind::NotFound, "root not found"));
    }
    let needle = needle.to_lowercase();
    let mut out = Vec::new();
    let mut stack = vec![root.to_path_buf()];

    while let Some(dir) = stack.pop() {
        if out.len() >= limit {
            break;
        }
        let entries = match fs::read_dir(&dir) {
            Ok(v) => v,
            Err(_) => continue,
        };
        for entry in entries.flatten() {
            if out.len() >= limit {
                break;
            }
            let path = entry.path();
            let meta = match fs::symlink_metadata(&path) {
                Ok(v) => v,
                Err(_) => continue,
            };
            if meta.file_type().is_symlink() {
                continue;
            }
            if meta.is_dir() {
                if let Some(name) = path.file_name().and_then(|v| v.to_str()) {
                    if should_skip_dir(name) {
                        continue;
                    }
                }
                stack.push(path);
                continue;
            }
            let name = match path.file_name().and_then(|v| v.to_str()) {
                Some(v) => v.to_lowercase(),
                None => continue,
            };
            if needle.is_empty() || name.contains(&needle) {
                out.push(path);
            }
        }
    }
    out.sort();
    Ok(out)
}

/// FNV-1a 64-bit fingerprint (fast, non-cryptographic; for dedupe only).
pub fn fingerprint(path: &Path) -> io::Result<u64> {
    let mut file = File::open(path)?;
    let mut buf = [0u8; 64 * 1024];
    let mut hash: u64 = 0xcbf29ce484222325;
    loop {
        let n = file.read(&mut buf)?;
        if n == 0 {
            break;
        }
        for b in &buf[..n] {
            hash ^= *b as u64;
            hash = hash.wrapping_mul(0x100000001b3);
        }
    }
    Ok(hash)
}

pub fn modified_unix(path: &Path) -> io::Result<u64> {
    let modified = fs::metadata(path)?.modified()?;
    Ok(modified
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs())
}

pub fn iso_utc(secs: u64) -> String {
    // Small dependency-free UTC formatter, adequate for machine-readable output.
    let days = secs / 86_400;
    let rem = secs % 86_400;
    let (year, month, day) = civil_from_days(days as i64);
    format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z",
        year,
        month,
        day,
        rem / 3600,
        (rem % 3600) / 60,
        rem % 60
    )
}

fn civil_from_days(days: i64) -> (i64, u32, u32) {
    // Howard Hinnant's civil_from_days algorithm.
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (if m <= 2 { y + 1 } else { y }, m as u32, d as u32)
}

pub fn normalize(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}

fn should_skip_dir(name: &str) -> bool {
    matches!(
        name,
        ".git" | "target" | "node_modules" | ".venv" | "venv" | "dist" | "build"
    )
}

#[derive(Debug, Clone)]
pub struct TextMatch {
    pub path: PathBuf,
    pub line: usize,
    pub text: String,
}

/// Search text files under `root` for a case-insensitive substring.
/// Skips symlinks and files larger than 5 MiB. Binary-looking files are skipped.
pub fn search_text(root: &Path, needle: &str, limit: usize) -> io::Result<Vec<TextMatch>> {
    if !root.exists() {
        return Err(io::Error::new(io::ErrorKind::NotFound, "root not found"));
    }
    let needle = needle.to_lowercase();
    let mut out = Vec::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        if out.len() >= limit {
            break;
        }
        let entries = match fs::read_dir(&dir) {
            Ok(v) => v,
            Err(_) => continue,
        };
        for entry in entries.flatten() {
            if out.len() >= limit {
                break;
            }
            let path = entry.path();
            let meta = match fs::symlink_metadata(&path) {
                Ok(v) => v,
                Err(_) => continue,
            };
            if meta.file_type().is_symlink() {
                continue;
            }
            if meta.is_dir() {
                if let Some(name) = path.file_name().and_then(|v| v.to_str()) {
                    if should_skip_dir(name) {
                        continue;
                    }
                }
                stack.push(path);
                continue;
            }
            if meta.len() > 5 * 1024 * 1024 {
                continue;
            }
            let bytes = match fs::read(&path) {
                Ok(v) => v,
                Err(_) => continue,
            };
            if bytes.iter().take(2048).any(|b| *b == 0) {
                continue;
            }
            let text = String::from_utf8_lossy(&bytes);
            for (idx, line) in text.lines().enumerate() {
                if line.to_lowercase().contains(&needle) {
                    out.push(TextMatch {
                        path: path.clone(),
                        line: idx + 1,
                        text: line.chars().take(300).collect(),
                    });
                    if out.len() >= limit {
                        break;
                    }
                }
            }
        }
    }
    out.sort_by(|a, b| a.path.cmp(&b.path).then(a.line.cmp(&b.line)));
    Ok(out)
}

pub fn now_unix() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "ai-tool-test-{}-{}-{}",
            name,
            std::process::id(),
            now_unix()
        ));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn find_matches_name_and_reports_path() {
        let dir = temp_dir("find");
        let nested = dir.join("nested");
        fs::create_dir_all(&nested).unwrap();
        let file = nested.join("hello.txt");
        let mut f = File::create(&file).unwrap();
        f.write_all(b"hello").unwrap();

        let found = find(&dir, "hello", 10).unwrap();
        assert_eq!(found.len(), 1);
        assert!(found[0].ends_with("hello.txt"));
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn fingerprint_changes_with_content() {
        let dir = temp_dir("fingerprint");
        let a = dir.join("a.bin");
        let b = dir.join("b.bin");
        fs::write(&a, b"abc").unwrap();
        fs::write(&b, b"abd").unwrap();
        let ha = fingerprint(&a).unwrap();
        let hb = fingerprint(&b).unwrap();
        assert_ne!(ha, hb);
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn search_text_finds_line() {
        let dir = temp_dir("search");
        let p = dir.join("note.md");
        fs::write(&p, b"hello\nfind me here\nbye").unwrap();
        let git = dir.join(".git");
        fs::create_dir_all(&git).unwrap();
        fs::write(git.join("junk.txt"), b"find me in git").unwrap();
        let hits = search_text(&dir, "find me", 10).unwrap();
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].line, 2);
        assert!(hits[0].path.ends_with("note.md"));
        fs::remove_dir_all(&dir).unwrap();
    }
}

