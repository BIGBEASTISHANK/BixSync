use std::{
    fs::{self, File},
    io::{self, Read},
    path::Path,
};

use colored::Color;

pub fn init() -> io::Result<()> {
    let MFP_CLONE = crate::MANIFEST_FILE().clone();
    let PATH = Path::new(&MFP_CLONE);
    let FOLDER = match crate::CONFIG_FOLDER_LOCATION.get() {
        Some(X) => X,
        None => {
            return Err(io::Error::new(
                io::ErrorKind::NotFound,
                "[MANIFEST_INIT] CONFIG_FOLDER_LOCATION value not found",
            ));
        }
    };

    if !PATH.exists() {
        match fs::create_dir_all(FOLDER) {
            Ok(_) => {}
            Err(E) => {
                return Err(io::Error::new(
                    E.kind(),
                    format!("[MANIFEST_INIT] {}", E.to_string()),
                ));
            }
        }

        match fs::write(PATH, "[]") {
            Ok(_) => {}
            Err(E) => {
                return Err(io::Error::new(
                    E.kind(),
                    format!("[MANIFEST_INIT] {}", E.to_string()),
                ));
            }
        }
    }

    Ok(())
}

pub fn manifestUpdate(PATH: &str, updateId: Option<i32>) -> io::Result<()> {
    let _LOCK = crate::MANIFEST_LOCK
        .lock()
        .map_err(|_| io::Error::other("Manifest mutex poisoned"))?;

    let mut manifestFile = fs::File::open(crate::MANIFEST_FILE())?;

    let mut manifestBuffer = String::new();
    manifestFile.read_to_string(&mut manifestBuffer)?;

    let mut manifest: Vec<crate::ManifestStructure> = serde_json::from_str(&manifestBuffer)
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
    drop(manifestFile);

    // Finding data and updating data
    if let Some(fileData) = manifest.iter_mut().find(|item| item.file == PATH) {
        match updateId {
            Some(ID) => fileData.updateId = ID,
            None => fileData.updateId = fileData.updateId.saturating_add(1),
        };

        // Debug log
        crate::DebugLog(
            &format!("Update manifest for {}", fileData.file),
            Color::Magenta,
        );
    } else {
        // updateId initialize
        let INITIALIZE_UPDATE_ID = match updateId {
            Some(ID) => ID,
            None => 0,
        };

        // If not present add it
        manifest.push(crate::ManifestStructure {
            file: PATH.to_string(),
            updateId: INITIALIZE_UPDATE_ID,
        });

        // Debug logs
        crate::DebugLog(&format!("Added manifest for {}", PATH), Color::Magenta);
    }

    let JSON = serde_json::to_string_pretty(&manifest).map_err(|E| {
        crate::DebugLog(&format!("[ERROR] [MANIFEST] {}", E.to_string()), Color::Red);
        E
    })?;

    fs::write(crate::MANIFEST_FILE(), JSON)?;
    Ok(())
}

// Manifest comparision
pub fn compareManifest(incomingManifestFile: &mut File, syncFileName: String) -> io::Result<()> {
    // Incoming manifest file
    let mut incomingManifestFileContent = String::new();
    incomingManifestFile.read_to_string(&mut incomingManifestFileContent)?;

    let INCOMING_JSON: Vec<crate::ManifestStructure> =
        serde_json::from_str(&incomingManifestFileContent)?;

    // Self Manifest
    let SELF_MANIFEST_FILE_CONTENT = {
        let _LOCK = crate::MANIFEST_LOCK
            .lock()
            .map_err(|_| io::Error::other("Manifest mutex poisoned"))?;

        fs::read_to_string(crate::MANIFEST_FILE())?
    };

    let SELF_JSON: Vec<crate::ManifestStructure> =
        serde_json::from_str(&SELF_MANIFEST_FILE_CONTENT)?;
    match SELF_JSON.iter().find(|&x| x.file == syncFileName) {
        Some(ENTRY) => {
            for ITER in 0..INCOMING_JSON.len() {
                if INCOMING_JSON[ITER].file == syncFileName {
                    if INCOMING_JSON[ITER].updateId < ENTRY.updateId {
                        return Err(io::Error::new(
                            io::ErrorKind::Other,
                            "Incoming manifest is older than self manifest",
                        ));
                    } else {
                        crate::manifest::manifestUpdate(
                            &syncFileName,
                            Some(INCOMING_JSON[ITER].updateId),
                        )?;
                    }
                }
            }
        }
        None => {
            if let Some(DATA) = INCOMING_JSON.iter().find(|X| X.file == syncFileName) {
                crate::manifest::manifestUpdate(&syncFileName, Some(DATA.updateId))?;
            }
        }
    }

    Ok(())
}
