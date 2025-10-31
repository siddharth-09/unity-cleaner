use std::path::Path;
use tokio::sync::mpsc::UnboundedSender;
use walkdir::WalkDir;
use crate::app::AppState;
use crate::messages::AppMessage;
use crate::models::ItemType;

fn delete_folder(path: &Path) -> Result<(), std::io::Error> {
    std::fs::remove_dir_all(path)
}

fn delete_files_by_pattern(project_path: &Path, pattern: &str) -> Result<usize, std::io::Error> {
    let extension = pattern.trim_start_matches("*.");
    let mut deleted_count = 0;
    
    for entry in WalkDir::new(project_path)
        .follow_links(false)
        .into_iter()
        .filter_map(|e| e.ok())
    {
        if entry.file_type().is_file() {
            if let Some(ext) = entry.path().extension() {
                if ext == extension {
                    std::fs::remove_file(entry.path())?;
                    deleted_count += 1;
                }
            }
        }
    }
    
    Ok(deleted_count)
}

pub async fn delete_selected_items(
    app_state: &AppState,
    tx: UnboundedSender<AppMessage>,
) -> Result<(), Box<dyn std::error::Error>> {
    for project in &app_state.projects {
        for item in &project.deletable_items {
            if item.selected {
                let project_path = project.path.clone();
                let item_type = item.item_type.clone();
                let tx_clone = tx.clone();
                
                tokio::task::spawn_blocking(move || {
                    let success = match &item_type {
                        ItemType::Folder { name } => {
                            let folder_path = project_path.join(name);
                            delete_folder(&folder_path).is_ok()
                        }
                        ItemType::FilePattern { pattern } => {
                            delete_files_by_pattern(&project_path, pattern).is_ok()
                        }
                    };
                    
                    tx_clone.send(AppMessage::ItemDeleted {
                        project_path,
                        item_type,
                        success,
                    }).ok();
                });
            }
        }
    }
    
    Ok(())
}