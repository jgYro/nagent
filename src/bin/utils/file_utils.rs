use std::fs;
use std::io;
use std::path::Path;

pub fn list_directories(path: Option<&str>) -> io::Result<Vec<String>> {
    let mut items = Vec::new();

    let target_path = match path {
        Some(p) => Path::new(p),
        None => {
            // Default behavior: list filesystem root directories
            if cfg!(windows) {
                // On Windows, list available drive letters
                for drive in b'A'..=b'Z' {
                    let drive_path = format!("{}:\\", drive as char);
                    if Path::new(&drive_path).exists() {
                        items.push(drive_path);
                    }
                }
                return Ok(items);
            } else {
                // Unix-like systems (Linux, macOS, etc.)
                Path::new("/")
            }
        }
    };

    if target_path.is_dir() {
        for entry in fs::read_dir(target_path)? {
            let entry = entry?;
            let entry_path = entry.path();
            let entry_name = entry_path
                .file_name()
                .and_then(|name| name.to_str())
                .unwrap_or("?");

            if path.is_some() {
                // When a specific path is provided, list both files and directories
                if entry_path.is_dir() {
                    items.push(format!("{}/", entry_name));
                } else {
                    items.push(entry_name.to_string());
                }
            } else {
                // Default behavior: only directories, skip problematic ones
                if entry_path.is_dir() {
                    if !entry_name.starts_with('.') && entry_name != "proc" && entry_name != "dev" {
                        items.push(format!("/{}", entry_name));
                    }
                }
            }
        }
    }

    items.sort();
    Ok(items)
}
