use std::io;
use colored::Color;

pub fn init() -> io::Result<()> {
    // Manifest check
    crate::manifest::init()?;
    crate::DebugLog("Manifest Check Complete", Color::BrightMagenta);
    
    Ok(())
}
