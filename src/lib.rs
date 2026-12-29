#![allow(nonstandard_style)]

// Imports
use colored::{Color, Colorize};
use std::{
    env, fs, io,
    net::{IpAddr, UdpSocket},
    path::{Component, Path, PathBuf},
    sync::{LazyLock, Mutex, OnceLock},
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

pub static CurrentRoom: Mutex<String> = Mutex::new(String::new());

pub static SelfIpAddr: LazyLock<io::Result<IpAddr>> = LazyLock::new(|| {
    let socket = UdpSocket::bind("0.0.0.0:0").map_err(|E| {
        crate::DebugLog(
            &format!("[ERROR] [CRATE_SelfIpAddr] {}", E.to_string()),
            Color::Red,
        );
        io::Error::new(E.kind(), E.to_string())
    })?;

    socket.connect("8.8.8.8:80").map_err(|E| {
        crate::DebugLog(
            &format!("[ERROR] [CRATE_SelfIpAddr] {}", E.to_string()),
            Color::Red,
        );

        E
    })?;
    Ok(socket
        .local_addr()
        .map_err(|E| {
            crate::DebugLog(
                &format!("[ERROR] [CRATE_SelfIpAddr] {}", E.to_string()),
                Color::Red,
            );

            E
        })?
        .ip())
});

pub static MAGIC: LazyLock<String> = LazyLock::new(|| {
    let VERSION = env!("CARGO_PKG_VERSION");
    String::from(format!("BixSync-{}", VERSION))
});

pub static MANIFEST_LOCK: Mutex<()> = Mutex::new(());
pub static GLOBAL_CONFIG_LOCK: Mutex<()> = Mutex::new(());

pub static SYNC_FOLDER_LOCATION: OnceLock<String> = OnceLock::new();
pub static CONFIG_FOLDER_LOCATION: OnceLock<String> = OnceLock::new();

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
pub struct GlobalConfigStructure {
    pub current_room: String,
    pub room_data: Vec<RoomDataStructure>,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct RoomDataStructure {
    pub id: String,
    pub pass: String,
}

// Functions
pub fn BASE_SYNC_FOLDER_LOCATION() -> String {
    let HOME_DIR = env::var("HOME").unwrap_or_else(|E| {
        DebugLog(
            &format!("[ERROR] [SYNC_FOLDER_LOCATION] HOME not set: {}", E),
            Color::Red,
        );
        std::process::exit(1);
    });

    let SYNC_FOLDER = PathBuf::from(HOME_DIR).join("BixSync");

    if let Err(E) = fs::create_dir_all(&SYNC_FOLDER) {
        DebugLog(
            &format!("[ERROR] [SYNC_FOLDER_LOCATION] Failed to create dir: {}", E),
            Color::Red,
        );
        std::process::exit(1);
    }

    SYNC_FOLDER.to_string_lossy().into_owned()
}

pub fn BASE_CONFIG_FOLDER_LOCATION() -> String {
    let HOME_DIR = env::var("HOME").unwrap_or_else(|E| {
        DebugLog(
            &format!("[ERROR] [CONFIG_FOLDER_LOCATION] HOME not set: {}", E),
            Color::Red,
        );
        std::process::exit(1);
    });

    let CONFIG_DIR = PathBuf::from(HOME_DIR).join(".config").join("bixsync");

    if let Err(E) = fs::create_dir_all(&CONFIG_DIR) {
        DebugLog(
            &format!(
                "[ERROR] [CONFIG_FOLDER_LOCATION] Failed to create dir: {}",
                E
            ),
            Color::Red,
        );
        std::process::exit(1);
    }

    CONFIG_DIR.to_string_lossy().into_owned()
}

pub fn GLOBAL_CONFIG_FILE() -> String {
    PathBuf::from(&BASE_CONFIG_FOLDER_LOCATION())
        .join("config.json")
        .to_string_lossy()
        .into_owned()
}

pub fn PEERS_FILE() -> String {
    let PATH = match CONFIG_FOLDER_LOCATION.get() {
        Some(X) => X,
        None => {
            DebugLog(
                "[ERROR] [PEERS_FILE()]: CONFIG_FOLDER_LOCATION is empty",
                Color::Red,
            );
            std::process::exit(1)
        }
    };

    PathBuf::from(PATH)
        .join("peers.json")
        .to_string_lossy()
        .into_owned()
}

pub fn MANIFEST_FILE() -> String {
    let PATH = match CONFIG_FOLDER_LOCATION.get() {
        Some(X) => X,
        None => {
            DebugLog(
                "[ERROR] [MANIFEST_FILE()]: CONFIG_FOLDER_LOCATION is empty",
                Color::Red,
            );
            std::process::exit(1)
        }
    };

    PathBuf::from(PATH)
        .join(MANIFEST_FILE_NAME)
        .to_string_lossy()
        .into_owned()
}

pub fn DebugLog(msg: &str, color: Color) {
    println!("{} {}", "[DEBUG]".color(Color::Blue), msg.color(color));
}

pub fn ThreadReady() {
    match ThreadCounter.lock() {
        Ok(mut count) => {
            *count = count.saturating_add(1);
            if *count == 4 {
                DebugLog("Thread starging finished", Color::Yellow);
            }
        }
        Err(E) => {
            DebugLog(&format!("[ERROR] [THREAD_READY] {}", E), Color::Red);
        }
    }
}

pub fn PathValidator(PATH: &Path) -> bool {
    !PATH.components().any(|X| X == Component::ParentDir)
}

pub fn ManifestNameValidator(NAME: &str) -> bool {
    !NAME.is_empty() && NAME != "." && NAME != ".." && !NAME.contains('/') && !NAME.contains('\\')
}
