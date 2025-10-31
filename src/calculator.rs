use std::path::{Path, PathBuf};
use tokio::sync::mpsc::UnboundedSender;
use walkdir::WalkDir;
use crate::messages::AppMessage;
use crate::models::ItemType;

pub fn calculate_folder_size(path: &Path) -> u64 {
    let mut total = 0u64;
    
    for entry in WalkDir::new(path)
        .follow_links(false)
        .into_iter()
        .filter_map(|e| e.ok())
    {
        if entry.file_type().is_file() {
            if let Ok(metadata) = entry.metadata() {
                total += metadata.len();
            }
        }
    }
    
    total
}

pub fn find_and_calculate_files(project_path: &Path, pattern: &str) -> (bool, u64) {
    let mut total_size = 0u64;
    let mut found_any = false;
    
    let extension = pattern.trim_start_matches("*.");
    
    for entry in WalkDir::new(project_path)
        .follow_links(false)
        .into_iter()
        .filter_map(|e| e.ok())
    {
        if entry.file_type().is_file() {
            if let Some(ext) = entry.path().extension() {
                if ext == extension {
                    found_any = true;
                    if let Ok(metadata) = entry.metadata() {
                        total_size += metadata.len();
                    }
                }
            }
        }
    }
    
    (found_any, total_size)
}

pub async fn calculate_sizes_for_project(
    project_path: PathBuf,
    tx: UnboundedSender<AppMessage>,
) -> Result<(), Box<dyn std::error::Error>> {
    // Calculate total project size
    let total_size = tokio::task::spawn_blocking({
        let path = project_path.clone();
        move || calculate_folder_size(&path)
    }).await?;
    
    tx.send(AppMessage::ProjectSizeCalculated {
        project_path: project_path.clone(),
        size: total_size,
    })?;
    
    // Check and calculate each deletable item
    let items = vec![
        ItemType::Folder { name: "Library" },
        ItemType::Folder { name: "Temp" },
        ItemType::Folder { name: "Logs" },
        ItemType::Folder { name: "obj" },
        ItemType::FilePattern { pattern: "*.cln" },
        ItemType::FilePattern { pattern: "*.csproj" },
    ];
    
    for item_type in items {
        let project_path_clone = project_path.clone();
        let tx_clone = tx.clone();
        let item_type_clone = item_type.clone();
        
        tokio::task::spawn_blocking(move || {
            match &item_type_clone {
                ItemType::Folder { name } => {
                    let item_path = project_path_clone.join(name);
                    let exists = item_path.is_dir();
                    
                    tx_clone.send(AppMessage::ItemExistsChecked {
                        project_path: project_path_clone.clone(),
                        item_type: item_type_clone.clone(),
                        exists,
                    }).ok();
                    
                    if exists {
                        let size = calculate_folder_size(&item_path);
                        tx_clone.send(AppMessage::SizeCalculated {
                            project_path: project_path_clone,
                            item_type: item_type_clone,
                            size,
                        }).ok();
                    }
                }
                ItemType::FilePattern { pattern } => {
                    let (exists, size) = find_and_calculate_files(&project_path_clone, pattern);
                    
                    tx_clone.send(AppMessage::ItemExistsChecked {
                        project_path: project_path_clone.clone(),
                        item_type: item_type_clone.clone(),
                        exists,
                    }).ok();
                    
                    if exists {
                        tx_clone.send(AppMessage::SizeCalculated {
                            project_path: project_path_clone,
                            item_type: item_type_clone,
                            size,
                        }).ok();
                    }
                }
            }
        });
    }
    
    Ok(())
}