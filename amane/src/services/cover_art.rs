//! The current player's cover, fetched off the drawing thread. Amane caches
//! thumbnails by path, so each distinct image gets its own filename.

use std::env;
use std::fs;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::os::unix::fs::MetadataExt;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::thread;
use std::time::Duration;

use amane::{Media, Service};

use crate::parse::{self, ArtSource};

/// How often to check for a new cover URL.
const POLL: Duration = Duration::from_secs(1);
/// Same limit for local files and downloads (5 MiB).
const MAX_BYTES: usize = 5 * 1024 * 1024;
/// Seconds curl gets for the whole download, redirects included.
const TIMEOUT_S: &str = "10";

pub struct CoverArt {
    /// Last URL tried, even if it failed, so a failed cover isn't polled.
    pub url: String,
    /// Local copy for this URL, or no cover.
    pub path: Option<PathBuf>,
}

impl Service for CoverArt {
    fn new() -> Self {
        Self {
            url: String::new(),
            path: None,
        }
    }

    fn listen() {
        loop {
            let url = Media::read().art_url().to_owned();
            if url != Self::read().url {
                // Both read locks are gone. Amane's update would hold the
                // write lock for the whole download, blocking the panel.
                let path = fetch(&url);
                *Self::write() = Self { url, path };
            }
            thread::sleep(POLL);
        }
    }
}

/// Keep just the current cover. Publish it by rename so Amane can only
/// open a complete image.
fn fetch(url: &str) -> Option<PathBuf> {
    let bytes = match parse::art_source(url)? {
        ArtSource::File(path) => {
            let metadata = fs::metadata(&path).ok()?;
            if !metadata.is_file() || metadata.len() > MAX_BYTES as u64 {
                return None;
            }
            fs::read(path).ok()?
        }
        ArtSource::Web(url) => {
            // Any MPRIS client can supply the URL. Pass it straight to curl,
            // as one argument and without a shell.
            let output = Command::new("curl")
                .args([
                    "-sfL",
                    "--max-time",
                    TIMEOUT_S,
                    "--max-filesize",
                    &MAX_BYTES.to_string(),
                ])
                .arg(url)
                .stdin(Stdio::null())
                .stderr(Stdio::null())
                .output()
                .ok()?;
            if !output.status.success() {
                return None;
            }
            output.stdout
        }
    };
    if bytes.len() > MAX_BYTES {
        return None;
    }
    let ext = parse::image_ext(&bytes)?;
    let mut hash = DefaultHasher::new();
    bytes.hash(&mut hash);
    let name = format!("{:016x}.{ext}", hash.finish());
    let dir = cache_dir()?;
    let path = dir.join(&name);
    let part = dir.join(format!("{name}.part"));
    fs::write(&part, bytes).ok()?;
    fs::rename(part, &path).ok()?;
    // The cover is in place: a file that can't be pruned now goes next time.
    for entry in fs::read_dir(dir).ok()?.flatten() {
        if entry.path() != path && entry.file_type().is_ok_and(|kind| kind.is_file()) {
            let _ = fs::remove_file(entry.path());
        }
    }
    Some(path)
}

/// The fallback can be in a shared temp directory. Before writing or
/// pruning, check that the directory is ours and isn't a symlink.
fn cache_dir() -> Option<PathBuf> {
    let runtime = env::var_os("XDG_RUNTIME_DIR")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute());
    let shared = runtime.is_none();
    let dir = runtime.unwrap_or_else(env::temp_dir).join("amane-art");
    fs::create_dir_all(&dir).ok()?;
    let metadata = fs::symlink_metadata(&dir).ok()?;
    if !metadata.is_dir() {
        return None;
    }
    if shared
        && (metadata.uid() != fs::metadata("/proc/self").ok()?.uid()
            || metadata.mode() & 0o022 != 0)
    {
        return None;
    }
    Some(dir)
}
