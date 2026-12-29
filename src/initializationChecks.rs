use colored::Color;
use std::{fs, io, path::Path};

// Init function
pub fn init() -> io::Result<()> {
    // Global Config checker
    globalConfigChecker()?;
    crate::DebugLog("Global config check complete", Color::BrightMagenta);

    // Get current room
    getCurrentRoom()?;
    crate::DebugLog(
        &format!(
            "Got current room: \"{}\"",
            crate::CurrentRoom
                .lock()
                .map_err(|E| io::Error::other(E.to_string()))?
        ),
        Color::BrightMagenta,
    );

    // Manifest check
    crate::manifest::init()?;
    crate::DebugLog("Manifest check complete", Color::BrightMagenta);

    Ok(())
}

// Global config checker
fn globalConfigChecker() -> io::Result<()> {
    // Locking global config lock
    let _LOCK = crate::GLOBAL_CONFIG_LOCK
        .lock()
        .map_err(|E| io::Error::other(format!("[GLOBAL_CONFIG_CHECKER] {}", E.to_string())))?;

    let GCF_CLONE = crate::GLOBAL_CONFIG_FILE().clone();
    let PATH = Path::new(&GCF_CLONE);

    if !PATH.exists() {
        let CONFIG = crate::GlobalConfigStructure {
            current_room: String::from("public"),
            room_data: Vec::new(),
        };

        let JSON = serde_json::to_string_pretty(&CONFIG)?;

        fs::write(PATH, JSON)?;
    }

    Ok(())
}

// Get current room
fn getCurrentRoom() -> io::Result<()> {
    let _LOCK = crate::GLOBAL_CONFIG_LOCK.lock().map_err(|E| {
        crate::DebugLog(
            &format!("[ERROR] [INITIALIZATION_CHECK] {}", E.to_string()),
            Color::Red,
        );

        io::Error::other(E.to_string())
    })?;

    let GLOBAL_CONFIG_FILE = fs::File::open(crate::GLOBAL_CONFIG_FILE())?;

    let JSON: crate::GlobalConfigStructure = serde_json::from_reader(&GLOBAL_CONFIG_FILE)?;

    let mut CR = crate::CurrentRoom
        .lock()
        .map_err(|E| io::Error::other(E.to_string()))?;

    *CR = JSON.current_room.to_string();

    // Set file locations
    match crate::CONFIG_FOLDER_LOCATION.set(format!(
        "{}/{}",
        crate::BASE_CONFIG_FOLDER_LOCATION(),
        &JSON.current_room
    )) {
        Ok(_) => {}
        Err(E) => return Err(io::Error::other(E.to_string())),
    }

    match crate::SYNC_FOLDER_LOCATION.set(format!(
        "{}/{}",
        crate::BASE_SYNC_FOLDER_LOCATION(),
        &JSON.current_room
    )) {
        Ok(_) => {}
        Err(E) => return Err(io::Error::other(E.to_string())),
    }

    Ok(())
}
