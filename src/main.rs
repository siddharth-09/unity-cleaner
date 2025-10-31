mod app;
mod models;
mod messages;
mod scanner;
mod calculator;
mod deleter;
mod ui;
mod terminal;

use crossterm::event::{self, Event, KeyCode};
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender};

use app::{AppState, AppPhase, FocusedItem};
use messages::AppMessage;
use scanner::scan_for_unity_projects;
use calculator::calculate_sizes_for_project;
use deleter::delete_selected_items;
use ui::render_ui;
use terminal::{setup_terminal, restore_terminal};

async fn run_app(
    terminal: &mut ratatui::Terminal<ratatui::backend::CrosstermBackend<std::io::Stdout>>,
    mut app_state: AppState,
    mut rx: UnboundedReceiver<AppMessage>,
    tx: UnboundedSender<AppMessage>,  // FIXED: Pass tx as parameter
) -> Result<(), Box<dyn std::error::Error>> {
    loop {
        let visible_height = terminal.size()?.height.saturating_sub(7) as usize;
        app_state.update_scroll(visible_height);
        
        terminal.draw(|frame| render_ui(frame, &app_state))?;
        
        if event::poll(std::time::Duration::from_millis(100))? {
            if let Event::Key(key) = event::read()? {
                match &app_state.phase {
                    AppPhase::ConfirmingDeletion => {
                        match key.code {
                            KeyCode::Char('y') | KeyCode::Char('Y') => {
                                let deleted_size = app_state.total_selected_size();
                                let deleted_count = app_state.total_selected_count();
                                
                                app_state.phase = AppPhase::Deleting;
                                app_state.deletion_total = deleted_count;
                                app_state.deletion_progress = 0;
                                
                                let app_state_clone = app_state.clone();
                                let tx_clone = tx.clone();
                                tokio::spawn(async move {
                                    delete_selected_items(&app_state_clone, tx_clone).await.ok();
                                });
                            }
                            KeyCode::Char('n') | KeyCode::Char('N') | KeyCode::Esc => {
                                app_state.phase = AppPhase::Idle;
                            }
                            _ => {}
                        }
                    },
                    AppPhase::DeletionComplete { .. } => {
                        app_state.clear_selections();
                        app_state.phase = AppPhase::Idle;
                    },
                    AppPhase::Deleting => {},
                    _ => {
                        match key.code {
                            KeyCode::Char('q') | KeyCode::Char('Q') => break,
                            KeyCode::Up => app_state.move_focus_up(),
                            KeyCode::Down => app_state.move_focus_down(),
                            KeyCode::Right => {
                                if let Some(FocusedItem::Project(idx)) = app_state.get_focused_item() {
                                    if !app_state.projects[idx].is_expanded {
                                        app_state.toggle_expand_focused();
                                        
                                        let project_path = app_state.projects[idx].path.clone();
                                        let tx_clone = tx.clone();
                                        tokio::spawn(async move {
                                            calculate_sizes_for_project(project_path, tx_clone).await.ok();
                                        });
                                    }
                                }
                            }
                            KeyCode::Left => {
                                if let Some(FocusedItem::Project(idx)) = app_state.get_focused_item() {
                                    if app_state.projects[idx].is_expanded {
                                        app_state.toggle_expand_focused();
                                    }
                                }
                            }
                            KeyCode::Char(' ') => app_state.toggle_selection_focused(),
                            KeyCode::Char('d') | KeyCode::Char('D') => {
                                if app_state.total_selected_count() > 0 {
                                    app_state.phase = AppPhase::ConfirmingDeletion;
                                }
                            }
                            _ => {}
                        }
                    }
                }
            }
        }
        
        while let Ok(message) = rx.try_recv() {
            match message {
                AppMessage::ProjectFound { path } => {
                    app_state.add_project(path);
                }
                AppMessage::DirectoryChecked => {
                    app_state.increment_directories_checked();
                }
                AppMessage::ScanComplete => {
                    app_state.mark_scan_complete();
                }
                AppMessage::ItemExistsChecked { project_path, item_type, exists } => {
                    if let Some(project) = app_state.projects.iter_mut().find(|p| p.path == project_path) {
                        if let Some(item) = project.deletable_items.iter_mut().find(|i| i.item_type == item_type) {
                            item.exists = exists;
                        }
                    }
                }
                AppMessage::SizeCalculated { project_path, item_type, size } => {
                    if let Some(project) = app_state.projects.iter_mut().find(|p| p.path == project_path) {
                        if let Some(item) = project.deletable_items.iter_mut().find(|i| i.item_type == item_type) {
                            item.size = Some(size);
                        }
                    }
                }
                AppMessage::ProjectSizeCalculated { project_path, size } => {
                    if let Some(project) = app_state.projects.iter_mut().find(|p| p.path == project_path) {
                        project.total_size = Some(size);
                    }
                }
                AppMessage::ItemDeleted { project_path, item_type, success } => {
                    app_state.deletion_progress += 1;
                    
                    if success {
                        if let Some(project) = app_state.projects.iter_mut().find(|p| p.path == project_path) {
                            if let Some(item) = project.deletable_items.iter_mut().find(|i| i.item_type == item_type) {
                                item.exists = false;
                                item.selected = false;
                                item.size = Some(0);
                            }
                        }
                    }
                    
                    if app_state.deletion_progress >= app_state.deletion_total {
                        app_state.phase = AppPhase::DeletionComplete {
                            deleted_size: 0,
                            deleted_count: app_state.deletion_total,
                        };
                    }
                }
                _ => {}
            }
        }
    }
    
    Ok(())
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut terminal = setup_terminal()?;
    let (tx, rx) = tokio::sync::mpsc::unbounded_channel::<AppMessage>();
    let app_state = AppState::new();
    
    let scanner_tx = tx.clone();
    tokio::spawn(async move {
        scan_for_unity_projects(scanner_tx).await.ok();
    });
    
    let result = run_app(&mut terminal, app_state, rx, tx).await;  // FIXED: Pass tx here
    restore_terminal(&mut terminal)?;
    
    result
}