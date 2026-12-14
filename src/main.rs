mod app;
mod config;
mod markdown;
mod ui;

pub(crate) use std::time::{Duration, Instant};
pub(crate) use std::{env, fs, io, path::{Path, PathBuf}};

pub(crate) use ratatui::{
    crossterm::{
        event::{
            self, Event, KeyCode, KeyEvent, KeyEventKind,
            KeyModifiers, MouseButton, MouseEventKind,
        },
    },
    layout::{Constraint, Layout, Rect},
    style::{Color, Modifier, Style},
    symbols::Marker,
    text::{Line, Span},
    widgets::{
        canvas::{Canvas, Line as CanvasLine},
        Block, Clear, List, ListItem, ListState, Paragraph, Wrap,
    },
    DefaultTerminal, Frame,
};
pub(crate) use walkdir::WalkDir;
pub(crate) use regex::Regex;
pub(crate) use tui_textarea::{CursorMove, TextArea};
pub(crate) use std::process::{Command, Stdio};

pub(crate) use config::*;
pub(crate) use markdown::*;

#[derive(PartialEq)]
pub(crate) enum Focus {
    Notes,
    Links,
    Backlinks,
    Preview,
}

#[derive(Clone)]
pub(crate) enum TreeRow {
    Folder(String),
    Note(usize),
}

pub(crate) struct TaskItem {
    pub(crate) note: usize,
    pub(crate) line: usize,
    pub(crate) done: bool,
    pub(crate) text: String,
}

#[derive(Clone)]
pub(crate) enum SwitcherItem {
    Note(usize),
    Heading(usize, usize, String),
    Tag(String),
    Command(String, KeyCode),
}

pub(crate) struct Note {
    pub(crate) name: String,
    pub(crate) path: PathBuf,
    pub(crate) content: String,
    pub(crate) links: Vec<String>,
    pub(crate) modified: std::time::SystemTime,
    pub(crate) rel: String,
}

#[allow(dead_code)]
pub(crate) struct App {
    pub(crate) notes: Vec<Note>,
    pub(crate) list_state: ListState,
    pub(crate) rows: Vec<TreeRow>,
    pub(crate) collapsed: std::collections::HashSet<String>,
    pub(crate) link_state: ListState,
    pub(crate) back_state: ListState,
    pub(crate) focus: Focus,
    pub(crate) clickable_links: Vec<(u16, u16, String, usize)>,
    pub(crate) clickable_tags: Vec<(u16, u16, String)>,
    pub(crate) clickable_tasks: Vec<(u16, u16, usize)>,
    pub(crate) clickable_images: Vec<(u16, u16, u16, u16, PathBuf, usize)>,
    pub(crate) should_quit: bool,
    pub(crate) preview_scroll: u16,
    pub(crate) scroll_memo: std::collections::HashMap<PathBuf, u16>,
    pub(crate) cursor_memo: std::collections::HashMap<PathBuf, usize>,
    pub(crate) last_preview_note: Option<PathBuf>,
    pub(crate) cursor_row: usize,
    pub(crate) history: Vec<usize>,
    pub(crate) forward: Vec<usize>,
    pub(crate) tabs: Vec<usize>,
    pub(crate) active_tab: usize,
    pub(crate) tab_scroll: u16,
    pub(crate) split: bool,
    pub(crate) split_idx: Option<usize>,
    pub(crate) split_scroll: u16,
    pub(crate) split_cursor: usize,
    pub(crate) split_tabs: Vec<usize>,
    pub(crate) split_active_tab: usize,
    pub(crate) split_tab_scroll: u16,
    pub(crate) split_history: Vec<usize>,
    pub(crate) split_forward: Vec<usize>,
    pub(crate) split_note: Option<usize>,
    pub(crate) pane_focus: usize,
    pub(crate) notes_area: Rect,
    pub(crate) tabs_area: Rect,
    pub(crate) preview_width: usize,
    pub(crate) links_rect: Rect,
    pub(crate) back_rect: Rect,
    pub(crate) vault: PathBuf,
    pub(crate) switcher_open: bool,
    pub(crate) query: String,
    pub(crate) matches: Vec<SwitcherItem>,
    pub(crate) switcher_state: ListState,
    pub(crate) edit_requested: bool,
    pub(crate) prompt_open: bool,
    pub(crate) prompt_text: String,
    pub(crate) editor: Option<TextArea<'static>>,
    pub(crate) editor_dirty: bool,
    pub(crate) discard_warned: bool,
    pub(crate) search_open: bool,
    pub(crate) search_query: String,
    pub(crate) search_results: Vec<(usize, usize, String)>,
    pub(crate) search_state: ListState,
    pub(crate) replace_text: String,
    pub(crate) replace_focus: bool,
    pub(crate) tag_open: bool,
    pub(crate) tag_list: Vec<(String, Vec<usize>)>,
    pub(crate) tag_stage: Option<usize>,
    pub(crate) tag_state: ListState,
    pub(crate) graph_open: bool,
    pub(crate) graph_center: usize,
    pub(crate) graph_global: bool,
    pub(crate) graph_adj: Vec<Vec<usize>>,
    pub(crate) graph_depth: u8,
    pub(crate) graph_sel: usize,
    pub(crate) graph_hit: Vec<(u16, u16, u16, usize)>,
    pub(crate) help_open: bool,
    pub(crate) ac_open: bool,
    pub(crate) ac_query: String,
    pub(crate) ac_matches: Vec<String>,
    pub(crate) ac_state: ListState,
    pub(crate) status: String,
    pub(crate) confirm_delete: bool,
    pub(crate) prompt_rename: bool,
    pub(crate) prompt_move: bool,
    pub(crate) prompt_tag: bool,
    pub(crate) tag_rename_from: String,
    pub(crate) calendar_open: bool,
    pub(crate) calendar_sel: chrono::NaiveDate,
    pub(crate) hints_open: bool,
    pub(crate) props_open: bool,
    pub(crate) props_items: Vec<(String, String)>,
    pub(crate) props_state: ListState,
    pub(crate) prompt_prop: bool,
    pub(crate) prompt_prop_new: bool,
    pub(crate) tasks_open: bool,
    pub(crate) tasks: Vec<TaskItem>,
    pub(crate) task_state: ListState,
    pub(crate) tasks_show_done: bool,
    pub(crate) recent: Vec<PathBuf>,
    pub(crate) recent_items: Vec<usize>,
    pub(crate) recent_open: bool,
    pub(crate) recent_state: ListState,
    pub(crate) dwell_path: Option<PathBuf>,
    pub(crate) dwell_since: Instant,
    pub(crate) stamp: (usize, u128),
    pub(crate) last_check: Instant,
    pub(crate) health_open: bool,
    pub(crate) health_items: Vec<(usize, String)>,
    pub(crate) health_state: ListState,
    pub(crate) trash_open: bool,
    pub(crate) trash_items: Vec<(PathBuf, String)>,
    pub(crate) trash_state: ListState,
    pub(crate) sort_modified: bool,
    pub(crate) outline_open: bool,
    pub(crate) outline_items: Vec<(usize, usize, String)>,
    pub(crate) outline_state: ListState,
    pub(crate) show_left: bool,
    pub(crate) show_links: bool,
    pub(crate) vault_open: bool,
    pub(crate) vault_items: Vec<PathBuf>,
    pub(crate) vault_state: ListState,
    pub(crate) help_scroll: u16,
    pub(crate) keymap: std::collections::HashMap<char, String>,
    pub(crate) palette_open: bool, 
    pub(crate) palette_query: String,
    pub(crate) palette_matches: Vec<(String, KeyCode)>,
    pub(crate) palette_state: ListState,
    pub(crate) find_open: bool,
    pub(crate) find_query: String,
    pub(crate) find_matches: Vec<(usize, String)>,
    pub(crate) find_state: ListState,
    pub(crate) bookmarks: Vec<PathBuf>,
    pub(crate) bookmarks_open: bool,
    pub(crate) bookmark_items: Vec<usize>,
    pub(crate) bookmark_state: ListState,
}


#[allow(dead_code)]
fn open_editor(terminal: &mut DefaultTerminal, app: &mut App) -> io::Result<()> {
    let Some(ta) = app.editor.take() else { return Ok(()); };
    let path = app
        .selected_note()
        .map(|n| n.path.clone())
        .unwrap_or_default();
    if path.as_os_str().is_empty() {
        app.status = "No note selected".to_string();
        app.editor = Some(ta);
        return Ok(());
    }

    ratatui::restore();
    let status = Command::new("hx").arg(&path).status();
    *terminal = ratatui::init();
    let missing = matches!(&status, Err(e) if e.kind() == io::ErrorKind::NotFound);
    let result = match status {
        Ok(s) if s.success() => Ok(()),
        Ok(s) => Err(io::Error::other(format!("hx exited with {s}"))),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Command::new("notepad").arg(&path).status().map(|_| ()),
        Err(e) => Err(e),
    };

    app.refresh_after_edit();
    match result {
        Ok(()) => app.status = if missing { "Opened in notepad".to_string() } else { "Saved changes".to_string() },
        Err(e) => app.status = format!("Editor error: {e}"),
    }
    Ok(())
}

fn run(terminal: &mut DefaultTerminal, app: &mut App) -> io::Result<()> {
    while !app.should_quit {
        terminal.draw(|frame| ui::ui(frame, app))?;

        if app.edit_requested {
            if let Some(note) = app.selected_note() {
                let content = note.content.clone();
                let mut ta = TextArea::from(content.lines());
                ta.set_block(Block::bordered().title(" Editor - Ctrl+S save, Esc close"));
                ta.set_cursor_line_style(Style::default());
                ta.set_line_number_style(Style::new().fg(Color::DarkGray));
                app.editor = Some(ta);
                app.editor_dirty = false;
                app.discard_warned = false;
                app.status = "Editor: Ctrl+S save, Esc close".to_string();
            }
            app.edit_requested = false;
        }

        if event::poll(Duration::from_millis(250))? {
            match event::read()? {
                Event::Key(key) if key.kind != KeyEventKind::Release => app.handle_key(key.code),
                Event::Mouse(m) => {
                    match m.kind {
                        MouseEventKind::Down(MouseButton::Left) => app.handle_click(m.column, m.row),
                        MouseEventKind::ScrollDown => app.wheel(1),
                        MouseEventKind::ScrollUp => app.wheel(-1),
                        MouseEventKind::Down(MouseButton::Middle) => app.middle_click(m.column, m.row),
                        _ => {}
                    }
                }
                _ => {}
            }
        }

        let (count, stamp) = vault_stamp(&app.vault);
        if (count, stamp) != app.stamp {
            app.stamp = (count, stamp);
            if app.editor.is_none() {
                app.refresh_after_edit();
            }
        }
    }
    Ok(())
}

fn main() -> io::Result<()> {
    let args: Vec<String> = env::args().collect();

    if args.iter().any(|a| a == "--version" || a == "-V") {
        println!("shale {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }
    if args.iter().any(|a| a == "--help" || a == "-h") {
        println!(
            "shale - a terminal notes app for markdown vaults\n\n\
             USAGE:\n  shale [PATH]         open a vault\n  shale --set-vault PATH   save a default vault\n  shale --help             show this help\n  shale --version          show version\n\n\
             CONFIG: %APPDATA%\\shale\\config.txt  (vault = C:\\path\\to\\vault)"
        );
        return Ok(());
    }

    if let Some(i) = args.iter().position(|a| a == "--set-vault") {
        let Some(path) = args.get(i + 1) else {
            eprintln!("--set-vault needs a path");
            std::process::exit(1);
        };
        let p = PathBuf::from(path);
        if !p.is_dir() {
            eprintln!("not a folder: {path}");
            std::process::exit(1);
        }
        let mut cfg = read_config();
        cfg.insert("vault".to_string(), p.to_string_lossy().to_string());
        let saved = write_config(&cfg).map_err(io::Error::other)?;
        println!("default vault saved to {}", saved.display());
        return Ok(());
    }

    let vault = if let Some(a) = args.get(1) {
        PathBuf::from(a)
     } else if let Some(saved) = read_config().get("vault").map(PathBuf::from) {
        saved
    } else {
        eprintln!(
            "no vault configured.\n\n  shale \"C:\\path\\to\\vault\"        open a vault\n  shale --set-vault \"C:\\path\\to\\vault\"   save as default"
        );
        std::process::exit(1);
    };
    if !vault.is_dir() {
        let _answer = std::env::args().nth(1).unwrap_or_default();
        eprintln!("Folder not found: {}", vault.display());
        eprint!("Create it? [y/N] ");
        std::io::Write::flush(&mut std::io::stderr()).ok();
        let mut line = String::new();
        std::io::stdin().read_line(&mut line).ok();
        if line.trim().eq_ignore_ascii_case("y") {
            std::fs::create_dir_all(&vault)?;
            println!("Created {}", vault.display());
        } else {
            std::process::exit(1);
        }
    }

    let mut terminal = ratatui::init();
    let mut app = App::new(&vault);
    let result = run(&mut terminal, &mut app);
    ratatui::restore();
    result
}
