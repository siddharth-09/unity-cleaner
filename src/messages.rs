use std::path::PathBuf;
use crate::models::ItemType;

#[derive(Debug, Clone)]
pub enum AppMessage {
    ProjectFound { 
        path: PathBuf 
    },
    DirectoryChecked,
    ScanComplete,
    ItemExistsChecked { 
        project_path: PathBuf, 
        item_type: ItemType, 
        exists: bool 
    },
    SizeCalculated {
        project_path: PathBuf,
        item_type: ItemType,
        size: u64,
    },
    ProjectSizeCalculated {
        project_path: PathBuf,
        size: u64,
    },
    ItemDeleted { 
        project_path: PathBuf, 
        item_type: ItemType, 
        success: bool 
    },
    Error { 
        message: String 
    },
}