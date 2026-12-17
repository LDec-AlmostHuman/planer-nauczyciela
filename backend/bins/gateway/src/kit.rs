//! Laptop kit (Phase 15, 2026-11-05): while the model server is not up yet on the first start,
//! the model may still be downloading. The kit's fetch container writes `download.json`
//! (`{"file": ..., "bytes": total}`) into the shared models folder and downloads into
//! `<file>.part`; the gateway (folder mounted read-only, `MODELS_DIR`) turns that into a
//! progress figure for the status lights. Hosted gateways leave `MODELS_DIR` unset.

use serde::Serialize;
use std::path::Path;

/// Download progress of the model file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Download {
    /// Model file name.
    pub file: String,
    /// Bytes downloaded so far.
    pub done: u64,
    /// Total bytes.
    pub total: u64,
}

/// Progress of an unfinished download in `dir`, if any (finished = the `.part` file is gone).
pub fn download(dir: &Path) -> Option<Download> {
    let manifest: serde_json::Value =
        serde_json::from_slice(&std::fs::read(dir.join("download.json")).ok()?).ok()?;
    let file = manifest["file"].as_str()?.to_string();
    let total = manifest["bytes"].as_u64()?;
    let done = std::fs::metadata(dir.join(format!("{file}.part")))
        .ok()?
        .len();
    Some(Download { file, done, total })
}

#[cfg(test)]
mod tests {
    use super::{Download, download};

    #[test]
    fn test_download_progress_from_manifest_and_part_file() {
        let dir = std::env::temp_dir().join(format!("kit-dl-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        assert_eq!(download(&dir), None);
        std::fs::write(
            dir.join("download.json"),
            r#"{"file":"m.gguf","bytes":100}"#,
        )
        .unwrap();
        assert_eq!(download(&dir), None, "no .part file yet");
        std::fs::write(dir.join("m.gguf.part"), [0u8; 40]).unwrap();
        let want = Download {
            file: "m.gguf".into(),
            done: 40,
            total: 100,
        };
        assert_eq!(download(&dir), Some(want));
        std::fs::remove_file(dir.join("m.gguf.part")).unwrap();
        assert_eq!(download(&dir), None, "finished downloads report nothing");
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
