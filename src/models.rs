use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq)]
pub enum ItemType {
    Folder { name: &'static str },
    FilePattern { pattern: &'static str },
}

#[derive(Debug, Clone)]
pub struct DeletableItem {
    pub item_type: ItemType,
    pub size: Option<u64>,
    pub selected: bool,
    pub exists: bool,
}

impl DeletableItem {
    pub fn display_name(&self) -> String {
        match &self.item_type {
            ItemType::Folder { name } => name.to_string(),
            ItemType::FilePattern { pattern } => format!("{} files", pattern),
        }
    }
}

#[derive(Debug, Clone)]
pub struct UnityProject {
    pub path: PathBuf,
    pub is_expanded: bool,
    pub total_size: Option<u64>,
    pub deletable_items: Vec<DeletableItem>,
}

impl UnityProject {
    pub fn new(path: PathBuf) -> Self {
        let deletable_items = vec![
            DeletableItem {
                item_type: ItemType::Folder { name: "Library" },
                size: None,
                selected: false,
                exists: false,
            },
            DeletableItem {
                item_type: ItemType::Folder { name: "Temp" },
                size: None,
                selected: false,
                exists: false,
            },
            DeletableItem {
                item_type: ItemType::Folder { name: "Logs" },
                size: None,
                selected: false,
                exists: false,
            },
            DeletableItem {
                item_type: ItemType::Folder { name: "obj" },
                size: None,
                selected: false,
                exists: false,
            },
            DeletableItem {
                item_type: ItemType::FilePattern { pattern: "*.cln" },
                size: None,
                selected: false,
                exists: false,
            },
            DeletableItem {
                item_type: ItemType::FilePattern { pattern: "*.csproj" },
                size: None,
                selected: false,
                exists: false,
            },
        ];
        
        UnityProject {
            path,
            is_expanded: false,
            total_size: None,
            deletable_items,
        }
    }
    
    pub fn selected_size(&self) -> u64 {
        self.deletable_items
            .iter()
            .filter(|item| item.selected)
            .filter_map(|item| item.size)
            .sum()
    }
    
    pub fn toggle_expand(&mut self) {
        self.is_expanded = !self.is_expanded;
    }
}