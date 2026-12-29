//! Резервные копии настроек в JSON.

use kb_proto::Snapshot;
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::Path;

/// Пишет через временный файл, чтобы сбой не оставил обрезанную копию.
/// Существующую копию не перезаписывает.
pub fn save(path: &Path, snapshot: &Snapshot) -> io::Result<()> {
    if path.exists() {
        return Err(io::ErrorKind::AlreadyExists.into());
    }
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let temp = path.with_extension("tmp");
    let mut file = File::create(&temp)?;
    file.write_all(&serde_json::to_vec_pretty(snapshot)?)?;
    file.sync_all()?;
    drop(file);
    fs::rename(temp, path)
}

pub fn load(path: &Path) -> io::Result<Snapshot> {
    Ok(serde_json::from_slice(&fs::read(path)?)?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use kb_proto::Lighting;

    #[test]
    fn round_trip_and_no_overwrite() {
        let dir = std::env::temp_dir().join(format!("keychorn-test-{}", std::process::id()));
        let path = dir.join("copy.json");
        let snapshot = Snapshot {
            format: 1,
            vid: 1,
            pid: 2,
            protocol: 12,
            layout_options: 0,
            lighting: Lighting {
                brightness: 1,
                effect: 2,
                speed: 3,
                hue: 4,
                saturation: 5,
            },
            layers: vec![vec![vec![0x5223]]],
            macro_count: 1,
            macros: vec![0, 255],
        };
        save(&path, &snapshot).unwrap();
        assert_eq!(load(&path).unwrap(), snapshot);
        assert_eq!(
            save(&path, &snapshot).unwrap_err().kind(),
            io::ErrorKind::AlreadyExists
        );
        fs::remove_dir_all(dir).unwrap();
    }
}
