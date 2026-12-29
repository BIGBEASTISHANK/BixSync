use colored::Color;
use notify::{Event, RecursiveMode, Result, Watcher};
use std::{
    collections::HashMap,
    fs,
    io,
    path::{Path, PathBuf},
    sync::mpsc,
    thread,
    time::{Duration, Instant},
};

#[derive(Debug)]
struct PendingEvent {
    create: bool,
    remove: bool,
    write: bool,
    last_event: Instant,
}

pub fn init() -> io::Result<()> {
    // Folder checker / creator
    let SYNC_FOLDER_LOCATION_GETTER = match crate::SYNC_FOLDER_LOCATION.get() {
        Some(X) => X,
        None => {
            return Err(io::Error::new(
                io::ErrorKind::NotFound,
                "SYNC_FOLDER_LOCATION value not found",
            ));
        }
    };

    let PATH = Path::new(SYNC_FOLDER_LOCATION_GETTER);

    if !PATH.exists() {
        fs::create_dir_all(PATH)?;
    }

    // Create a channel to receive the events.
    let (TX, RX) = mpsc::channel::<Result<Event>>();

    let mut watcher = notify::recommended_watcher(TX).map_err(|E| {
        crate::DebugLog(
            &format!("[ERROR] [FOLDER_WATCHER] {}", E.to_string()),
            Color::Red,
        );
        io::Error::other(E.to_string())
    })?;

    watcher.watch(PATH, RecursiveMode::Recursive).map_err(|E| {
        crate::DebugLog(
            &format!("[ERROR] [FOLDER_WATCHER] {}", E.to_string()),
            Color::Red,
        );
        io::Error::other(E.to_string())
    })?;

    // Debug message
    crate::DebugLog("FolderWatcher started", Color::BrightMagenta);
    crate::ThreadReady();

    // Pending events
    let mut pending: HashMap<PathBuf, PendingEvent> = HashMap::new();

    // Wait for DEBOUNCE after last event before processing
    let DEBOUNCE = Duration::from_millis(100);

    loop {
        let NOW = Instant::now();

        let WAIT = pending
            .values()
            .map(|event| {
                DEBOUNCE
                    .checked_sub(NOW.duration_since(event.last_event))
                    .unwrap_or(Duration::ZERO)
            })
            .min()
            .unwrap_or(Duration::from_secs(60));

        // Calculate how long to wait for the next event or pending-event timeout
        match RX.recv_timeout(WAIT) {
            Ok(Ok(EVENT)) => {
                if EVENT.paths.is_empty() {
                    continue;
                }

                for EVENT_PATH in EVENT.paths {
                    // Ignore temporary files
                    if EVENT_PATH
                        .file_name()
                        .and_then(|name| name.to_str())
                        .is_some_and(|name| {
                            name.starts_with(".goutputstream-")
                                || name.ends_with('~')
                                || name.ends_with(".swp")
                                || name.ends_with(".swo")
                                || name.ends_with(".tmp")
                                || name.ends_with(".bixsync")
                        })
                    {
                        continue;
                    }

                    if EVENT_PATH.is_dir() {
                        continue;
                    }

                    let ENTRY = pending
                        .entry(EVENT_PATH.clone())
                        .or_insert_with(|| PendingEvent {
                            create: false,
                            remove: false,
                            write: false,
                            last_event: Instant::now(),
                        });

                    ENTRY.last_event = Instant::now();

                    match EVENT.kind {
                        // Create
                        notify::EventKind::Create(_) => {
                            ENTRY.create = true;
                        }

                        // Delete
                        notify::EventKind::Remove(_) => {
                            ENTRY.remove = true;
                        }

                        // Rename / move
                        notify::EventKind::Modify(notify::event::ModifyKind::Name(_)) => {
                            if !EVENT_PATH.exists() {
                                ENTRY.remove = true;
                            } else {
                                ENTRY.write = true;
                            }
                        }

                        // Write / edit
                        notify::EventKind::Modify(notify::event::ModifyKind::Data(_)) => {
                            ENTRY.write = true;
                        }

                        // Other
                        _ => {}
                    }
                }
            }

            // Watcher reported an error
            Ok(Err(e)) => {
                crate::DebugLog(&format!("Watch error: {:?}", e), Color::Red);
            }

            // No event arrived before the timeout
            Err(mpsc::RecvTimeoutError::Timeout) => {}

            // Event channel was disconnected
            Err(mpsc::RecvTimeoutError::Disconnected) => {
                break;
            }
        }

        // Process pending events
        let NOW = Instant::now();

        let EXPIRED: Vec<PathBuf> = pending
            .iter()
            .filter(|(_, EVENT)| NOW.duration_since(EVENT.last_event) >= DEBOUNCE)
            .map(|(EVENT_PATH, _)| EVENT_PATH.clone())
            .collect();

        // Find events that have been quiet for DEBOUNCE
        for EVENT_PATH in EXPIRED {
            if let Some(EVENT) = pending.remove(&EVENT_PATH) {
                if EVENT_PATH.exists() {
                    // Edit / create
                    if EVENT.write || EVENT.create {
                        let Some(PATH_STR) = EVENT_PATH.to_str() else {
                            crate::DebugLog(
                                &format!(
                                    "[ERROR] [FOLDER_WATCHER] Non-UTF-8 path: {:?}",
                                    EVENT_PATH
                                ),
                                Color::Red,
                            );
                            continue;
                        };

                        let REL_PATH = PATH_STR
                            .replace(SYNC_FOLDER_LOCATION_GETTER, "")
                            .trim_start_matches('/')
                            .to_string();

                        // Check if file should be ignored
                        let SHOULD_IGNORE = {
                            let mut IGNORE = crate::IgnoreFileSync.lock().map_err(|E| {
                                crate::DebugLog(
                                    &format!("[ERROR] [FOLDER_WATCHER] {}", E.to_string()),
                                    Color::Red,
                                );
                                io::Error::other(E.to_string())
                            })?;

                            if let Some(INDEX) = IGNORE.iter().position(|path| path == &REL_PATH) {
                                IGNORE.remove(INDEX);
                                true
                            } else {
                                false
                            }
                        };

                        if SHOULD_IGNORE {
                            continue;
                        }

                        // Debug Logs
                        println!();
                        crate::DebugLog(
                            &format!("Event Captured at: {}. Processing...", PATH_STR),
                            Color::Yellow,
                        );

                        if let Err(E) = crate::manifest::manifestUpdate(&REL_PATH, None) {
                            crate::DebugLog(
                                &format!("[ERROR] [FOLDER_WATCHER] Manifest update failed: {}", E),
                                Color::Red,
                            );
                            continue;
                        }

                        // Open peers list
                        let PEERS = crate::peers::LoadPears();

                        for iter in PEERS {
                            let PATH = EVENT_PATH
                                .to_str()
                                .ok_or_else(|| {
                                    crate::DebugLog(
                                        &format!("[ERROR] [FOLDER_WATCHER] {:?}", EVENT_PATH),
                                        Color::Red,
                                    );
                                    io::Error::new(
                                        std::io::ErrorKind::InvalidData,
                                        format!("[ERROR] [FOLDER_WATCHER] {:?}", EVENT_PATH),
                                    )
                                })?
                                .to_string();
                            let PEER = iter.to_string();

                            thread::spawn(move || {
                                match crate::sync::sendFile::init(PATH, PEER.clone()) {
                                    Ok(_) => {}
                                    Err(E) => {
                                        crate::DebugLog(
                                            &format!("Failed to send file to {}: {}", PEER, E),
                                            Color::Red,
                                        );
                                    }
                                }
                            });
                        }

                        // Debug Logs
                        crate::DebugLog("Initiated sync with all online clients", Color::Yellow);
                        println!();
                    }
                } else if EVENT.remove {
                    // Debug Logs
                    println!();
                    crate::DebugLog(
                        &format!(
                            "Delete event Captured at: {} | Dropped processing.",
                            EVENT_PATH.to_string_lossy()
                        ),
                        Color::Yellow,
                    );
                }
            }
        }
    }

    Ok(())
}
