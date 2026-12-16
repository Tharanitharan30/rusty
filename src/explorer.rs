use std::env;
use std::fs;
use std::io;
use std::path::Path;

pub fn list_directory(path: &Path) -> io::Result<()> {
    let entries = fs::read_dir(path)?;

    println!("\n========== DIRECTORY CONTENTS ==========\n");

    for entry in entries {
        let entry = entry?;
        let metadata = entry.metadata()?;
        let name = entry.file_name();

        if metadata.is_dir() {
            println!("[DIR]  {}", name.to_string_lossy());
        } else {
            println!(
                "[FILE] {} ({} bytes)",
                name.to_string_lossy(),
                metadata.len()
            );
        }
    }

    Ok(())
}

pub fn current_directory() -> io::Result<()> {
    println!("Current directory: {}", env::current_dir()?.display());
    Ok(())
}

pub fn change_directory(path: &Path) -> io::Result<()> {
    env::set_current_dir(path)?;
    println!("Directory changed successfully!");
    Ok(())
}
