use std::fs;
use std::io;
use std::path::Path;

pub fn ensure_dir_exists<P: AsRef<Path>>(path: P) -> io::Result<()> {
    let path = path.as_ref();
    if !path.exists() {
        fs::create_dir_all(path)?;
    }
    Ok(())
}

pub fn get_file_extension<P: AsRef<Path>>(path: P) -> Option<String> {
    path.as_ref()
        .extension()
        .and_then(|ext| ext.to_str())
        .map(|ext| ext.to_lowercase())
}

pub fn copy_file_with_backup<P: AsRef<Path>>(src: P, dst: P) -> io::Result<()> {
    let dst = dst.as_ref();
    if dst.exists() {
        let backup_path = format!("{}.backup", dst.display());
        fs::copy(dst, &backup_path)?;
    }
    fs::copy(src, dst)?;
    Ok(())
}

pub fn list_main_directories() -> io::Result<Vec<String>> {
    let mut directories = Vec::new();

    // Start from the filesystem root
    let root = if cfg!(windows) {
        // On Windows, list available drive letters
        for drive in b'A'..=b'Z' {
            let drive_path = format!("{}:\\", drive as char);
            if Path::new(&drive_path).exists() {
                directories.push(drive_path);
            }
        }
        return Ok(directories);
    } else {
        // Unix-like systems (Linux, macOS, etc.)
        Path::new("/")
    };

    if root.is_dir() {
        for entry in fs::read_dir(root)? {
            let entry = entry?;
            let path = entry.path();
            if path.is_dir() {
                if let Some(dir_name) = path.file_name().and_then(|name| name.to_str()) {
                    // Skip hidden directories and common system directories that may cause issues
                    if !dir_name.starts_with('.') && dir_name != "proc" && dir_name != "dev" {
                        directories.push(format!("/{}", dir_name));
                    }
                }
            }
        }
    }

    directories.sort();
    Ok(directories)
}