//! ZIP archive primitives for ai-tool. Bounded, path-traversal-safe extraction.

use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

use zip::write::SimpleFileOptions;
use zip::{ZipArchive, ZipWriter};

#[derive(Debug, Clone)]
pub struct ArchiveReport {
    pub path: PathBuf,
    pub files: usize,
    pub bytes: u64,
}

pub fn zip_dir(root: &Path, out: &Path) -> Result<ArchiveReport, String> {
    if !root.is_dir() {
        return Err(format!("root is not a directory: {}", root.display()));
    }
    if let Some(parent) = out.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent).map_err(|e| format!("create out dir: {e}"))?;
        }
    }
    let file = File::create(out).map_err(|e| format!("create zip: {e}"))?;
    let out_abs = fs::canonicalize(out).unwrap_or_else(|_| out.to_path_buf());
    let mut zip = ZipWriter::new(file);
    let options = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
    let mut files = 0usize;
    let mut bytes = 0u64;
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let entries = match fs::read_dir(&dir) {
            Ok(v) => v,
            Err(_) => continue,
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let meta = match fs::symlink_metadata(&path) {
                Ok(v) => v,
                Err(_) => continue,
            };
            if meta.file_type().is_symlink() {
                continue;
            }
            if meta.is_dir() {
                stack.push(path);
                continue;
            }
            let abs = fs::canonicalize(&path).unwrap_or_else(|_| path.clone());
            if abs == out_abs {
                continue;
            }
            let rel = match path.strip_prefix(root) {
                Ok(v) => v,
                Err(_) => continue,
            };
            let name = rel.to_string_lossy().replace('\\', "/");
            zip.start_file(name, options)
                .map_err(|e| format!("zip start_file: {e}"))?;
            let mut input =
                File::open(&path).map_err(|e| format!("open {}: {e}", path.display()))?;
            let mut buf = [0u8; 64 * 1024];
            loop {
                let n = input.read(&mut buf).map_err(|e| format!("read: {e}"))?;
                if n == 0 {
                    break;
                }
                zip.write_all(&buf[..n])
                    .map_err(|e| format!("zip write: {e}"))?;
                bytes += n as u64;
            }
            files += 1;
        }
    }
    zip.finish().map_err(|e| format!("zip finish: {e}"))?;
    Ok(ArchiveReport {
        path: out.to_path_buf(),
        files,
        bytes,
    })
}

pub fn unzip(zip_path: &Path, out_dir: &Path) -> Result<ArchiveReport, String> {
    let file = File::open(zip_path).map_err(|e| format!("open zip: {e}"))?;
    let mut archive = ZipArchive::new(file).map_err(|e| format!("read zip: {e}"))?;
    fs::create_dir_all(out_dir).map_err(|e| format!("create out dir: {e}"))?;
    let mut files = 0usize;
    let mut bytes = 0u64;
    for i in 0..archive.len() {
        let mut entry = archive
            .by_index(i)
            .map_err(|e| format!("zip entry {i}: {e}"))?;
        let Some(rel) = entry.enclosed_name() else {
            return Err(format!("unsafe zip path: {}", entry.name()));
        };
        let dest = out_dir.join(rel);
        if entry.is_dir() {
            fs::create_dir_all(&dest).map_err(|e| format!("mkdir: {e}"))?;
            continue;
        }
        if let Some(parent) = dest.parent() {
            fs::create_dir_all(parent).map_err(|e| format!("mkdir parent: {e}"))?;
        }
        let mut output =
            File::create(&dest).map_err(|e| format!("create {}: {e}", dest.display()))?;
        let copied = io::copy(&mut entry, &mut output).map_err(|e| format!("extract: {e}"))?;
        bytes += copied;
        files += 1;
    }
    Ok(ArchiveReport {
        path: out_dir.to_path_buf(),
        files,
        bytes,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zip_and_unzip_round_trip() {
        let root = std::env::temp_dir().join(format!("ai-tool-zip-{}", std::process::id()));
        let out = root.join("out.zip");
        let dest = root.join("dest");
        fs::create_dir_all(root.join("sub")).unwrap();
        fs::write(root.join("a.txt"), b"hello").unwrap();
        fs::write(root.join("sub/b.txt"), b"world").unwrap();
        let report = zip_dir(&root, &out).unwrap();
        assert_eq!(report.files, 2);
        let extracted = unzip(&out, &dest).unwrap();
        assert_eq!(extracted.files, 2);
        assert_eq!(fs::read(dest.join("sub/b.txt")).unwrap(), b"world");
        fs::remove_dir_all(&root).unwrap();
    }
}
