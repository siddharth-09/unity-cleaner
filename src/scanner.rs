use std::path::{Path, PathBuf};
use tokio::sync::mpsc::UnboundedSender;
use walkdir::WalkDir;
use crate::messages::AppMessage;

#[cfg(target_os = "macos")]
pub fn get_root_paths() -> Vec<PathBuf> {
    let mut paths = vec![];
    if let Ok(home) = std::env::var("HOME") {
        paths.push(PathBuf::from(home));
    }
    paths.push(PathBuf::from("/Volumes"));
    paths
}

#[cfg(target_os = "windows")]
pub fn get_root_paths() -> Vec<PathBuf> {
    ('A'..='Z')
        .map(|drive| format!("{}:\\", drive))
        .map(PathBuf::from)
        .filter(|path| path.exists())
        .collect()
}

#[cfg(all(not(target_os = "windows"), not(target_os = "macos")))]
pub fn get_root_paths() -> Vec<PathBuf> {
    vec![PathBuf::from("/")]
}

fn has_meta_files(assets_path: &Path) -> bool {
    if let Ok(entries) = std::fs::read_dir(assets_path) {
        for entry in entries.flatten() {
            if entry.path().extension() == Some(std::ffi::OsStr::new("meta")) {
                return true;
            }
        }
    }
    false
}

pub fn is_unity_project(dir_path: &Path) -> bool {
    let assets_path = dir_path.join("Assets");
    let project_settings_path = dir_path.join("ProjectSettings");
    
    if !assets_path.is_dir() || !project_settings_path.is_dir() {
        return false;
    }
    
    has_meta_files(&assets_path)
}

fn should_skip_directory(name: &str) -> bool {
    if name.starts_with('.') {
        return true;
    }
    
    let skip_list = [
        "Assets", "Library", "Temp", "Logs", "obj", "Builds",
        "System", "private", "cores", "dev", "Applications", "Network",
        "Windows", "Program Files", "Program Files (x86)", "ProgramData",
        "$Recycle.Bin", "System Volume Information",
        "node_modules", ".git", ".svn", "__pycache__",
    ];
    
    skip_list.contains(&name)
}

pub async fn scan_for_unity_projects(
    tx: UnboundedSender<AppMessage>,
) -> Result<(), Box<dyn std::error::Error>> {
    let root_paths = get_root_paths();
    
    for root in root_paths {
        for entry in WalkDir::new(&root)
            .follow_links(false)
            .into_iter()
            .filter_entry(|e| {
                let name = e.file_name().to_str().unwrap_or("");
                !should_skip_directory(name)
            })
        {
            match entry {
                Ok(entry) => {
                    if entry.file_type().is_dir() {
                        if is_unity_project(entry.path()) {
                            tx.send(AppMessage::ProjectFound {
                                path: entry.path().to_path_buf(),
                            }).ok();
                        }
                        tx.send(AppMessage::DirectoryChecked).ok();
                    }
                }
                Err(_) => {}
            }
        }
    }
    
    tx.send(AppMessage::ScanComplete)?;
    Ok(())
}