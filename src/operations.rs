use std::fs;
use std::io;
use std::path::Path;

pub fn create_directory(path: &Path) -> io::Result<()> {
    fs::create_dir(path)?;
    println!("Directory created successfully!");
    Ok(())
}

pub fn create_file(path: &Path) -> io::Result<()> {
    fs::File::create(path)?;
    println!("File created successfully!");
    Ok(())
}

pub fn delete_file(path: &Path) -> io::Result<()> {
    if path.is_dir() {
        fs::remove_dir(path)?;
    } else {
        fs::remove_file(path)?;
    }

    println!("Deleted successfully!");
    Ok(())
}

pub fn copy_file(source: &Path, destination: &Path) -> io::Result<()> {
    fs::copy(source, destination)?;
    println!("File copied successfully!");
    Ok(())
}

pub fn move_file(source: &Path, destination: &Path) -> io::Result<()> {
    fs::rename(source, destination)?;
    println!("File moved successfully!");
    Ok(())
}
