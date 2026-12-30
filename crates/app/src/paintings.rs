//! Раскраски на компьютере: текущая и сохранённые под именами.

use crate::board::LEDS;
use crate::lang::{fill, t};
use kb_proto::{HEAT_COLORS, HeatColors, Reaction, Rgb};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::Path;

/// Что случилось с файлом раскрасок.
#[derive(Debug, PartialEq)]
pub enum Note {
    Unread(String),
    Damaged,
    /// Повреждён, и отложить его не удалось.
    Stuck(String),
    Unsaved(String),
}

impl Note {
    pub fn text(&self) -> String {
        match self {
            Note::Unread(e) => fill(t().paint_unread, e),
            Note::Damaged => t().paint_damaged.into(),
            Note::Stuck(e) => fill(t().paint_stuck, e),
            Note::Unsaved(e) => fill(t().paint_unsaved, e),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Paintings {
    pub current: Vec<Rgb>,
    /// В файлах до 0.4.0 её нет.
    #[serde(default)]
    pub reaction: Reaction,
    #[serde(default = "heat_colors")]
    pub heat: HeatColors,
    /// Свои цвета в палитре.
    #[serde(default)]
    pub palette: Vec<Rgb>,
    pub saved: BTreeMap<String, Vec<Rgb>>,
}

fn heat_colors() -> HeatColors {
    HEAT_COLORS
}

impl Default for Paintings {
    fn default() -> Self {
        Self {
            current: vec![[255; 3]; LEDS],
            reaction: Reaction::default(),
            heat: HEAT_COLORS,
            palette: Vec::new(),
            saved: BTreeMap::new(),
        }
    }
}

impl Paintings {
    /// Нечитаемый файл не затирается, а откладывается рядом с расширением `bad`.
    pub fn load(path: &Path) -> (Self, Option<Note>) {
        let bytes = match fs::read(path) {
            Ok(bytes) => bytes,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Default::default(),
            Err(e) => {
                return (Self::default(), Some(Note::Unread(e.to_string())));
            }
        };
        let parsed = serde_json::from_slice::<Self>(&bytes).ok().filter(|p| {
            let mut all = p.saved.values().chain([&p.current]);
            all.all(|colors| colors.len() == LEDS)
        });
        match parsed {
            Some(p) => (p, None),
            None => {
                let note = match fs::rename(path, path.with_extension("bad")) {
                    Ok(()) => Note::Damaged,
                    Err(e) => Note::Stuck(e.to_string()),
                };
                (Self::default(), Some(note))
            }
        }
    }

    pub fn save(&self, path: &Path) -> io::Result<()> {
        let temp = path.with_extension("tmp");
        let mut file = File::create(&temp)?;
        file.write_all(&serde_json::to_vec(self)?)?;
        file.sync_all()?;
        drop(file);
        fs::rename(temp, path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_and_damaged_file_is_kept() {
        let dir = std::env::temp_dir().join(format!("keychorn-paint-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("paintings.json");
        assert_eq!(Paintings::load(&path), Default::default());
        let mut book = Paintings::default();
        book.current[5] = [1, 2, 3];
        book.palette.push([7, 8, 9]);
        book.heat[4] = [1, 2, 3];
        book.saved.insert("Игра".into(), book.current.clone());
        book.save(&path).unwrap();
        assert_eq!(Paintings::load(&path), (book, None));
        fs::write(&path, r#"{"current":[[1,2,3]],"saved":{}}"#).unwrap();
        let (book, note) = Paintings::load(&path);
        assert!(book == Paintings::default() && note.is_some());
        assert!(!path.exists() && dir.join("paintings.bad").exists());
        // Раскраски из прежних версий читаются как есть.
        let colors = serde_json::to_string(&vec![[4u8, 5, 6]; LEDS]).unwrap();
        fs::write(&path, format!(r#"{{"current":{colors},"saved":{{}}}}"#)).unwrap();
        let (book, note) = Paintings::load(&path);
        assert_eq!(book.current[98], [4, 5, 6]);
        assert!(book.reaction == Reaction::default() && book.heat == HEAT_COLORS && note.is_none());
        fs::remove_dir_all(dir).unwrap();
    }
}
