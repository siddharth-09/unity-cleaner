use std::path::PathBuf;
use crate::models::{UnityProject, ItemType};

#[derive(Debug, Clone, PartialEq)]
pub enum AppPhase {
    Scanning,
    Idle,
    ConfirmingDeletion,
    Deleting,
    DeletionComplete { deleted_size: u64, deleted_count: usize },
}

#[derive(Debug, Clone)]
pub struct AppState {
    pub projects: Vec<UnityProject>,
    pub focused_index: usize,
    pub scroll_offset: usize,
    pub scan_complete: bool,
    pub directories_checked: usize,
    pub phase: AppPhase,
    pub deletion_progress: usize,
    pub deletion_total: usize,
}

impl AppState {
    pub fn new() -> Self {
        AppState {
            projects: Vec::new(),
            focused_index: 0,
            scroll_offset: 0,
            scan_complete: false,
            directories_checked: 0,
            phase: AppPhase::Scanning,
            deletion_progress: 0,
            deletion_total: 0,
        }
    }
    
    pub fn add_project(&mut self, path: PathBuf) {
        self.projects.push(UnityProject::new(path));
    }
    
    pub fn increment_directories_checked(&mut self) {
        self.directories_checked += 1;
    }
    
    pub fn mark_scan_complete(&mut self) {
        self.scan_complete = true;
        self.phase = AppPhase::Idle;
    }
    
    pub fn total_selected_size(&self) -> u64 {
        self.projects
            .iter()
            .map(|project| project.selected_size())
            .sum()
    }
    
    pub fn total_selected_count(&self) -> usize {
        self.projects
            .iter()
            .flat_map(|project| &project.deletable_items)
            .filter(|item| item.selected)
            .count()
    }
    
    pub fn total_visible_rows(&self) -> usize {
        let mut count = self.projects.len();
        for project in &self.projects {
            if project.is_expanded {
                count += project.deletable_items.len();
            }
        }
        count
    }
    
    pub fn move_focus_up(&mut self) {
        if self.focused_index > 0 {
            self.focused_index -= 1;
        }
    }
    
    pub fn move_focus_down(&mut self) {
        let max_index = self.total_visible_rows().saturating_sub(1);
        if self.focused_index < max_index {
            self.focused_index += 1;
        }
    }
    
    pub fn get_focused_item(&self) -> Option<FocusedItem> {
        let mut current_row = 0;
        
        for (proj_idx, project) in self.projects.iter().enumerate() {
            if current_row == self.focused_index {
                return Some(FocusedItem::Project(proj_idx));
            }
            current_row += 1;
            
            if project.is_expanded {
                for (item_idx, _) in project.deletable_items.iter().enumerate() {
                    if current_row == self.focused_index {
                        return Some(FocusedItem::Item(proj_idx, item_idx));
                    }
                    current_row += 1;
                }
            }
        }
        
        None
    }
    
    pub fn toggle_expand_focused(&mut self) {
        if let Some(FocusedItem::Project(proj_idx)) = self.get_focused_item() {
            self.projects[proj_idx].toggle_expand();
        }
    }
    
    pub fn toggle_selection_focused(&mut self) {
        if let Some(FocusedItem::Item(proj_idx, item_idx)) = self.get_focused_item() {
            let item = &mut self.projects[proj_idx].deletable_items[item_idx];
            if item.exists {
                item.selected = !item.selected;
            }
        }
    }
    
    pub fn update_scroll(&mut self, visible_height: usize) {
        if self.focused_index < self.scroll_offset {
            self.scroll_offset = self.focused_index;
        } else if self.focused_index >= self.scroll_offset + visible_height {
            self.scroll_offset = self.focused_index.saturating_sub(visible_height - 1);
        }
    }
    
    pub fn clear_selections(&mut self) {
        for project in &mut self.projects {
            for item in &mut project.deletable_items {
                item.selected = false;
            }
        }
    }
}

#[derive(Debug, Clone)]
pub enum FocusedItem {
    Project(usize),
    Item(usize, usize),
}