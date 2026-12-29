//! Состояние, общее для трея, окна и рабочего потока.

use crate::lang::{self, fill, t};
use eframe::egui;
use kb_device::Error;
use kb_proto::{Lighting, PerKey};
use std::sync::{Arc, Mutex, MutexGuard};

#[derive(Clone, PartialEq)]
pub enum Link {
    Searching,
    Connected {
        protocol: u16,
        lighting: Lighting,
        /// Есть только на прошивке keychorn.
        per_key: Option<PerKey>,
    },
    Lost(Error),
}

/// Последняя копия настроек клавиатуры.
#[derive(Clone, PartialEq)]
pub enum Backup {
    None,
    Saving,
    Done(String),
    NoLink(Error),
    /// Файл не записан, текст ошибки от Windows.
    Disk(String),
}

impl Backup {
    pub fn text(&self) -> String {
        match self {
            Backup::None => t().backup_none.into(),
            Backup::Saving => t().backup_saving.into(),
            Backup::Done(name) => fill(t().backup_done, name),
            Backup::NoLink(e) => fill(t().backup_failed, lang::error(e)),
            Backup::Disk(e) => fill(t().backup_failed, e),
        }
    }
}

pub struct State {
    pub link: Link,
    pub backup: Backup,
    /// Эффект, который вернётся при включении подсветки.
    pub last_effect: u8,
    /// Есть, только пока окно открыто.
    pub window: Option<egui::Context>,
}

#[derive(Clone)]
pub struct Shared(Arc<Mutex<State>>);

impl Shared {
    pub fn new(last_effect: u8) -> Self {
        Self(Arc::new(Mutex::new(State {
            link: Link::Searching,
            backup: Backup::None,
            last_effect,
            window: None,
        })))
    }

    pub fn lock(&self) -> MutexGuard<'_, State> {
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub fn set_link(&self, link: Link) {
        let mut state = self.lock();
        if state.link == link {
            return;
        }
        if let Link::Connected { lighting, .. } = &link
            && lighting.effect != 0
        {
            state.last_effect = lighting.effect;
        }
        state.link = link;
        let window = state.window.clone();
        drop(state); // egui может сразу вызвать отрисовку, ей нужна эта же блокировка
        if let Some(ctx) = window {
            ctx.request_repaint();
        }
    }
}
