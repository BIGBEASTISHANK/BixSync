#![allow(nonstandard_style)]

// Imports
use colored::{Color, Colorize};
use std::{
    env, fs,
    io::{self, Error},
    net::{IpAddr, UdpSocket},
    path::{Component, Path, PathBuf},
    sync::{LazyLock, Mutex},
};

use serde::{Deserialize, Serialize};

pub mod folderWatcher;
pub mod initializationChecks;
pub mod manifest;
pub mod peers;
pub mod sync;

// Variables
pub const PORT: u16 = 2637;
pub const MANIFEST_FILE_NAME: &str = "manifest.json";

pub static IgnoreFileSync: Mutex<Vec<String>> = Mutex::new(vec![]);

pub static SelfIpAddr: LazyLock<io::Result<IpAddr>> = LazyLock::new(|| {
    let socket = UdpSocket::bind("0.0.0.0:0").map_err(|E| {
        crate::DebugLog(
            &format!("[ERROR] [CRATE_SelfIpAddr] {}", E.to_string()),
            Color::Red,
        );
        Error::new(E.kind(), E.to_string())
    })?;

    socket.connect("8.8.8.8:80").map_err(|E| {
        crate::DebugLog(
            &format!("[ERROR] [CRATE_SelfIpAddr] {}", E.to_string()),
            Color::Red,
        );
        Error::new(E.kind(), E.to_string())
    })?;
    Ok(socket
        .local_addr()
        .map_err(|E| {
            crate::DebugLog(
                &format!("[ERROR] [CRATE_SelfIpAddr] {}", E.to_string()),
                Color::Red,
            );
            Error::new(E.kind(), E.to_string())
        })?
        .ip())
});

pub static MAGIC: LazyLock<String> = LazyLock::new(|| {
    let VERSION = env!("CARGO_PKG_VERSION");
    String::from(format!("BixSync-{}", VERSION))
});

pub static MANIFEST_LOCK: Mutex<()> = Mutex::new(());

// Debug Variables
static ThreadCounter: Mutex<i8> = Mutex::new(0);

// Structure
#[derive(Serialize, Deserialize, Debug)]
pub struct ManifestStructure {
    file: String,
    updateId: i32,
}

// Global config structure
#[derive(Serialize, Deserialize, Debug)]
pub struct GlobalConfig {
    pub current_room: String,
    pub room_data: Vec<RoomData>,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct RoomData {
    pub id: String,
    pub pass: String,
}

// Functions
pub fn SYNC_FOLDER_LOCATION() -> String {
    let HOME_DIR = env::var("HOME").expect("Home directory not found");

    let SYNC_FOLDER = PathBuf::from(HOME_DIR).join("BixSync");

    fs::create_dir_all(&SYNC_FOLDER).expect("Failed to create BixSync directory");

    SYNC_FOLDER.to_string_lossy().into_owned()
}

pub fn CONFIG_FOLDER_LOCATION() -> String {
    let HOME_DIR = env::var("HOME").expect("Home directory not found");

    let CONFIG_DIR = PathBuf::from(HOME_DIR).join(".config").join("bixsync");

    fs::create_dir_all(&CONFIG_DIR).expect("Failed to create BixSync config directory");

    CONFIG_DIR.to_string_lossy().into_owned()
}

pub fn PEERS_FILE() -> String {
    PathBuf::from(CONFIG_FOLDER_LOCATION())
        .join("peers.json")
        .to_string_lossy()
        .into_owned()
}

pub fn MANIFEST_FILE() -> String {
    PathBuf::from(CONFIG_FOLDER_LOCATION())
        .join(MANIFEST_FILE_NAME)
        .to_string_lossy()
        .into_owned()
}

pub fn DebugLog(msg: &str, color: Color) {
    println!("{} {}", "[DEBUG]".color(Color::Blue), msg.color(color));
}

pub fn ThreadReady() {
    let mut count = ThreadCounter.lock().unwrap();
    *count = count.saturating_add(1);

    if *count == 4 {
        // Debug Logs
        DebugLog("Thread starging finished", Color::Yellow);
    }
}

pub fn PathValidator(PATH: &Path) -> bool {
    !PATH.components().any(|X| X == Component::ParentDir)
}

pub fn ManifestNameValidator(NAME: &str) -> bool {
    !NAME.is_empty() && NAME != "." && NAME != ".." && !NAME.contains('/') && !NAME.contains('\\')
}
