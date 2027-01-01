//! Own the idle workers independently of documents and of the WebView.
use crate::{text_scan::TextScanner, worker::Scanner};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    path::{Path, PathBuf},
    sync::{Arc, Condvar, Mutex},
    thread,
    time::{Duration, Instant},
};

const IDLE: Duration = Duration::from_secs(15 * 60);

#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub(crate) enum Mode {
    Performance,
    #[default]
    Balanced,
    MemorySaver,
}

pub(crate) struct Workers {
    pub image: Scanner,
    pub text: TextScanner,
}

impl Default for Workers {
    fn default() -> Self {
        let image = Scanner::default();
        let text = TextScanner(image.0.clone());
        Self { image, text }
    }
}

impl Workers {
    fn preload(&self) {
        self.image.preload();
    }
}

struct State {
    mode: Mode,
    cached: Option<Arc<Workers>>,
    warm: bool,
    active: usize,
    deadline: Option<Instant>,
    stop: bool,
}

struct Control {
    state: Mutex<State>,
    changed: Condvar,
    idle: Duration,
}

impl Control {
    fn schedule(&self, state: &mut State) {
        state.deadline =
            (state.mode == Mode::Balanced && state.active == 0 && state.cached.is_some())
                .then(|| Instant::now() + self.idle);
        self.changed.notify_one();
    }

    // Sleep until a setting changes, a scan ends or the idle deadline passes.
    // Never hold the policy lock during model loading or child shutdown.
    fn run(&self) {
        let mut state = self.state.lock().unwrap();
        while !state.stop {
            if state.warm {
                state.warm = false;
                let workers = state.cached.get_or_insert_with(Arc::default).clone();
                drop(state);
                workers.preload();
                state = self.state.lock().unwrap();
                if state
                    .cached
                    .as_ref()
                    .is_some_and(|p| Arc::ptr_eq(p, &workers))
                {
                    self.schedule(&mut state);
                }
                drop(state);
                drop(workers);
                state = self.state.lock().unwrap();
            } else if let Some(deadline) = state.deadline {
                if let Some(delay) = deadline.checked_duration_since(Instant::now()) {
                    state = self.changed.wait_timeout(state, delay).unwrap().0;
                } else {
                    state.deadline = None;
                    let expired = state.cached.take();
                    drop(state);
                    drop(expired);
                    state = self.state.lock().unwrap();
                }
            } else {
                state = self.changed.wait(state).unwrap();
            }
        }
    }
}

pub(crate) struct Engines {
    control: Arc<Control>,
    path: Option<PathBuf>,
    save: Mutex<()>,
}

impl Engines {
    pub fn new(path: Option<PathBuf>) -> Self {
        Self::start(path, IDLE)
    }

    #[cfg(test)]
    pub(crate) fn wait_ready(&self) {
        let start = Instant::now();
        loop {
            let pair = self.control.state.lock().unwrap().cached.clone();
            if pair.is_some_and(|p| p.image.loaded() && p.text.loaded()) {
                return;
            }
            assert!(start.elapsed() < Duration::from_secs(45));
            thread::sleep(Duration::from_millis(20));
        }
    }

    pub(crate) fn start(path: Option<PathBuf>, idle: Duration) -> Self {
        let mode = path.as_deref().map(load).unwrap_or_default();
        let control = Arc::new(Control {
            state: Mutex::new(State {
                mode,
                cached: None,
                warm: mode != Mode::MemorySaver,
                active: 0,
                deadline: None,
                stop: false,
            }),
            changed: Condvar::new(),
            idle,
        });
        let background = control.clone();
        thread::spawn(move || background.run());
        Self {
            control,
            path,
            save: Mutex::new(()),
        }
    }

    pub fn mode(&self) -> Mode {
        self.control.state.lock().unwrap().mode
    }

    pub fn set(&self, mode: Mode) -> Result<(), &'static str> {
        let _save = self.save.lock().unwrap();
        let path = self.path.as_deref().ok_or("settings")?;
        persist(path, mode).map_err(|_| "settings")?;
        let mut state = self.control.state.lock().unwrap();
        if state.mode == mode {
            return Ok(());
        }
        state.mode = mode;
        state.warm = mode != Mode::MemorySaver;
        state.deadline = None;
        let old = if state.warm {
            None
        } else {
            state.cached.take()
        };
        self.control.changed.notify_one();
        drop(state);
        drop(old);
        Ok(())
    }

    pub fn scan<T>(&self, scan: impl FnOnce(&Workers) -> T) -> T {
        let mut state = self.control.state.lock().unwrap();
        if state.mode == Mode::MemorySaver {
            drop(state);
            return scan(&Workers::default());
        }
        state.deadline = None;
        state.active += 1;
        let workers = state.cached.get_or_insert_with(Arc::default).clone();
        drop(state);
        // A mode switch can evict the cache while this scan finishes.
        // Keep the current pair alive through the call, including errors.
        let _lease = Lease(&self.control);
        scan(&workers)
    }
}

struct Lease<'a>(&'a Control);

impl Drop for Lease<'_> {
    fn drop(&mut self) {
        let mut state = self.0.state.lock().unwrap();
        state.active -= 1;
        self.0.schedule(&mut state);
    }
}

impl Drop for Engines {
    fn drop(&mut self) {
        self.control.state.lock().unwrap().stop = true;
        self.control.changed.notify_one();
    }
}

fn load(path: &Path) -> Mode {
    fs::read(path)
        .ok()
        .and_then(|v| serde_json::from_slice(&v).ok())
        .unwrap_or_default()
}

pub(crate) fn persist(path: &Path, mode: impl Serialize) -> std::io::Result<()> {
    fs::create_dir_all(path.parent().unwrap())?;
    let tmp = path.with_extension(format!("{}.tmp", std::process::id()));
    fs::write(&tmp, serde_json::to_vec(&mode)?)?;
    fs::rename(tmp, path)
}

#[tauri::command]
pub(crate) fn engine_mode(state: tauri::State<'_, Arc<Engines>>) -> Mode {
    state.mode()
}

#[tauri::command]
pub(crate) async fn set_engine_mode(
    mode: Mode,
    state: tauri::State<'_, Arc<Engines>>,
) -> Result<(), &'static str> {
    let engines = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || engines.set(mode))
        .await
        .map_err(|_| "settings")?
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wait_until(condition: impl Fn() -> bool) {
        let start = Instant::now();
        while !condition() {
            assert!(
                start.elapsed() < Duration::from_secs(45),
                "worker lifecycle timed out"
            );
            thread::sleep(Duration::from_millis(20));
        }
    }

    #[test]
    fn modes_persist_and_never_evict_active_work() {
        let path =
            std::env::temp_dir().join(format!("privacybro-mode-{}.json", std::process::id()));
        fs::write(&path, b"invalid").unwrap();
        assert_eq!(load(&path), Mode::Balanced);
        assert_eq!(IDLE.as_secs(), 900);
        let idle = Duration::from_millis(500);
        let manager = Engines::start(Some(path.clone()), idle);
        let state = || manager.control.state.lock().unwrap();
        assert_eq!(manager.mode(), Mode::Balanced);
        wait_until(|| state().deadline.is_some());
        let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("../PrivacyBro-Frontier/01.png");
        let image = fs::read(fixture).unwrap();
        let screenshot = |workers: &Workers| {
            let result = workers.image.scan(image.clone()).unwrap();
            assert_eq!(result.ner, "model");
            assert!(!result.masks.is_empty());
            serde_json::to_value(result.masks).unwrap()
        };
        let (initial, expected) = manager.scan(|workers| {
            assert!(Arc::ptr_eq(&workers.image.0, &workers.text.0));
            assert!(workers.image.loaded() && workers.text.loaded());
            thread::sleep(idle + Duration::from_millis(50));
            let masks = screenshot(workers);
            let state = state();
            assert!(state.deadline.is_none());
            (Arc::downgrade(state.cached.as_ref().unwrap()), masks)
        });
        wait_until(|| initial.upgrade().is_none());
        assert!(state().cached.is_none());
        let scan = || {
            manager.scan(|workers| {
                assert!(screenshot(workers) == expected);
                let (hits, failed) = workers.text.scan("Mira Finch, mira@example.org");
                assert!(!failed && !hits.is_empty());
                assert!(workers.text.loaded());
            })
        };
        scan();
        assert!(state().deadline.is_some());
        manager.set(Mode::Performance).unwrap();
        wait_until(|| {
            let pair = state().cached.clone().unwrap();
            pair.image.loaded() && pair.text.loaded()
        });
        thread::sleep(idle + Duration::from_millis(50));
        assert!(state().cached.is_some() && load(&path) == Mode::Performance);
        manager.scan(|workers| {
            assert!(screenshot(workers) == expected);
            manager.set(Mode::MemorySaver).unwrap();
            assert!(state().cached.is_none());
            assert!(workers.image.loaded() && workers.text.loaded());
        });
        scan();
        assert!(state().cached.is_none());
        drop(manager);

        let reopened = Engines::new(Some(path.clone()));
        assert_eq!(reopened.mode(), Mode::MemorySaver);
        assert!(reopened.control.state.lock().unwrap().cached.is_none());
        fs::remove_file(path).unwrap();
    }
}
