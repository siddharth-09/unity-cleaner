use ratatui::{
    layout::{Constraint, Direction, Layout, Alignment},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph, List, ListItem},
    Frame,
};
use crate::app::{AppState, AppPhase};

pub fn format_size(bytes: u64) -> String {
    const KB: u64 = 1024;
    const MB: u64 = KB * 1024;
    const GB: u64 = MB * 1024;
    
    if bytes >= GB {
        format!("{:.2} GB", bytes as f64 / GB as f64)
    } else if bytes >= MB {
        format!("{:.1} MB", bytes as f64 / MB as f64)
    } else if bytes >= KB {
        format!("{:.1} KB", bytes as f64 / KB as f64)
    } else {
        format!("{} B", bytes)
    }
}

fn render_top_bar(frame: &mut Frame, area: ratatui::layout::Rect, app_state: &AppState) {
    let lines = match &app_state.phase {
        AppPhase::Scanning => {
            vec![
                Line::from(vec![
                    Span::styled("Scanning: ", Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
                    Span::styled(
                        format!("{} directories checked", app_state.directories_checked),
                        Style::default().fg(Color::White),
                    ),
                ]),
                Line::from(vec![
                    Span::styled("Selected: ", Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)),
                    Span::styled(
                        format!("{} across {} items", 
                            format_size(app_state.total_selected_size()),
                            app_state.total_selected_count()
                        ),
                        Style::default().fg(Color::White),
                    ),
                ]),
            ]
        },
        AppPhase::Idle => {
            vec![
                Line::from(vec![
                    Span::styled("Scan Complete: ", Style::default().fg(Color::Green).add_modifier(Modifier::BOLD)),
                    Span::styled(
                        format!("Found {} Unity projects", app_state.projects.len()),
                        Style::default().fg(Color::White),
                    ),
                ]),
                Line::from(vec![
                    Span::styled("Selected: ", Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)),
                    Span::styled(
                        format!("{} across {} items", 
                            format_size(app_state.total_selected_size()),
                            app_state.total_selected_count()
                        ),
                        Style::default().fg(Color::White),
                    ),
                ]),
            ]
        },
        AppPhase::ConfirmingDeletion => {
            vec![
                Line::from(vec![
                    Span::styled("⚠ Confirm Deletion: ", Style::default().fg(Color::Red).add_modifier(Modifier::BOLD)),
                    Span::styled(
                        format!("Press Y to delete {} items ({}), N to cancel",
                            app_state.total_selected_count(),
                            format_size(app_state.total_selected_size())
                        ),
                        Style::default().fg(Color::White),
                    ),
                ]),
                Line::from(""),
            ]
        },
        AppPhase::Deleting => {
            let progress_percent = if app_state.deletion_total > 0 {
                (app_state.deletion_progress * 100) / app_state.deletion_total
            } else {
                0
            };
            
            vec![
                Line::from(vec![
                    Span::styled("Deleting: ", Style::default().fg(Color::Red).add_modifier(Modifier::BOLD)),
                    Span::styled(
                        format!("{}/{} items ({}%)", 
                            app_state.deletion_progress,
                            app_state.deletion_total,
                            progress_percent
                        ),
                        Style::default().fg(Color::White),
                    ),
                ]),
                Line::from(vec![
                    Span::styled("Please wait...", Style::default().fg(Color::Yellow)),
                ]),
            ]
        },
        AppPhase::DeletionComplete { deleted_size, deleted_count } => {
            vec![
                Line::from(vec![
                    Span::styled("✓ Deletion Complete: ", Style::default().fg(Color::Green).add_modifier(Modifier::BOLD)),
                    Span::styled(
                        format!("Deleted {} items ({})", deleted_count, format_size(*deleted_size)),
                        Style::default().fg(Color::White),
                    ),
                ]),
                Line::from(vec![
                    Span::styled("Press any key to continue", Style::default().fg(Color::Gray)),
                ]),
            ]
        },
    };
    
    let paragraph = Paragraph::new(lines)
        .block(Block::default().borders(Borders::ALL).border_style(Style::default().fg(Color::Cyan)))
        .alignment(Alignment::Left);
    
    frame.render_widget(paragraph, area);
}

fn render_projects_list(frame: &mut Frame, area: ratatui::layout::Rect, app_state: &AppState) {
    let mut items = Vec::new();
    let mut current_row = 0;
    
    for project in &app_state.projects {
        let is_focused = current_row == app_state.focused_index;
        
        let expand_symbol = if project.is_expanded { "▼" } else { "▶" };
        let size_str = if let Some(size) = project.total_size {
            format!(" - {}", format_size(size))
        } else if project.is_expanded {
            " - Calculating...".to_string()
        } else {
            String::new()
        };
        
        let project_line = if is_focused {
            Line::from(vec![
                Span::styled(format!("{} ", expand_symbol), Style::default().fg(Color::Cyan)),
                Span::styled(
                    format!("{}{}", project.path.display(), size_str),
                    Style::default()
                        .fg(Color::White)
                        .bg(Color::DarkGray)
                        .add_modifier(Modifier::BOLD),
                ),
            ])
        } else {
            Line::from(vec![
                Span::styled(format!("{} ", expand_symbol), Style::default().fg(Color::Cyan)),
                Span::styled(
                    format!("{}{}", project.path.display(), size_str),
                    Style::default().fg(Color::White),
                ),
            ])
        };
        
        items.push(ListItem::new(project_line));
        current_row += 1;
        
        if project.is_expanded {
            for item in &project.deletable_items {
                let is_item_focused = current_row == app_state.focused_index;
                
                let checkbox = if item.selected { "✓" } else { " " };
                
                let size_str = if let Some(size) = item.size {
                    format_size(size)
                } else if item.exists {
                    "Calculating...".to_string()
                } else {
                    "Not found".to_string()
                };
                
                let item_style = if !item.exists {
                    Style::default().fg(Color::DarkGray)
                } else if item.selected {
                    Style::default().fg(Color::Green)
                } else {
                    Style::default().fg(Color::White)
                };
                
                let item_line = if is_item_focused {
                    Line::from(vec![
                        Span::raw("    "),
                        Span::styled(
                            format!("[{}] {} - {}", checkbox, item.display_name(), size_str),
                            item_style.bg(Color::DarkGray).add_modifier(Modifier::BOLD),
                        ),
                    ])
                } else {
                    Line::from(vec![
                        Span::raw("    "),
                        Span::styled(
                            format!("[{}] {} - {}", checkbox, item.display_name(), size_str),
                            item_style,
                        ),
                    ])
                };
                
                items.push(ListItem::new(item_line));
                current_row += 1;
            }
        }
    }
    
    if items.is_empty() {
        items.push(ListItem::new(Line::from(Span::styled(
            "No Unity projects found yet...",
            Style::default().fg(Color::Gray),
        ))));
    }
    
    let visible_items: Vec<ListItem> = items
        .into_iter()
        .skip(app_state.scroll_offset)
        .collect();
    
    let list = List::new(visible_items)
        .block(Block::default()
            .borders(Borders::ALL)
            .title("Unity Projects")
            .border_style(Style::default().fg(Color::Cyan)));
    
    frame.render_widget(list, area);
}

fn render_bottom_bar(frame: &mut Frame, area: ratatui::layout::Rect, app_state: &AppState) {
    let help_text = match &app_state.phase {
        AppPhase::ConfirmingDeletion => {
            Line::from(vec![
                Span::styled("Y", Style::default().fg(Color::Green).add_modifier(Modifier::BOLD)),
                Span::raw(": Confirm Delete | "),
                Span::styled("N", Style::default().fg(Color::Red).add_modifier(Modifier::BOLD)),
                Span::raw(": Cancel"),
            ])
        },
        AppPhase::Deleting | AppPhase::DeletionComplete { .. } => {
            Line::from(Span::styled("Please wait...", Style::default().fg(Color::Yellow)))
        },
        _ => {
            Line::from(vec![
                Span::styled("↑↓", Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
                Span::raw(": Navigate | "),
                Span::styled("→←", Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
                Span::raw(": Expand/Collapse | "),
                Span::styled("Space", Style::default().fg(Color::Green).add_modifier(Modifier::BOLD)),
                Span::raw(": Select | "),
                Span::styled("D", Style::default().fg(Color::Red).add_modifier(Modifier::BOLD)),
                Span::raw(": Delete | "),
                Span::styled("Q", Style::default().fg(Color::Red).add_modifier(Modifier::BOLD)),
                Span::raw(": Quit"),
            ])
        }
    };
    
    let paragraph = Paragraph::new(help_text)
        .block(Block::default().borders(Borders::ALL).border_style(Style::default().fg(Color::Cyan)))
        .alignment(Alignment::Center);
    
    frame.render_widget(paragraph, area);
}

pub fn render_ui(frame: &mut Frame, app_state: &AppState) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(4),
            Constraint::Min(0),
            Constraint::Length(3),
        ])
        .split(frame.area());
    
    render_top_bar(frame, chunks[0], app_state);
    render_projects_list(frame, chunks[1], app_state);
    render_bottom_bar(frame, chunks[2], app_state);
}