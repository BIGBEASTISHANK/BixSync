use std::io::Result;
use colored::Color;

pub fn init() -> Result<()> {
    // Manifest check
    crate::manifest::init()?;
    crate::DebugLog("Manifest Check Complete", Color::BrightMagenta);
    
    Ok(())
}
