#![allow(nonstandard_style)]

// Imports
use colored::{Color, Colorize};
use std::{
    env, fs, net::{IpAddr, UdpSocket}, path::PathBuf, sync::{LazyLock, Mutex},
};

use serde::{Deserialize, Serialize};

pub mod folderWatcher;
pub mod manifest;
pub mod peers;
pub mod sync;

// Variables
pub const PORT: u16 = 2637;
pub const MANIFEST_FILE_NAME: &str = "manifest.json";

pub static IgnoreFileSync: Mutex<Vec<String>> = Mutex::new(vec![]);

pub static SelfIpAddr: LazyLock<IpAddr> = LazyLock::new(|| {
    let socket = UdpSocket::bind("0.0.0.0:0").unwrap();
    socket.connect("8.8.8.8:80").unwrap();
    socket.local_addr().unwrap().ip()
});

// Debug Variables
#[cfg(debug_assertions)]
static ThreadCounter: Mutex<i8> = Mutex::new(0);

// Structure
#[derive(Serialize, Deserialize, Debug)]
pub struct ManifestStructure {
    file: String,
    updateId: i32,
}

// Functions
pub fn SYNC_FOLDER_LOCATION() -> String {
    let HOME_DIR = env::var("HOME")
        .expect("Home directory not found");

    let SYNC_FOLDER = PathBuf::from(HOME_DIR).join("BixSync");

    fs::create_dir_all(&SYNC_FOLDER)
        .expect("Failed to create BixSync directory");

    SYNC_FOLDER.to_string_lossy().into_owned()
}

pub fn PEERS_FILE() -> String {
    let HOME_DIR = env::var("HOME")
        .expect("Home directory not found");

    let CONFIG_DIR = PathBuf::from(HOME_DIR)
        .join(".config")
        .join("bixsync");

    fs::create_dir_all(&CONFIG_DIR)
        .expect("Failed to create BixSync config directory");

    CONFIG_DIR.join("peers.json").to_string_lossy().into_owned()
}

pub fn MANIFEST_FILE() -> String {
    let HOME_DIR = env::var("HOME")
        .expect("Home directory not found");

    let CONFIG_DIR = PathBuf::from(HOME_DIR)
        .join(".config")
        .join("bixsync");

    fs::create_dir_all(&CONFIG_DIR)
        .expect("Failed to create BixSync config directory");

    CONFIG_DIR.join(MANIFEST_FILE_NAME).to_string_lossy().into_owned()
}

#[cfg(debug_assertions)]
pub fn DebugLog(msg: &str, color: Color) {
    println!("{} {}","[DEBUG]".color(Color::Blue), msg.color(color));
}

#[cfg(debug_assertions)]
pub fn ThreadReady() {
    let mut count = ThreadCounter.lock().unwrap();
    *count += 1;

    if *count == 4 {
        // Debug Logsc
        DebugLog("Thread starging finished", Color::Yellow);
    }
}
