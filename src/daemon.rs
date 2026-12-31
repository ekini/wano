//! Reapply the matching profile when the set of connected outputs changes.

use std::cell::Cell;
use std::fs;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use anyhow::{Context as _, Result};
use calloop::{EventLoop, channel};
use calloop_wayland_source::WaylandSource;
use log::{error, info, warn};
use notify::{RecursiveMode, Watcher};
use signal_hook::consts::{SIGHUP, SIGINT, SIGTERM};

use crate::config::{Config, Output};
use crate::matching::{best_match, fingerprint};
use crate::wl::{ApplyOutcome, HeadId, OutputState, Wayland};

/// The connected outputs last acted on, the arrival count at the time, and what
/// the matching profile said about them.
type Applied = (Vec<HeadId>, u64, Option<Vec<Output>>);

#[derive(Debug, Clone, Copy)]
enum Wake {
    Reload,
    Quit,
}

pub fn run(path: PathBuf) -> Result<()> {
    let Wayland { conn, queue, mut state } = Wayland::connect()?;
    let qh = queue.handle();

    let mut event_loop: EventLoop<OutputState> = EventLoop::try_new()?;
    let handle = event_loop.handle();
    WaylandSource::new(conn, queue).insert(handle.clone()).map_err(|e| e.error)?;

    let reload = Rc::new(Cell::new(false));
    let quit = Rc::new(Cell::new(false));

    // One channel for everything that is not a Wayland event.
    let (tx, rx) = channel::channel::<Wake>();

    // Watch the directory rather than the file: a rename-into-place (what
    // Config::save and most editors do) would break a watch on the file itself.
    // Everything else in that directory has to be filtered back out, or an
    // unrelated file would trigger a reload. A symlinked config changes where it
    // points, so that is watched too.
    let mut watched_files = vec![path.clone()];
    watched_files.extend(fs::canonicalize(&path).ok().filter(|real| *real != path));
    let watched_dirs: Vec<PathBuf> =
        watched_files.iter().map(|f| f.parent().unwrap_or(Path::new(".")).to_path_buf()).collect();
    let watch_tx = tx.clone();
    let mut watcher = notify::recommended_watcher(move |event: notify::Result<notify::Event>| match event {
        Ok(event) => {
            if wrote(&event) && event.paths.iter().any(|p| watched_files.contains(p)) {
                let _ = watch_tx.send(Wake::Reload);
            }
        }
        Err(e) => error!("config watch failed: {e}"),
    })?;
    // The directory may not exist until the first save, which must not be missed.
    for dir in &watched_dirs {
        let watching = fs::create_dir_all(dir)
            .map_err(notify::Error::from)
            .and_then(|()| watcher.watch(dir, RecursiveMode::NonRecursive));
        if let Err(e) = watching {
            warn!("not watching {}: {e}", dir.display());
        }
    }

    // calloop 0.14's own signal source needs an unpublished nix, so signals go
    // through the same channel from a dedicated thread.
    let mut signals = signal_hook::iterator::Signals::new([SIGHUP, SIGINT, SIGTERM])?;
    std::thread::Builder::new().name("signals".into()).spawn(move || {
        for signal in signals.forever() {
            let wake = if signal == SIGHUP { Wake::Reload } else { Wake::Quit };
            if tx.send(wake).is_err() {
                break;
            }
        }
    })?;

    handle
        .insert_source(rx, {
            let reload = reload.clone();
            let quit = quit.clone();
            move |event, _, _| match event {
                channel::Event::Msg(Wake::Reload) => reload.set(true),
                channel::Event::Msg(Wake::Quit) => quit.set(true),
                channel::Event::Closed => {}
            }
        })
        .map_err(|e| e.error)?;

    let mut text = Config::read(&path)?;
    let mut config = Config::parse(&text).with_context(|| format!("in {}", path.display()))?;
    info!("loaded {} profile(s) from {}", config.profiles.len(), path.display());

    let mut applied: Option<Applied> = None;
    let mut generation = state.generation;
    let mut evaluate = true;

    while !quit.get() {
        // A watch event only means the file was touched: reload when its contents
        // really changed, so a rewrite with identical contents costs nothing.
        if reload.replace(false) {
            match Config::read(&path) {
                Ok(new_text) if new_text == text => {}
                Ok(new_text) => match Config::parse(&new_text) {
                    Ok(new) => {
                        info!("reloaded {} profile(s)", new.profiles.len());
                        text = new_text;
                        config = new;
                        evaluate = true;
                    }
                    Err(e) => error!("keeping the previous config: {e:#}"),
                },
                Err(e) => error!("keeping the previous config: {e:#}"),
            }
        }

        if state.generation != generation {
            generation = state.generation;
            evaluate = true;
        }

        if let Some(outcome) = state.take_outcome() {
            match outcome {
                ApplyOutcome::Succeeded => info!("configuration applied"),
                ApplyOutcome::Failed => warn!("compositor rejected the configuration"),
                ApplyOutcome::Cancelled => {
                    applied = None;
                    evaluate = true;
                }
            }
        }

        if evaluate {
            evaluate = false;
            apply_matching(&mut state, &qh, &config, &mut applied);
        }

        event_loop.dispatch(None, &mut state).context("event loop failed")?;
    }

    info!("exiting");
    Ok(())
}

/// Whether a watch event is a write. Reads must not count: inotify reports the
/// open that reloading does, which would feed the reload that caused it.
fn wrote(event: &notify::Event) -> bool {
    event.kind.is_modify() || event.kind.is_create() || event.kind.is_remove()
}

/// Apply the best-matching profile, but only when the set of connected outputs or
/// the settings the config has for it differ from the last ones acted on. Layout
/// changes that leave both intact — the arranger applying a drag, a manual
/// `swaymsg output`, or saving some other profile — are left alone.
fn apply_matching(
    state: &mut OutputState,
    qh: &wayland_client::QueueHandle<OutputState>,
    config: &Config,
    applied: &mut Option<Applied>,
) {
    let snapshot = state.snapshot();
    if snapshot.heads.is_empty() {
        return;
    }
    let matched = best_match(config, &snapshot.heads);
    let current = (fingerprint(&snapshot.heads), state.arrivals, matched.as_ref().map(|m| m.profile.outputs.clone()));
    if applied.as_ref() == Some(&current) {
        return;
    }

    match matched {
        Some(m) => {
            let name = m.profile.name.clone();
            match m.settings(&snapshot.heads) {
                Ok(settings) => {
                    info!("applying profile {name}");
                    if let Err(e) = state.configure(qh, &settings) {
                        error!("cannot apply profile {name}: {e:#}");
                        return;
                    }
                }
                Err(e) => {
                    error!("profile {name} is invalid: {e:#}");
                    return;
                }
            }
        }
        None => {
            let outputs: Vec<String> = snapshot.heads.iter().map(|h| h.id.to_string()).collect();
            warn!("no profile matches the connected outputs: {}", outputs.join(", "));
            warn!("run `wano save <name>` to remember the current arrangement");
        }
    }
    // Either way, don't reconsider this until something changes again.
    *applied = Some(current);
}

#[cfg(test)]
mod tests {
    use notify::event::{AccessKind, AccessMode, CreateKind, DataChange, EventKind, ModifyKind, RenameMode};

    use super::wrote;

    fn event(kind: EventKind) -> notify::Event {
        notify::Event::new(kind)
    }

    #[test]
    fn only_writes_trigger_a_reload() {
        assert!(!wrote(&event(EventKind::Access(AccessKind::Open(AccessMode::Any)))));
        assert!(wrote(&event(EventKind::Modify(ModifyKind::Data(DataChange::Any)))));
        assert!(wrote(&event(EventKind::Modify(ModifyKind::Name(RenameMode::To)))));
        assert!(wrote(&event(EventKind::Create(CreateKind::File))));
    }
}
