use std::time::{Duration, Instant};
use std::{env, fs, io, path::{Path, PathBuf}};


use ratatui::{
    crossterm::{
        event::{
            self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyEvent,
            KeyEventKind, KeyModifiers, MouseButton, MouseEventKind,
        },
        execute,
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
use walkdir::WalkDir;
use regex::Regex;
use tui_textarea::{CursorMove, TextArea};
use std::process::{Command, Stdio};

#[derive(PartialEq)]
enum Focus {
    Notes,
    Links,
    Backlinks,
    Preview,
}

#[derive(Clone)]
enum TreeRow {
    Folder(String),
    Note(usize),
}

struct TaskItem {
    note: usize,
    line: usize,
    done: bool,
    text: String,
}

struct Note {
    name: String,
    path: PathBuf,
    content: String,
    links: Vec<String>,
    modified: std::time::SystemTime,
    rel: String,
}

struct App {
    notes: Vec<Note>,
    list_state: ListState,
    rows: Vec<TreeRow>,
    collapsed: std::collections::HashSet<String>,
    link_state: ListState,
    back_state: ListState,
    focus: Focus,
    clickable_links: Vec<(u16, u16, String)>,
    clickable_tags: Vec<(u16, u16, String)>,
    clickable_tasks: Vec<(u16, u16, usize)>,
    should_quit: bool,
    preview_scroll: u16,
    cursor_row: usize,
    history: Vec<usize>,
    forward: Vec<usize>,
    tabs: Vec<usize>,
    active_tab: usize,
    tab_scroll: u16,
    split: bool,
    split_idx: Option<usize>,
    split_scroll: u16,
    split_cursor: usize,
    split_tabs: Vec<usize>,
    split_active_tab: usize,
    split_tab_scroll: u16,
    split_history: Vec<usize>,
    split_forward: Vec<usize>,
    split_note: Option<usize>,
    pane_focus: usize,
    notes_area: Rect,
    preview_width: usize,
    links_rect: Rect,
    back_rect: Rect,
    vault: PathBuf,
    switcher_open: bool,
    query: String,
    matches: Vec<usize>,
    switcher_state: ListState,
    edit_requested: bool,
    prompt_open: bool,
    prompt_text: String,
    editor: Option<TextArea<'static>>,
    editor_dirty: bool,
    discard_warned: bool,
    search_open: bool,
    search_query: String,
    search_results: Vec<(usize, usize, String)>,
    search_state: ListState,
    replace_text: String,
    replace_focus: bool,
    tag_open: bool,
    tag_list: Vec<(String, Vec<usize>)>,
    tag_stage: Option<usize>,
    tag_state: ListState,
    graph_open: bool,
    graph_center: usize,
    graph_adj: Vec<Vec<usize>>,
    graph_depth: u8,
    graph_sel: usize,
    help_open: bool,
    ac_open: bool,
    ac_query: String,
    ac_matches: Vec<usize>,
    ac_state: ListState,
    status: String,
    confirm_delete: bool,
    prompt_rename: bool,
    prompt_move: bool,
    props_open: bool,
    props_items: Vec<(String, String)>,
    props_state: ListState,
    prompt_prop: bool,
    prompt_prop_new: bool,
    tasks_open: bool,
    tasks: Vec<TaskItem>,
    task_state: ListState,
    tasks_show_done: bool,
    recent: Vec<PathBuf>,
    recent_items: Vec<usize>,
    recent_open: bool,
    recent_state: ListState,
    dwell_path: Option<PathBuf>,
    dwell_since: Instant,
    stamp: (usize, u128),
    last_check: Instant,
    health_open: bool,
    health_items: Vec<(usize, String)>,
    health_state: ListState,
    trash_open: bool,
    trash_items: Vec<(PathBuf, String)>,
    trash_state: ListState,
    sort_modified: bool,
    outline_open: bool,
    outline_items: Vec<(usize, usize, String)>,
    outline_state: ListState,
    show_left: bool,
    show_links: bool,
    vault_open: bool,
    vault_items: Vec<PathBuf>,
    vault_state: ListState,
    help_scroll: u16,
    keymap: std::collections::HashMap<char, String>,
    palette_open: bool, 
    palette_query: String,
    palette_matches: Vec<(String, KeyCode)>,
    palette_state: ListState,
    find_open: bool,
    find_query: String,
    find_matches: Vec<(usize, String)>,
    find_state: ListState,
    bookmarks: Vec<PathBuf>,
    bookmarks_open: bool,
    bookmark_items: Vec<usize>,
    bookmark_state: ListState,
}

impl App {
    fn new(vault: &Path) -> Self {
        let link_re = Regex::new(r"\[\[([^\]|]+)(?:[|][^\]]*)?\]\]").unwrap();

        let mut notes: Vec<Note> = WalkDir::new(vault)
            .into_iter()
            .filter_entry(|e| e.depth() == 0 || !e.file_name().to_string_lossy().starts_with('.'))
            .filter_map(|e| e.ok())
            .filter(|e| e.path().extension().map_or(false, |ext| ext == "md"))
            .map(|e| {
                let path = e.path().to_path_buf();
                let content = fs::read_to_string(&path).unwrap_or_default();
                let links: Vec<String> = link_re
                    .captures_iter(&content)
                    .map(|c| c[1].trim().to_lowercase())
                    .collect();
                Note {
                    name: path
                        .file_stem()
                        .map(|s| s.to_string_lossy().to_string())
                        .unwrap_or_default(),
                    modified: fs::metadata(&path)
                        .and_then(|m| m.modified())
                        .unwrap_or(std::time::UNIX_EPOCH),
                    rel: path
                        .strip_prefix(vault)
                        .unwrap_or(path.as_path())
                        .with_extension("")
                        .to_string_lossy()
                        .replace('\\', "/"),
                    path,
                    content,
                    links,
                }
            })
            .collect();

        notes.sort_by_key(|n| n.rel.to_lowercase());

        let mut list_state = ListState::default();
        if !notes.is_empty() {
            list_state.select(Some(0));
        }

        let mut app = App {
            notes,
            list_state,
            rows: Vec::new(),
            collapsed: std::collections::HashSet::new(),
            link_state: ListState::default(),
            back_state: ListState::default(),
            focus: Focus::Notes,
            clickable_links: Vec::new(),
            clickable_tasks: Vec::new(),
            clickable_tags: Vec::new(),
            should_quit: false,
            preview_scroll: 0,
            cursor_row: 0,
            history: Vec::new(),
            forward: Vec::new(),
            tabs: Vec::new(),
            active_tab: 0,
            tab_scroll: 0,
            split: false,
            split_idx: None,
            split_scroll: 0,
            split_cursor: 0,
            split_tabs: Vec::new(),
            split_active_tab: 0,
            split_tab_scroll: 0,
            split_history: Vec::new(),
            split_forward: Vec::new(),
            split_note: None,
            pane_focus: 0,
            notes_area: Rect::default(),
            preview_width: 80,
            links_rect: Rect::default(),
            back_rect: Rect::default(),
            vault: vault.to_path_buf(),
            switcher_open: false,
            query: String::new(),
            matches: Vec::new(),
            switcher_state: ListState::default(),
            edit_requested: false,
            prompt_open: false,
            prompt_text: String::new(),
            editor: None,
            editor_dirty: false,
            discard_warned: false,
            search_open: false,
            search_query: String::new(),
            search_results: Vec::new(),
            search_state: ListState::default(),
            replace_text: String::new(),
            replace_focus: false,
            tag_open: false,
            tag_list: Vec::new(),
            tag_stage: None,
            tag_state: ListState::default(),
            graph_open: false,
            graph_center: 0,
            graph_adj: Vec::new(),
            graph_depth: 2,
            graph_sel: 0,
            help_open: false,
            ac_open: false,
            ac_query: String::new(),
            ac_matches: Vec::new(),
            ac_state: ListState::default(),
            status: String::new(),
            confirm_delete: false,
            prompt_rename: false,
            prompt_move: false,
            props_open: false,
            props_items: Vec::new(),
            props_state: ListState::default(),
            prompt_prop: false,
            prompt_prop_new: false,
            tasks_open: false,
            tasks: Vec::new(),
            task_state: ListState::default(),
            tasks_show_done: false,
            recent: Vec::new(),
            recent_items: Vec::new(),
            recent_open: false,
            recent_state: ListState::default(),
            trash_open: false,
            trash_items: Vec::new(),
            trash_state: ListState::default(),
            health_open: false,
            health_items: Vec::new(),
            health_state: ListState::default(),
            dwell_path: None,
            dwell_since: Instant::now(),
            stamp: vault_stamp(vault),
            last_check: Instant::now(),
            sort_modified: false,
            outline_open: false,
            outline_items: Vec::new(),
            outline_state: ListState::default(),
            show_left: true,
            show_links: true,
            vault_open: false,
            vault_items: Vec::new(),
            vault_state: ListState::default(),
            help_scroll: 0,
            keymap: load_keymap(),
            palette_open: false,
            palette_query: String::new(),
            palette_matches: Vec::new(),
            palette_state: ListState::default(),
            find_open: false,
            find_query: String::new(),
            find_matches: Vec::new(),
            find_state: ListState::default(),
            bookmarks: read_config()
                .get("bookmarks")
                .map(|s| {
                    s.split(';')
                        .map(|p| p.trim().to_string())
                        .filter(|p| !p.is_empty())
                        .map(PathBuf::from)
                        .collect()
                })
                .unwrap_or_default(),
            bookmarks_open: false,
            bookmark_items: Vec::new(),
            bookmark_state: ListState::default(),
        };
        app.rebuild_rows();
        app.reset_link_selection();
        let cfg = read_config();
        let saved_tabs: Vec<usize> = cfg
            .get("tabs")
            .map(|s| {
                s.split(';')
                    .map(|p| p.trim().to_string())
                    .filter(|p| !p.is_empty())
                    .filter_map(|p| app.notes.iter().position(|n| n.path == PathBuf::from(&p)))
                    .collect()
            })
            .unwrap_or_default();
        if !saved_tabs.is_empty() {
            app.tabs = saved_tabs;
            let at = cfg
                .get("active_tab")
                .and_then(|v| v.parse::<usize>().ok())
                .unwrap_or(0);
            app.active_tab = at.min(app.tabs.len().saturating_sub(1));
            app.sync_active_tab();
        } else if let Some(i) = app.selected_note_idx() {
            app.tabs.push(i);
            app.active_tab = 0;
        }
        app
    }
    
    fn rebuild_rows(&mut self) {
        let mut rows: Vec<TreeRow> = Vec::new();
        let mut last = String::new();
        for (i, n) in self.notes.iter().enumerate() {
            let folder = n.rel.rsplit_once('/').map(|(p, _)| p.to_string()).unwrap_or_default();
            if folder != last {
                if !folder.is_empty() {
                    rows.push(TreeRow::Folder(folder.clone()));
                }
                last = folder.clone();
            }
            if folder.is_empty() || !self.collapsed.contains(&folder) {
                rows.push(TreeRow::Note(i));
            }
        }
        self.rows = rows;
        let valid = self.list_state.selected().and_then(|r| self.rows.get(r))
            .and_then(|row| match row { TreeRow::Note(i) => Some(*i), _ => None });
        if valid.is_none() {
            self.list_state.select(self.rows.iter().position(|r| matches!(r, TreeRow::Note(_))));
        }
    }

    fn selected_note_idx(&self) -> Option<usize> {
        self.list_state.selected()
            .and_then(|r| self.rows.get(r))
            .and_then(|row| match row { TreeRow::Note(i) => Some(*i), _ => None })
    }

    fn focused_note_idx(&self) -> Option<usize> {
        if self.split && self.pane_focus == 1 { self.split_note } else { self.selected_note_idx() }
    }

    fn select_note(&mut self, i: usize) {
        if let Some(r) = self.rows.iter().position(|row| matches!(row, TreeRow::Note(n) if *n == i)) {
            self.list_state.select(Some(r));
        }
    }

    fn toggle_folder(&mut self) {
        let Some(r) = self.list_state.selected() else { return };
        let Some(TreeRow::Folder(path)) = self.rows.get(r).cloned() else {return };
        if !self.collapsed.remove(&path) {
            self.collapsed.insert(path);
        }
        self.rebuild_rows();
        self.reset_link_selection();
    }

    fn selected_note(&self) -> Option<&Note> {
        self.selected_note_idx().and_then(|i| self.notes.get(i))
    }

    fn note_exists(&self, lowercase_name: &str) -> bool {
        resolve_link(&self.notes, lowercase_name).is_some()
    }

    fn reset_link_selection(&mut self) {
        let has_links = self.selected_note().map_or(false, |n| !n.links.is_empty());
        self.link_state.select(if has_links { Some(0) } else { None });
        let has_backs = !self.backlinks().is_empty();
        self.back_state.select(if has_backs { Some(0) } else { None });
        self.preview_scroll = 0;
        self.cursor_row = 0;
    }

    fn move_view_cursor(&mut self, delta: i32) {
        self.cursor_row = (self.cursor_row as i32 + delta).max(0) as usize;
    }

    fn scroll_to_line(&mut self, idx: usize, ln: usize) {
        let prefix: String = self.notes[idx]
            .content
            .lines()
            .take(ln)
            .collect::<Vec<_>>()
            .join("\n");
        self.preview_scroll = render_markdown(&prefix, self.preview_width).len() as u16;
    }

    fn scroll_preview(&mut self, delta: i32) {
        self.preview_scroll = (self.preview_scroll as i32 + delta).max(0) as u16;
        if self.editor.is_some() || self.any_popup() {
            return;
        }
    }

    fn reload(&mut self) {
        let keep = self.selected_note().map(|n| n.path.clone());
        let fresh = App::new(&self.vault);
        self.notes = fresh.notes;
        self.stamp = fresh.stamp;
        if self.sort_modified {
            self.notes.sort_by(|a, b| b.modified.cmp(&a.modified));
        }
        let idx = keep
            .and_then(|p| self.notes.iter().position(|n| n.path == p))
            .or(if self.notes.is_empty() { None } else { Some(0) });
        self.rebuild_rows();
        if let Some(i) = idx {
            self.select_note(i);
        }
        self.history.clear();
        self.forward.clear();
        self.reset_link_selection();
    }

    fn refresh_after_edit(&mut self) {
        let tab_paths: Vec<PathBuf> = self
            .tabs
            .iter()
            .filter_map(|&i| self.notes.get(i))
            .map(|n| n.path.clone())
            .collect();
        let hist: Vec<PathBuf> = self
            .history
            .iter()
            .filter_map(|&i| self.notes.get(i))
            .map(|n| n.path.clone())
            .collect();
        let fwd: Vec<PathBuf> = self
            .forward
            .iter()
            .filter_map(|&i| self.notes.get(i))
            .map(|n| n.path.clone())
            .collect();
        self.tabs = tab_paths
            .iter()
            .filter_map(|p| self.notes.iter().position(|n| n.path == *p))
            .collect();
        if self.tabs.is_empty() {
            if let Some(i) = self.selected_note_idx() {
                self.tabs.push(i);
                self.active_tab = 0;
            }
        } else if self.active_tab >= self.tabs.len() {
            self.active_tab = self.tabs.len() - 1;
        }
        let split_path = self.split_idx.and_then(|i| self.notes.get(i)).map(|n| n.path.clone());
        let split_tab_paths: Vec<PathBuf> = self.split_tabs.iter().filter_map(|&i| self.notes.get(i)).map(|n| n.path.clone()).collect();
        let split_hist: Vec<PathBuf> = self.split_history.iter().filter_map(|&i| self.notes.get(i)).map(|n| n.path.clone()).collect();
        let split_fwd: Vec<PathBuf> = self.split_forward.iter().filter_map(|&i| self.notes.get(i)).map(|n| n.path.clone()).collect();
        self.reload();
        self.history = hist
            .iter()
            .filter_map(|p| self.notes.iter().position(|n| n.path == *p))
            .collect();
        self.forward = fwd
            .iter()
            .filter_map(|p| self.notes.iter().position(|n| n.path == *p))
            .collect();
        self.split_idx = split_path.and_then(|p| self.notes.iter().position(|n| n.path == *p));
        self.split_tabs = split_tab_paths.iter().filter_map(|p| self.notes.iter().position(|n| n.path == *p)).collect();
        self.split_history = split_hist.iter().filter_map(|p| self.notes.iter().position(|n| n.path == *p)).collect();
        self.split_forward = split_fwd.iter().filter_map(|p| self.notes.iter().position(|n| n.path == *p)).collect();
        if self.split_idx.is_none() { self.pane_focus = 0; }
    }

    fn current_dir(&self) -> PathBuf {
        self.selected_note()
            .and_then(|n| n.path.parent().map(|p| p.to_path_buf()))
            .unwrap_or_else(|| self.vault.clone())
    }

    fn create_note(&mut self, name: &str) {
        let dir = self.current_dir();
        self.create_note_in(&dir, name);
    }

    fn create_note_in(&mut self, dir: &Path, name: &str) {
        let clean: String = name
            .trim()
            .chars()
            .filter(|c| !"\\/:*?\"<>".contains(*c))
            .collect();
        if clean.is_empty() {
            return ;
        }
        let _ = fs::create_dir_all(dir);
        let path = dir.join(format!("{clean}.md"));
        let is_new = !path.exists();
        if is_new {
            let mut text = format!("# {clean}\n\n");
            if let Some(tpl_path) = read_config().get("note_template") {
                if let Ok(mut tpl) = fs::read_to_string(tpl_path) {
                    let now = chrono::Local::now();
                    tpl = tpl.replace("{{title}}", &clean);
                    tpl = tpl.replace("{{date}}", &now.format("%Y-%m-%d").to_string());
                    tpl = tpl.replace("{{time}}", &now.format("%H:%M").to_string());
                    text = tpl;
                }
            }
            let _ = fs::write(&path, text);
        }
        self.refresh_after_edit();
        if let Some(idx) = self.notes.iter().position(|n| n.path == path) {
            self.select_note(idx);
            self.reset_link_selection();
        }
        if is_new {
            self.status = format!("Created {clean}");
            self.start_editing();
        } else {
            self.status = format!("Opened existing note {clean}");
        }
    }

    fn open_daily(&mut self) {
        let today = chrono::Local::now().format("%Y-%m-%d").to_string();
        let vault = self.vault.clone();
        let path = vault.join(format!("{today}.md"));
        let existed = path.exists();
        self.create_note_in(&vault, &today);
        if !existed {
            let cfg = read_config();
            let cfg_path = config_path()
                .map(|p| p.display().to_string())
                .unwrap_or_else(|| "none".to_string());
            let wanted = cfg.get("daily_template").cloned().unwrap_or_default();
            let template = cfg
                .get("daily_template")
                .and_then(|p| fs::read_to_string(p).ok());
            if let Some(mut text) = template { 
                text = text.replace("{date}", &today);
                text = text.replace("{title}", &today);
                text = text.replace(
                    "{time}",
                    &chrono::Local::now().format("%H:%M").to_string(),
                );
                if fs::write(&path, text).is_ok() {
                    self.refresh_after_edit();
                    self.status = "Daily note template applied".to_string();
                }
            } else {
                self.status = format!("No template: cfg={cfg_path} key={wanted}");
            }
        }
    }

    fn start_editing(&mut self) {
        let Some(n) = self.selected_note() else { return };
        let mut lines: Vec<String> = n.content.lines().map(|l| l.to_string()).collect();
        if lines.is_empty() {
            lines.push(String::new());
        }
        self.editor = Some(TextArea::new(lines));
        self.editor_dirty = false;
        self.discard_warned = false;
    }

    fn save_editor(&mut self) {
        let Some(ta) = &self.editor else { return };
        let text = format!("{}\n", ta.lines().join("\n"));
        let Some(idx) = self.selected_note_idx()else { return };
        let path = self.notes[idx].path.clone();
        if fs::write(&path, &text).is_ok() {
            self.notes[idx].links = parse_links(&text);
            self.notes[idx].content =text;
            self.editor_dirty = false;
            self.discard_warned = false;
            self.stamp = vault_stamp(&self.vault);
            self.status = "Saved".to_string();
        }
    }

    fn handle_editor_key(&mut self, key: KeyEvent) {
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);

        if self.ac_open {
            match key.code {
                KeyCode::Esc => {
                    self.ac_open = false;
                    return;
                }
                KeyCode::Enter | KeyCode::Tab => {
                    self.accept_autocomplete();
                    return;
                }
                KeyCode::Down => {
                    self.ac_state.select_next();
                    return;
                }
                KeyCode::Up => {
                    self.ac_state.select_previous();
                    return;
                }
                _ => {}
            }
        }

        match key.code {
            KeyCode::Char('s') if ctrl => self.save_editor(),
            KeyCode::Enter if ctrl => {
                self.follow_editor_link();
            }
            KeyCode::Char('z') if ctrl => {
                if let Some(ta) = self.editor.as_mut() {
                    ta.undo();
                    self.editor_dirty = true;
                    self.discard_warned = false;
                }
            }
            KeyCode::Char('y') if ctrl => {
                if let Some(ta) = self.editor.as_mut() {
                    ta.redo();
                    self.editor_dirty = true;
                    self.discard_warned = false;
                }
            }
            KeyCode::Esc => {
                if self.editor_dirty && !self.discard_warned {
                    self.discard_warned = true;
                } else {
                    self.editor = None;
                    self.editor_dirty = false;
                    self.discard_warned = false;
                    self.reset_link_selection();
                }
            }
            _ => {
                if let Some(ta) = self.editor.as_mut() {
                    if ta.input(key) {
                        self.editor_dirty = true;
                        self.discard_warned = false;
                    }
                }
            }
        }

        self.update_autocomplete();
    }

    fn update_autocomplete(&mut self) {
        let q = self.editor.as_ref().and_then(|ta| ac_query(ta));
        match q {
            Some(q) => {
                let ql = q.to_lowercase();
                let mut m: Vec<usize> = self
                    .notes
                    .iter()
                    .enumerate()
                    .filter(|(_, n)| fuzzy(&q, &n.rel) || fuzzy(&q, &n.name))
                    .map(|(i, _)| i)
                    .collect();
                m.sort_by_key(|&i| {
                    let n = self.notes[i].rel.to_lowercase();
                    (!n.starts_with(&ql), n.len())
                });
                m.truncate(8);
                self.ac_query = q;
                self.ac_open = !m.is_empty();
                self.ac_state.select(if m.is_empty() { None } else { Some(0) });
                self.ac_matches = m;
            }
            None => self.ac_open = false,
        }
    }

    fn accept_autocomplete(&mut self) {
        let picked = self
            .ac_state
            .selected()
            .and_then(|i| self.ac_matches.get(i).copied());
        let Some(idx) = picked else {
            self.ac_open = false;
            return;
        };
        let name = self.notes[idx].rel.clone();
        let qlen = self.ac_query.chars().count();
        if let Some(ta) = self.editor.as_mut() {
            for _ in 0..qlen {
                ta.delete_char();
            }
            ta.insert_str(&name);
            let (row, col) = ta.cursor();
            let rest: String = ta.lines()[row].chars().skip(col).take(2).collect();
            if rest == "]]" {
                ta.move_cursor(CursorMove::Forward);
                ta.move_cursor(CursorMove::Forward);
            } else {
                ta.insert_str("]]");
            }
            self.editor_dirty = true;
            self.discard_warned = false;
        }
        self.ac_open = false;
    }

    fn open_find(&mut self) {
        self.find_open = true;
        self.find_query.clear();
        self.update_find();
    }

    fn update_find(&mut self) {
        self.find_matches.clear();
        let content = self.selected_note().map(|n| n.content.clone()).unwrap_or_default();
        let q = self.find_query.to_lowercase();
        if !q.is_empty() {
            for (ln, line) in content.lines().enumerate() {
                if fuzzy(&self.find_query, line) {
                    self.find_matches.push((ln, line.trim().to_string()));
                }
            }
        }
        self.find_state.select(if self.find_matches.is_empty() {
            None
        } else {
            Some(0)
        });
    }

    fn handle_find_key(&mut self, code: KeyCode) {
        match code {
            KeyCode::Esc => self.find_open = false,
            KeyCode::Down => self.find_state.select_next(),
            KeyCode::Up => self.find_state.select_previous(),
            KeyCode::Enter => {
                let target = self
                    .find_state
                    .selected()
                    .and_then(|i| self.find_matches.get(i))
                    .map(|(ln, _)| *ln);
                if let (Some(ln), Some(idx)) = (target, self.selected_note_idx()) {
                    self.scroll_to_line(idx, ln);
                }
                self.find_open = false;
            }
            KeyCode::Backspace => {
                self.find_query.pop();
                self.update_find();
            }
            KeyCode::Char(c) => {
                self.find_query.push(c);
                self.update_find();
            }
            _ => {}
        }
    }
    
    fn open_search(&mut self) {
        self.search_open = true;
        self.search_query.clear();
        self.replace_text.clear();
        self.replace_focus = false;
        self.update_search();
    }

    fn update_search(&mut self) {
        self.search_results.clear();
        let raw = self.search_query.trim().to_string();
        let (mode, q) = if let Some(v) = raw.strip_prefix("tag:") {
            ("tag", v.trim().to_lowercase())
        } else if let Some(v) = raw.strip_prefix("path:") {
            ("path", v.trim().to_lowercase())
        } else if let Some(v) = raw.strip_prefix("file:") {
            ("file", v.trim().to_lowercase())
        } else {
            ("text", raw.to_lowercase())
        };
        if q.chars().count() < 2 {
            self.search_state.select(None);
            return;
        }
        'outer: for (i, n) in self.notes.iter().enumerate() {
            match mode {
                "tag" => {
                    let hit = parse_tags(&n.content).iter().any(|t| t.contains(&q));
                    if hit {
                        self.search_results.push((i, 0, format!("#{}", q)));
                        if self.search_results.len() >= 200 { break 'outer; }
                    }
                }
                "path" => {
                    if n.rel.to_lowercase().contains(&q) {
                        self.search_results.push((i, 0, n.rel.clone()));
                        if self.search_results.len() >= 200 { break 'outer; }
                    }
                }
                "file" => {
                    if n.name.to_lowercase().contains(&q) {
                        self.search_results.push((i, 0, n.name.clone()));
                        if self.search_results.len() >= 200 { break 'outer; }
                    }
                }
                _ => {
                    for (ln, line) in n.content.lines().enumerate() {
                        if line.to_lowercase().contains(&q) {
                            self.search_results.push((i, ln, line.trim().to_string()));
                            if self.search_results.len() >= 200 { break 'outer; }
                        }
                    }
                }
            }
        }
        self.search_state.select(if self.search_results.is_empty() {
            None
        } else {
            Some(0)
        });
    }

    fn replace_all(&mut self) {
        let raw = self.search_query.trim();
        if raw.starts_with("tag:") || raw.starts_with("path:") || raw.starts_with("file:") {
            self.status = "Replace not supported for tag/path/file filters".to_string();
            return;
        }
        if self.search_query.chars().count() < 2 {
            self.status = "Type at least 2 characters to replace".to_string();
            return;
        }
        let re = Regex::new(&format!("(?i){}", regex::escape(&self.search_query))).unwrap();
        let mut count = 0usize;
        let mut files = 0usize;
        for i in 0..self.notes.len() {
            let text = self.notes[i].content.clone();
            let found = re.find_iter(&text).count();
            if found == 0 {
                continue;
            }
            let out = re
                .replace_all(&text, regex::NoExpand(self.replace_text.as_str()))
                .into_owned();
            if fs::write(&self.notes[i].path, &out).is_ok() {
                self.notes[i].content = out;
                self.notes[i].links = parse_links(&self.notes[i].content);
                count += found;
                files += 1;
            }
        }
        self.refresh_after_edit();
        self.update_search();
        self.status = format!("Replaced {} in {} notes", count, files);
    }

    fn handle_search_key(&mut self, code: KeyCode) {
        match code {
            KeyCode::Esc => {
                self.search_open = false;
                self.replace_focus = false;
            }
            KeyCode::Enter => {
                if self.replace_focus {
                    self.replace_all();
                    return;
                }
                let picked = self
                    .search_state
                    .selected()
                    .and_then(|i| self.search_results.get(i))
                    .map(|(idx, ln, _)| (*idx, *ln));
                if let Some((idx, ln)) = picked {
                    self.jump_to(idx);
                    self.scroll_to_line(idx, ln);
                }
            self.search_open = false;
            }
            KeyCode::Tab => self.replace_focus = !self.replace_focus,
            KeyCode::Down => self.search_state.select_next(),
            KeyCode::Up => self.search_state.select_previous(),
            KeyCode::Backspace => {
                if self.replace_focus {
                    self.replace_text.pop();
                } else {
                    self.search_query.pop();
                    self.update_search();
                }
            }
            KeyCode::Char(c) => {
                if self.replace_focus {
                    self.replace_text.push(c);
                } else {
                    self.search_query.push(c);
                    self.update_search(); 
                }
            }
            _ => {}  
        }
    }

    fn open_tag(&mut self, tag: &str) {
        let wanted = tag.trim_start_matches('#').to_lowercase();
        self.open_tags();
        if let Some(pos) = self.tag_list.iter().position(|(t, _)| *t == wanted) {
            self.tag_stage = Some(pos);
            self.tag_state.select(Some(0));
        }
    }

    fn open_tags(&mut self) {
        use std::collections::BTreeMap;
        let mut map: BTreeMap<String, Vec<usize>> = BTreeMap::new();
        for (i, n) in self.notes.iter().enumerate() {
            for t in parse_tags(&n.content) {
                map.entry(t).or_default().push(i);
            }
        }
        self.tag_list = map.into_iter().collect();
        self.tag_stage = None;
        self.tag_open = true;
        self.tag_state
            .select(if self.tag_list.is_empty() { None } else { Some(0) });
    }

    fn handle_tag_key(&mut self, code: KeyCode) {
        match code {
            KeyCode::Esc => {
                if self.tag_stage.is_some() {
                    let t = self.tag_stage.take();
                    self.tag_state.select(t);
                } else {
                    self.tag_open = false;
                }
            }
            KeyCode::Down | KeyCode::Char('j') => self.tag_state.select_next(),
            KeyCode::Up | KeyCode::Char('k') => self.tag_state.select_previous(),
            KeyCode::Enter => {
                let Some(sel) = self.tag_state.selected() else { return };
                match self.tag_stage {
                    None => {
                        self.tag_stage = Some(sel);
                        self.tag_state.select(Some(0));
                    }
                    Some(t) => {
                        let idx = self
                            .tag_list
                            .get(t)
                            .and_then(|(_, v)| v.get(sel))
                            .copied();
                        if let Some(idx) = idx {
                            if let Some(cur) = self.selected_note_idx(){
                                self.history.push(cur);
                            }
                            self.forward.clear();
                            self.select_note(idx);
                            self.reset_link_selection();
                        }
                        self.tag_open = false;
                        self.tag_stage = None;
                    }
                }
            }
            _ => {}
        }
    }

    fn build_adjency(&self) -> Vec<Vec<usize>> {
        use std::collections::HashMap;
        let mut by_name: HashMap<String, usize> = HashMap::new();
        for (i, n) in self.notes.iter().enumerate() {
            by_name.insert(n.name.to_lowercase(), i);
        }
        let mut adj: Vec<Vec<usize>> = vec![Vec::new(); self.notes.len()];
        for (i, n) in self.notes.iter().enumerate() {
            for l in &n.links {
                if let Some(&j) = by_name.get(l) {
                    if j != i {
                        adj[i].push(j);
                        adj[j].push(i);
                    }
                }
            }
        }
        for v in adj.iter_mut() {
            v.sort();
            v.dedup();
        }
        adj
    }

    fn open_graph(&mut self) {
        let Some(sel) = self.selected_note_idx()else { return };
        self.graph_adj = self.build_adjency();
        self.graph_center = sel;
        self.graph_depth = 2;
        self.graph_sel = 0;
        self.graph_open = true;
    }

    fn graph_visible(&self) -> Vec<(usize, u8)> {
        let c = self.graph_center;
        let mut out = vec![(c, 0u8)];
        let Some(first) = self.graph_adj.get(c) else { return out };
        let ring1: Vec<usize> = first.iter().copied().take(40).collect();
        for &n in &ring1 {
            out.push((n, 1));
        }
        if self.graph_depth >= 2 {
            for &n in &ring1 {
                for &m in &self.graph_adj[n] {
                    if out.len() < 70 && !out.iter().any(|&(x, _)| x == m) {
                        out.push((m, 2));
                    }
                }
            }
        }
        out
    }

    fn handle_graph_key(&mut self, code: KeyCode) {
        let count = self.graph_visible().len().max(1);
        match code {
            KeyCode::Esc | KeyCode::Char('g') | KeyCode::Char('q') => self.graph_open = false,
            KeyCode::Right
            | KeyCode::Down
            | KeyCode::Tab
            | KeyCode::Char('j')
            | KeyCode::Char('l') => {
                self.graph_sel = (self.graph_sel + 1) % count;
            }
            KeyCode::Left
            | KeyCode::Up
            | KeyCode::Char('k')
            | KeyCode::Char('h') => {
                self.graph_sel = (self.graph_sel + count - 1) % count;
            }
            KeyCode::Char('1') => {
                self.graph_depth = 1;
                self.graph_sel = 0;
            }
            KeyCode::Char('2') => {
                self.graph_depth = 2;
                self.graph_sel = 0;
            }
            KeyCode::Enter => {
                let target = self.graph_visible().get(self.graph_sel).map(|&(i, _)| i);
                if let Some(idx) = target {
                    if self.selected_note_idx()!= Some(idx) {
                        if let Some(cur) = self.selected_note_idx(){
                            self.history.push(cur);
                        }
                        self.forward.clear();
                        self.select_note(idx);
                        self.reset_link_selection();
                    }
                    self.graph_center = idx;
                    self.graph_sel = 0;
                }
            }
            _ => {}
        }
    }

    fn jump_to(&mut self, idx: usize) {
        if self.selected_note_idx()!= Some(idx) {
            if let Some(cur) = self.selected_note_idx(){
                self.history.push(cur);
            }
            self.forward.clear();
        }
        self.open_tab(idx);
    }

    fn open_random_note(&mut self) {
        if self.notes.is_empty() {
            return;
        }
        use std::collections::hash_map::RandomState;
        use std::hash::{BuildHasher, Hasher};
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0);
        let mut h = RandomState::new().build_hasher();
        h.write_u64(nanos);
        h.write_usize(self.selected_note_idx().unwrap_or(0));
        let idx = (h.finish() as usize) % self.notes.len();
        self.jump_to(idx);
        self.status = format!("Random: {}", self.notes[idx].name);
    }

    fn sync_active_tab(&mut self) {
        if let Some(&idx) = self.tabs.get(self.active_tab) {
            self.select_note(idx);
            self.reset_link_selection();
        }
    }

    fn save_tabs(&self) {
        let mut cfg = read_config();
        let val = self
            .tabs
            .iter()
            .filter_map(|&i| self.notes.get(i))
            .map(|n| n.path.to_string_lossy().to_string())
            .collect::<Vec<_>>()
            .join(";");
        cfg.insert("tabs".to_string(), val);
        cfg.insert("active_tab".to_string(), self.active_tab.to_string());
        let _ = write_config(&cfg);
    }

    fn open_tab(&mut self, idx: usize) {
        if let Some(pos) = self.tabs.iter().position(|&t| t == idx) {
            self.active_tab = pos;
        } else {
            self.tabs.push(idx);
            self.active_tab = self.tabs.len() - 1;
        }
        self.select_note(idx);
        self.reset_link_selection();
        self.save_tabs();
    }

    fn next_tab(&mut self) {
        if self.tabs.is_empty() { return; }
        self.active_tab = (self.active_tab + 1) % self.tabs.len();
        self.sync_active_tab();
        self.save_tabs();
    }

    fn prev_tab(&mut self) {
        if self.tabs.is_empty() { return; }
        self.active_tab = if self.active_tab == 0 { self.tabs.len() - 1 } else { self.active_tab - 1 };
        self.sync_active_tab();
        self.save_tabs();
    }

    fn close_active_tab(&mut self) {
        if self.tabs.is_empty() { return; }
        if self.tabs.len() == 1 {
            self.status = "Can't close last tab".to_string();
            return;
        }
        self.tabs.remove(self.active_tab);
        if self.active_tab >= self.tabs.len() {
            self.active_tab = self.tabs.len() - 1;
        }
        self.sync_active_tab();
        self.save_tabs();
    }

    fn pane_note(&self, pane: usize) -> Option<usize> {
        if pane == 1 { self.split_idx } else { self.selected_note_idx() }
    }
    
    fn set_pane_note(&mut self, pane: usize, idx: usize) {
        if pane == 1 {
            self.split_idx = Some(idx);
            self.split_scroll = 0;
            self.split_cursor = 0;
        } else {
            self.select_note(idx);
            self.reset_link_selection();
        }
    }
    
    fn pane_open_tab(&mut self, pane: usize, idx: usize) {
        if pane == 1 {
            if let Some(pos) = self.split_tabs.iter().position(|&t| t == idx) {
                self.split_active_tab = pos;
            } else {
                self.split_tabs.push(idx);
                self.split_active_tab = self.split_tabs.len() - 1;
            }
            self.split_idx = Some(idx);
            self.split_scroll = 0;
            self.split_cursor = 0;
        } else {
            self.open_tab(idx);
        }
    }
    
    fn pane_jump_to(&mut self, pane: usize, idx: usize) {
        let cur = self.pane_note(pane);
        if cur != Some(idx) {
            if let Some(c) = cur {
                if pane == 1 { self.split_history.push(c); } else { self.history.push(c); }
            }
            if pane == 1 { self.split_forward.clear(); } else { self.forward.clear(); }
        }
        self.pane_open_tab(pane, idx);
    }

    fn any_popup(&self) -> bool {
        self.switcher_open
            || self.prompt_open
            || self.search_open
            || self.tag_open
            || self.graph_open
            || self.help_open
            || self.tasks_open
            || self.recent_open
            || self.health_open
            || self.outline_open
            || self.vault_open
            || self.confirm_delete
            || self.props_open
            || self.palette_open
            || self.find_open
            || self.bookmarks_open
    }

    fn tick(&mut self) {
        let cur = self.selected_note().map(|n| n.path.clone());
        if cur != self.dwell_path {
            self.dwell_path = cur;
            self.dwell_since = Instant::now();
        } else if let Some(p) = cur {
            if self.dwell_since.elapsed() >= Duration::from_millis(1500)
                && self.recent.first() != Some(&p)
            {
                self.recent.retain(|x| x != &p);
                self.recent.insert(0, p);
                self.recent.truncate(15);
            }
        }
        
        if self.last_check.elapsed() >= Duration::from_secs(2) {
            self.last_check = Instant::now();
            if self.editor.is_none() && !self.any_popup() {
                let now = vault_stamp(&self.vault);
                if now != self.stamp {
                    self.refresh_after_edit();
                    self.status = "Vault changed on disk - reloaded".to_string();
                }
            }
        }
    }

    fn open_trash(&mut self) {
        let mut items: Vec<(PathBuf, String)> = Vec::new();
        if let Ok(rd) = fs::read_dir(self.vault.join(".trash")) {
            for e in rd.flatten() {
                let p = e.path();
                if p.extension().map_or(false, |x| x == "md") {
                    let name = p.file_stem().unwrap_or_default().to_string_lossy().to_string();
                    items.push((p, name));
                }
            }
        }
        items.sort_by(|a, b| a.1.to_lowercase().cmp(&b.1.to_lowercase()));
        self.trash_state.select(if items.is_empty() { None } else { Some(0) });
        self.trash_items = items;
        self.trash_open = true;
    }

    fn restore_trashed(&mut self) {
        let Some(i) = self.trash_state.selected() else { return };
        let Some((from, name)) = self.trash_items.get(i).cloned() else { return };
        let to = self.vault.join(format!("{name}.md"));
        if to.exists() {
            self.status = format!("'{name}' already exists in vault");
            return;
        }
        match fs::rename(&from, &to) {
            Ok(_) => {
                self.status = format!("Restored '{name}'");
                self.trash_items.remove(i);
                self.trash_state.select(if self.trash_items.is_empty() {
                    None
                } else {
                    Some(i.min(self.trash_items.len() - 1))
                });
                self.refresh_after_edit();
            }
            Err(e) => self.status = format!("Restor failted: {e}"),
        }
    }
    
    fn handle_trash_key(&mut self, code: KeyCode) {
        match code {
            KeyCode::Esc | KeyCode::Char('q') => self.trash_open = false,
            KeyCode::Down | KeyCode::Char('j') => self.trash_state.select_next(),
            KeyCode::Up | KeyCode::Char('k') => self.trash_state.select_previous(),
            KeyCode::Enter => self.restore_trashed(),
            KeyCode::Char('D') => {
                let Some(i) = self.trash_state.selected() else { return };
                let Some((path, name)) = self.trash_items.get(i).cloned() else { return };
                if fs::remove_file(&path).is_ok() {
                    self.trash_items.remove(i);
                    self.trash_state.select(if self.trash_items.is_empty(){
                        None
                    } else {
                        Some(i.min(self.trash_items.len() - 1))
                    });
                    self.status = format!("Permanently deleted '{name}'");
                }
            }
            _ => {}
        }
    }

    fn delete_selected(&mut self) {
        let Some(idx) = self.selected_note_idx()else { return };
        let path = self.notes[idx].path.clone();
        let name = self.notes[idx].name.clone();
        let trash = self.vault.join(".trash");
        if fs::create_dir_all(&trash).is_err() {
            self.status = "Could not create the .trash folder".to_string();
            return;
        }
        let mut dest = trash.join(format!("{name}.md"));
        let mut n = 1;
        while dest.exists() {
            dest = trash.join(format!("{name} ({n}).md"));
            n += 1;
        }
        match fs::rename(&path, &dest) {
            Ok(_) => {
                self.refresh_after_edit();
                self.status = format!("Moved '{name}' to .trash");
            }
            Err(e) => self.status = format!("Delete failed: {e}"),
        }
    }

    fn duplicate_selected(&mut self) {
        let Some(idx) = self.selected_note_idx() else { return };
        let src = self.notes[idx].path.clone();
        let name = self.notes[idx].name.clone();
        let dir = src.parent().unwrap_or(&self.vault).to_path_buf();
        let mut dest = dir.join(format!("{name} copy.md"));
        let mut n = 2;
        while dest.exists() {
            dest = dir.join(format!("{name} copy {n}.md"));
            n += 1;
        }
        match fs::copy(&src, &dest) {
            Ok(_) => {
                self.refresh_after_edit();
                if let Some(i) = self.notes.iter().position(|n| n.path == dest) {
                    self.select_note(i);
                    self.reset_link_selection();
                }
                self.status = format!("Duplicated '{name}'");
            }
            Err(e) => self.status = format!("Duplicate failed: {e}"),
        }
    }

    fn copy_note_path(&mut self) {
        let Some(path) = self.selected_note().map(|n| n.path.clone()) else { return };
        let text = path.to_string_lossy().to_string();
        let ok = Command::new("cmd")
            .args(["/C", "clip"])
            .stdin(std::process::Stdio::piped())
            .spawn()
            .and_then(|mut child| {
                if let Some(mut stdin) = child.stdin.take() {
                    use std::io::Write;
                    let _ = stdin.write_all(text.as_bytes());
                }
                child.wait()
            })
            .map(|s| s.success())
            .unwrap_or(false);
        self.status = if ok {
            format!("Copied path: {}", text)
        } else {
            "Could not copy path".to_string()
        };
    }

    fn copy_wiki_link(&mut self) {
        let Some(name) = self.selected_note().map(|n| n.name.clone()) else { return };
        let text = format!("[[{}]]", name);
        let ok = Command::new("cmd")
            .args(["/C", "clip"])
            .stdin(Stdio::piped())
            .spawn()
            .and_then(|mut child| {
                if let Some(mut stdin) = child.stdin.take() {
                    use std::io::Write;
                    let _ = stdin.write_all(text.as_bytes());
                }
                child.wait()
            })
            .map(|s| s.success())
            .unwrap_or(false);
        self.status = if ok {
            format!("Copied link: {}", text)
        } else {
            "Could not copy link".to_string()
        };
    }

    fn show_in_explorer(&mut self) {
        let Some(path) = self.selected_note().map(|n| n.path.clone()) else { return };
        let arg = format!("/select,{}", path.to_string_lossy());
        let ok = Command::new("explorer")
            .arg(arg)
            .spawn()
            .is_ok();
        self.status = if ok {
            "Opened in File Explorer".to_string()
        } else {
            "Could not open File Explorer".to_string()
        };
    }

    fn move_selected_to(&mut self, folder: &str) {
        let Some(idx) = self.selected_note_idx() else { return };
        let src = self.notes[idx].path.clone();
        let name = self.notes[idx].name.clone();
        let old_rel = self.notes[idx].rel.clone();
        let dest_dir = if folder.trim().is_empty() {
            self.vault.clone()
        } else {
            self.vault.join(folder.trim().replace('\\', "/"))
        };
        if fs::create_dir_all(&dest_dir).is_err() {
            self.status = "Could not create destination folder".to_string();
            return;
        }
        let dest = dest_dir.join(format!("{name}.md"));
        let new_rel = dest 
            .strip_prefix(&self.vault)
            .unwrap_or(dest.as_path())
            .with_extension("")
            .to_string_lossy()
            .replace('\\', "/");
        if dest == src {
            return;
        }
        if dest.exists() {
            self.status = format!("A note named '{name}' already exists there");
            return;
        }
        match fs::rename(&src, &dest) {
            Ok(_) => {
                let updated = self.update_links_for_move(&old_rel, &new_rel, &src);
                self.refresh_after_edit();
                if let Some(i) = self.notes.iter().position(|n| n.path == dest) {
                    self.select_note(i);
                    self.reset_link_selection();
                }
                self.status = if updated > 0 {
                    format!("Moved '{name}' (updated links in {updated} notes)")
                } else {
                    format!("Moved '{name}'")
                }
            }
            Err(e) => self.status = format!("Move failed: {e}"),
        }
    }

    fn update_links_for_move(&self, old_rel: &str, new_rel: &str, moved_src: &Path) -> usize {
        let pattern = format!(r"\[\[\s*{}\s*([|#]|\]\])", regex::escape(old_rel));
        let re = regex::RegexBuilder::new(&pattern)
            .case_insensitive(true)
            .build()
            .unwrap();
        let mut updated = 0;
        for n in &self.notes {
            if n.path == *moved_src {
                continue;
            }
            let new_text = re
                .replace_all(&n.content, |caps: &regex::Captures| {
                    format!("[[{}{}", new_rel, &caps[1])
                })
                .into_owned();
            if new_text != n.content && fs::write(&n.path, &new_text).is_ok() {
                updated += 1;
            }
        }
        updated
    }

    fn rename_selected(&mut self, new_name: &str) {
        let Some(idx) = self.selected_note_idx()else { return };
        let clean: String = new_name
            .trim()
            .chars()
            .filter(|c| !"\\/:*?\"<>|".contains(*c))
            .collect();
        let old_name = self.notes[idx].name.clone();
        if clean.is_empty() || clean == old_name {
            return;
        }
        let old_path = self.notes[idx].path.clone();
        let new_path = old_path.with_file_name(format!("{clean}.md"));
        if new_path.exists() && clean.to_lowercase() != old_name.to_lowercase() {
            self.status = format!("'{clean}' already exists");
            return;
        }

        let to_fix: Vec<PathBuf> = self
            .notes
            .iter()
            .filter(|n| n.links.iter().any(|l| resolve_link(&self.notes, l) == Some(idx)))
            .map(|n| {
                if n.path == old_path {
                    new_path.clone()
                } else {
                    n.path.clone()
                }
            })
            .collect();

        if let Err(e) = fs::rename(&old_path, &new_path) {
            self.status = format!("Rename failed: {e}");
            return;
        }

        let pattern = format!(r"\[\[(\s*[^\]|#]*/)?\s*{}\s*([|#]|\]\])", regex::escape(&old_name));
        let re = regex::RegexBuilder::new(&pattern)
            .case_insensitive(true)
            .build()
            .unwrap();
        let mut updated = 0;
        for p in &to_fix {
            if let Ok(text) = fs::read_to_string(p) {
                let new_text = re
                    .replace_all(&text, |caps: &regex::Captures| {
                        let prefix = caps.get(1).map_or("", |m| m.as_str());
                        format!("[[{}{}{}", prefix, clean, &caps[2])
                    })
                    .into_owned();
                if new_text != text && fs::write(p, &new_text).is_ok() {
                    updated += 1;
                }
            }
        }

        self.refresh_after_edit();
        let lower = clean.to_lowercase();
        if let Some(i) = self
            .notes
            .iter()
            .position(|n| n.name.to_lowercase() == lower)
        {
        self.select_note(i);
        self.reset_link_selection();
        }
        self.status = format!("Renamed '{old_name}' to '{clean}' ({updated} notes updated)");
    }

    fn collect_tasks(&mut self) {
        self.tasks.clear();
        for(i, n) in self.notes.iter().enumerate() {
            let mut in_code = false;
            for (ln, line) in n.content.lines().enumerate() {
                if line.trim_start().starts_with("```") {
                    in_code = !in_code;
                    continue;
                }
                if in_code {
                    continue;
                }
                if let Some((done, text)) = parse_task(line.trim_start()) {
                    if done && !self.tasks_show_done {
                        continue;
                    }
                    self.tasks.push(TaskItem {
                        note: i,
                        line: ln,
                        done,
                        text: text.to_string(),
                    });
                }
            }
        }
        let sel = self
            .task_state
            .selected()
            .unwrap_or(0)
            .min(self.tasks.len().saturating_sub(1));
        self.task_state
            .select(if self.tasks.is_empty() { None } else { Some(sel) });
    }

    fn open_tasks(&mut self) {
        self.tasks_open = true;
        self.task_state.select(Some(0));
        self.collect_tasks();
    }

    fn toggle_task(&mut self) {
        let Some(sel) = self.task_state.selected() else { return };
        let Some(t) = self.tasks.get(sel) else { return };
        let (ni, ln) = (t.note, t.line);
        let path = self.notes[ni].path.clone();
        let mut out: Vec<String> = self.notes[ni]
            .content
            .lines()
            .map(|l| l.to_string())
            .collect();
        if let Some(line) = out.get_mut(ln) {
            if line.contains("[ ]") {
                *line = line.replacen("[ ]", "[x]", 1);
            } else if line.contains("[x]") {
                *line = line.replacen("[x]", "[ ]", 1);
            } else if line.contains("[X]") {
                *line = line.replacen("[X]", "[ ]", 1);
            }
        }
        let new = format!("{}\n", out.join("\n"));
        if fs::write(&path, &new).is_ok() {
            self.notes[ni].links = parse_links(&new);
            self.notes[ni].content = new;
            self.stamp = vault_stamp(&self.vault);
            self.status = "Task updated".to_string();
        }
        self.collect_tasks();
    }

    fn toggle_task_at_line(&mut self, ln: usize) {
        let Some(ni) = self.selected_note_idx() else { return };
        let path = self.notes[ni].path.clone();
        let mut out: Vec<String> = self.notes[ni]
            .content
            .lines()
            .map(|l| l.to_string())
            .collect();
        if let Some(line) = out.get_mut(ln) {
            if line.contains("[ ]") {
                *line = line.replacen("[ ]", "[x]", 1);
            } else if line.contains("[x]") {
                *line = line.replacen("[x]", "[ ]", 1);
            } else if line.contains("[X]") {
                *line = line.replacen("[X]", "[ ]", 1);
            } else {
                return;
            }
            let new = out.join("\n") + "\n";
            let _ = fs::write(&path, &new);
            self.notes[ni].content =new;
            self.notes[ni].links = parse_links(&self.notes[ni].content);
            self.status = "Toggled task".to_string();
        }
    }

    fn handle_tasks_key(&mut self, code: KeyCode) {
        match code {
            KeyCode::Esc | KeyCode::Char('q') => self.tasks_open = false,
            KeyCode::Down | KeyCode::Char('j') => self.task_state.select_next(),
            KeyCode::Up | KeyCode::Char('k') => self.task_state.select_previous(),
            KeyCode::Char(' ') | KeyCode::Char('x') => self.toggle_task(),
            KeyCode::Char('a') => {
                self.tasks_show_done = !self.tasks_show_done;
                self.collect_tasks();
            }
            KeyCode::Enter => {
                let target = self
                    .task_state
                    .selected()
                    .and_then(|i| self.tasks.get(i))
                    .map(|t| t.note);
                if let Some(idx) = target {
                    self.jump_to(idx);
                }
                self.tasks_open = false;
            }
            _ => {}
        }
    }

    fn open_outline(&mut self) {
        let Some(n) = self.selected_note() else { return };
        let mut items: Vec<(usize, usize, String)> = Vec::new();
        let mut in_code = false;
        let mut in_front = false;
        for (ln, raw) in n.content.lines().enumerate() {
            if ln == 0 && raw.trim() == "---" {
                in_front = true;
                continue;
            }
            if in_front {
                if raw.trim() == "---" {
                    in_front = false;
                }
                continue;
            }
            if raw.trim_start().starts_with("```"){
                in_code = !in_code;
                continue;
            }
            if in_code {
                continue;
            }
            let trimmed = raw.trim_start();
            let level = trimmed.chars().take_while(|&c| c == '#').count();
            if (1..=6).contains(&level) && trimmed.chars().nth(level) == Some(' ') {
                items.push((level, ln, trimmed[level + 1..].trim().to_string()));
            }
        }
        self.outline_state
            .select(if items.is_empty() { None } else { Some(0) });
        self.outline_items = items;
        self.outline_open = true;
    }

    fn handle_outline_key(&mut self, code: KeyCode) {
        match code {
            KeyCode::Esc | KeyCode::Char('q') => self.outline_open = false,
            KeyCode::Down | KeyCode::Char('j') => self.outline_state.select_next(),
            KeyCode::Up | KeyCode::Char('k') => self.outline_state.select_previous(),
            KeyCode::Enter => {
                let target = self
                    .outline_state
                    .selected()
                    .and_then(|i| self.outline_items.get(i))
                    .map(|(_, ln, _)| *ln);
                if let (Some(ln), Some(idx)) = (target, self.list_state.selected()) {
                    self.scroll_to_line(idx, ln);
                }
                self.outline_open = false;
            }
            _ => {}
        }
    }

    fn open_vaults(&mut self) {
        self.vault_items = known_vaults(&self.vault);
        self.vault_state.select(Some(0));
        self.vault_open = true;
    }

    fn handle_vault_key(&mut self, code: KeyCode) {
        match code {
            KeyCode::Esc | KeyCode::Char('q') => self.vault_open = false,
            KeyCode::Down | KeyCode::Char('j') => self.vault_state.select_next(),
            KeyCode::Up | KeyCode::Char('k') => self.vault_state.select_previous(),
            KeyCode::Enter => {
                let target = self
                    .vault_state
                    .selected()
                    .and_then(|i| self.vault_items.get(i).cloned());
                self.vault_open = false;
                if let Some(p) = target {
                    if p != self.vault {
                        *self = App::new(&p);
                        let name = p
                            .file_name()
                            .map(|s| s.to_string_lossy().to_string())
                            .unwrap_or_else(|| p.display().to_string());
                        self.status = format!("Opened vault {name}");
                    }
                }
            }
            _ => {}
        }
    }

    fn toggle_bookmark(&mut self) {
        let Some(path) = self.selected_note().map(|n| n.path.clone()) else { return };
        if let Some(pos) = self.bookmarks.iter().position(|p| *p == path) {
            self.bookmarks.remove(pos);
            self.status = "Bookmark removed".to_string();
        } else {
            let name = self.selected_note().map(|n| n.name.clone()).unwrap_or_default();
            self.bookmarks.push(path);
            self.status = format!("Bookmarked '{name}'");
        }
        self.save_bookmarks();
    }

    fn save_bookmarks(&self) {
        let mut cfg = read_config();
        let val = self
            .bookmarks
            .iter()
            .map(|p| p.to_string_lossy().to_string())
            .collect::<Vec<_>>()
            .join(";");
        cfg.insert("bookmarks".to_string(), val);
        let _ = write_config(&cfg);
    }

    fn open_bookmarks(&mut self) {
        self.bookmark_items = self
            .bookmarks
            .iter()
            .filter_map(|p| self.notes.iter().position(|n| n.path == *p))
            .collect();
        self.bookmark_state.select(if self.bookmark_items.is_empty() {
            None
        } else {
            Some(0)
        });
        self.bookmarks_open = true;
    }

    fn handle_bookmarks_key(&mut self, code: KeyCode) {
        match code {
            KeyCode::Esc | KeyCode::Char('q') => self.bookmarks_open = false,
            KeyCode::Down | KeyCode::Char('j') => self.bookmark_state.select_next(),
            KeyCode::Up | KeyCode::Char('k') => self.bookmark_state.select_previous(),
            KeyCode::Enter => {
                let target = self
                    .bookmark_state
                    .selected()
                    .and_then(|i| self.bookmark_items.get(i).copied());
                if let Some(idx) = target {
                    self.jump_to(idx);
                }
                self.bookmarks_open = false;
            }
            KeyCode::Char('d') | KeyCode::Delete => {
                if let Some(sel) = self.bookmark_state.selected() {
                    if let Some(note_idx) = self.bookmark_items.get(sel).copied() {
                        let path = self.notes[note_idx].path.clone();
                        self.bookmarks.retain(|p| *p != path);
                        self.save_bookmarks();
                        self.open_bookmarks();
                    }
                }
            }
            _ => {}
        }
    }

    fn open_recent(&mut self) {
        let current = self.list_state.selected();
        self.recent_items = self
            .recent
            .iter()
            .filter_map(|p| self.notes.iter().position(|n| n.path == *p))
            .filter(|&i| Some(i) != current)
            .collect();
        self.recent_state.select(if self.recent_items.is_empty() {
            None
        } else {
            Some(0)
        });
        self.recent_open = true;
    }

    fn open_props(&mut self) {
        let content = match self.selected_note() {
            Some(n) => n.content.clone(),
            None => {
                self.status = "No note selected".to_string();
                return;
            }
        };
        let mut items = Vec::new();
        if content.starts_with("---") {
            for line in content.lines().skip(1) {
                let t = line.trim();
                if t == "---" {
                    break;
                }
                if t.is_empty() || t.starts_with('-') {
                    continue;
                }
                if let Some((key, value)) = t.split_once(':') {
                    items.push((key.trim().to_string(), value.trim().to_string()));
                }
            }
        }
        self.props_items = items;
        self.props_state.select(if self.props_items.is_empty() {
            None
        } else {
            Some(0)
        });
        self.props_open = true;
        if self.props_items.is_empty() {
            self.status = "No frontmatter properties in this note".to_string();
        }
    }

    fn add_props(&mut self, spec: &str) {
        let Some(idx) = self.selected_note_idx() else {
            return;
        };
        let Some((key, value)) = spec.split_once(':') else {
            self.status = "Use key: value to add a property".to_string();
            return;
        };
        let mut lines: Vec<String> = self.notes[idx]
            .content
            .lines()
            .map(|s| s.to_string())
            .collect();
        if lines.first().map(|s| s.as_str()) == Some("---") {
            let mut end = None;
            for (i, l) in lines.iter().enumerate().skip(1) {
                if l.trim() == "---" {
                    end = Some(i);
                    break;
                }
            }
            lines.insert(end.unwrap_or(1), format!("{}: {}", key, value.trim()));
        } else {
            let mut fresh = vec![
                "---".to_string(),
                format!("{}: {}", key, value.trim()),
                "---".to_string(),
            ];
            fresh.extend(lines);
            lines = fresh;
        }
        let mut text = lines.join("\n");
        text.push('\n');
        if fs::write(&self.notes[idx].path, text).is_ok() {
            self.refresh_after_edit();
            self.open_props();
            self.status = format!("Added {}", key);
        } else {
            self.status = "Could not write note".to_string();
        }
    }

    fn save_props(&mut self, value: &str) {
        let Some(idx) = self.selected_note_idx() else {
            return;
        };
        let Some(sel) = self.props_state.selected() else {
            return;
        };
        let mut lines: Vec<String> = self.notes[idx]
            .content
            .lines()
            .map(|s| s.to_string())
            .collect();
        let mut end = None;
        if lines.first().map(|s| s.as_str()) == Some("---") {
            for (i, l) in lines.iter().enumerate().skip(1) {
                if l.trim() == "---" {
                    end = Some(i);
                    break;
                }
            }
        }
        if let Some(end) = end {
            let mut n = 0usize;
            for l in lines.iter_mut().take(end).skip(1) {
                let t = l.trim_start();
                if t.is_empty() || t.starts_with('-') {
                    continue;
                }
                if let Some((key, _)) = t.split_once(':') {
                    if n == sel {
                        *l = format!("{}: {}", key.trim(), value);
                        break;
                    }
                    n += 1;
                }
            }
            let mut text =lines.join("\n");
            text.push('\n');
            if fs::write(&self.notes[idx].path, text).is_ok() {
                self.reload();
                self.open_props();
                self.status = "Property updated".to_string();
            } else {
                self.status = "Could not write note".to_string();
            }
        }
    }

    fn handle_props_key(&mut self, code: KeyCode) {
        match code {
            KeyCode::Esc | KeyCode::Char('q') => self.props_open = false,
            KeyCode::Down | KeyCode::Char('j') => self.props_state.select_next(),
            KeyCode::Up | KeyCode::Char('k') => self.props_state.select_previous(),
            KeyCode::Char('a') => {
                self.prompt_text.clear();
                self.prompt_prop = true;
                self.prompt_prop_new = true;
                self.prompt_open = true;
            }
            KeyCode::Enter => {
                let edit = self
                    .props_state
                    .selected()
                    .and_then(|i| self.props_items.get(i))
                    .map(|(_, v)| v.clone());
                if let Some(value) = edit {
                    self.prompt_text = value;
                    self.prompt_prop = true;
                    self.prompt_prop_new = false;
                    self.prompt_open = true;
                }
            }
            _ => {}
        }
    }

    fn open_health(&mut self) {
        use std::collections::HashSet;
        let mut names: HashSet<String> = HashSet::new();
        for n in self.notes.iter() {
            names.insert(n.name.to_lowercase());
            names.insert(n.rel.to_lowercase());
        }
        
        let mut linked_to: HashSet<usize> = HashSet::new();
        for (i, n) in self.notes.iter().enumerate() {
            for l in &n.links {
                if let Some(t) = resolve_link(&self.notes, l) {
                    if t != i {
                        linked_to.insert(t);
                    }
                }
            }
        }

        let mut items: Vec<(usize, String)> = Vec::new();

        for (i, n) in self.notes.iter().enumerate() {
            let mut seen: HashSet<&String> = HashSet::new();
            for l in &n.links {
                if !names.contains(l) && seen.insert(l) {
                    items.push((i, format!("missing [[{l}]] in {}", n.name)));
                }
            }
        }

        for (i, n) in self.notes.iter().enumerate() {
            let has_out = n.links.iter().any(|l| resolve_link(&self.notes, l).map_or(false, |t| t != i));
            let has_in = linked_to.contains(&i);
            if !has_out && !has_in {
                items.push((i, format!("orphan {}", n.name)));
            }
        }

        let wiki_re = Regex::new(r"\[\[[^\]]*\]\]").unwrap();
        for (i, n) in self.notes.iter().enumerate() {
            let plain = wiki_re.replace_all(&n.content, "").to_string();
            for (j, target) in self.notes.iter().enumerate() {
                if i == j || target.name.len() < 3 {
                    continue;
                }
                let re = regex::RegexBuilder::new(&format!(r"\b{}\b", regex::escape(&target.name)))
                    .case_insensitive(true)
                    .build()
                    .unwrap();
                if re.is_match(&plain) {
                    items.push((i, format!("unlinked '{}' in {}", target.name, n.name)));
                }
            }
        }

        self.health_state
            .select(if items.is_empty() { None } else { Some(0) });
        self.health_items = items;
        self.health_open = true;
    }

    fn handle_health_key(&mut self, code: KeyCode) {
        match code {
            KeyCode::Esc | KeyCode::Char('q') => self.health_open = false,
            KeyCode::Down | KeyCode::Char('j') => self.health_state.select_next(),
            KeyCode::Up | KeyCode::Char('k') => self.health_state.select_previous(),
            KeyCode::Enter => {
                let target = self
                    .health_state
                    .selected()
                    .and_then(|i| self.health_items.get(i))
                    .map(|(idx, _)| *idx);
                if let Some(idx) = target {
                    self.jump_to(idx);
                }
                self.health_open = false;
            }
            _ => {}
        }
    }

    fn handle_recent_key(&mut self, code: KeyCode) {
        match code {
            KeyCode::Esc | KeyCode::Char('q') => self.recent_open = false,
            KeyCode::Down | KeyCode::Char('j') => self.recent_state.select_next(),
            KeyCode::Up | KeyCode::Char('k') => self.recent_state.select_previous(),
            KeyCode::Enter => {
                let target = self
                    .recent_state
                    .selected()
                    .and_then(|i| self.recent_items.get(i).copied());
                if let Some(idx) = target {
                    self.jump_to(idx);
                }
                self.recent_open = false;
            }
            _ => {}
        }
    }

    fn handle_prompt_key(&mut self, code: KeyCode) {
        match code {
            KeyCode::Esc => {
                self.prompt_open = false;
                self.prompt_prop = false;
                self.prompt_move = false;
                self.prompt_rename = false;
            }
            KeyCode::Enter => {
                let name = std::mem::take(&mut self.prompt_text);
                self.prompt_open = false;
                if self.prompt_prop {
                    let is_new = self.prompt_prop_new;
                    self.prompt_prop = false;
                    self.prompt_prop_new = false;
                    if is_new {
                        self.add_props(&name);
                    } else {
                        self.save_props(&name);
                    }
                } else if self.prompt_move {
                    self.prompt_move = false;
                    self.move_selected_to(&name);
                } else if self.prompt_rename {
                    self.prompt_rename = false;
                    self.rename_selected(&name); 
                } else {
                    self.create_note(&name);
                }
            }
            KeyCode::Backspace => {
                self.prompt_text.pop();
            }
            KeyCode::Char(c) => self.prompt_text.push(c),
            _ => {}
        }
    }

    fn follow_editor_link(&mut self) {
        let Some(ta) = self.editor.as_ref() else { return };
        let (row, col) = ta.cursor();
        let Some(line) = ta.lines().get(row) else { return };
        let chars: Vec<char> = line.chars().collect();
        let c = col.min(chars.len().saturating_sub(1));
        let left = chars[..=c].iter().collect::<String>().rfind("[[");
        let right_rel = chars[c..].iter().collect::<String>().find("]]");
        let Some(l) = left else {
            self.status = "No [[link]] under cursor".to_string();
            return;
        };
        let Some(r) = right_rel else {
            self.status = "No [[link]] under cursor".to_string();
            return;
        };
        let r_abs = c + r + 2;
        if r_abs <= l + 2 || l + 2 > chars.len() { return }
        let inner: String = chars[l + 2..r_abs - 2].iter().collect();
        let target = inner.split('|').next().unwrap_or(&inner).trim().to_string();
        if target.is_empty() { return; }
        if let Some(idx) = resolve_link(&self.notes, &target) {
            if self.editor_dirty { self.save_editor(); }
            self.editor = None;
            self.jump_to(idx);
        } else {
            if self.editor_dirty { self.save_editor(); }
            self.editor = None;
            if let Some(cur) = self.selected_note_idx() {
                self.history.push(cur);
            }
            self.forward.clear();
            let clean = target.split('#').next().unwrap_or(&target)
                .trim().trim_start_matches("./").replace('\\', "/");
            let (dir, name) = match clean.rsplit_once('/') {
                Some((parent, leaf)) => (self.vault.join(parent), leaf.to_string()),
                None => (self.current_dir(), clean.clone()),
            };
            self.create_note_in(&dir, &name);
        }
    }

    fn open_switcher(&mut self) {
        self.switcher_open = true;
        self.query.clear();
        self.update_matches();
    }

    fn update_matches(&mut self) {
        self.matches = self
            .notes
            .iter()
            .enumerate()
            .filter(|(_, n)| fuzzy(&self.query, &n.name))
            .map(|(i, _)| i)
            .collect();
        self.switcher_state
            .select(if self.matches.is_empty() { None } else { Some(0) });
    }

    fn handle_switcher_key(&mut self, code: KeyCode) {
        match code {
            KeyCode::Esc => self.switcher_open = false,
            KeyCode::Enter => {
                if self.replace_focus {
                    self.replace_all();
                    return;
                }
                let picked = self
                    .switcher_state
                    .selected()
                    .and_then(|i| self.matches.get(i).copied());
                if let Some(idx) = picked {
                    if let Some(cur) = self.selected_note_idx(){
                        self.history.push(cur);
                    }
                    self.forward.clear();
                    self.jump_to(idx);
                }
                self.switcher_open = false;
            }
            KeyCode::Down => self.switcher_state.select_next(),
            KeyCode::Up => self.switcher_state.select_previous(),
            KeyCode::Backspace => {
                self.query.pop();
                self.update_matches();
            }
            KeyCode::Char(c) => {
                self.query.push(c);
                self.update_matches();
            }
            _ => {}
        }
    }

    fn move_note_selection(&mut self, delta: i32) {
        if self.notes.is_empty() {
            return;
        }
        let mut next = self.list_state.selected().unwrap_or(0) as i32;
        loop {
            next += delta;
            if next < 0 || next >= self.rows.len() as i32 {
                return;
            }
            if matches!(self.rows[next as usize], TreeRow::Note(_)) {
                break;
            }
        }
        self.list_state.select(Some(next as usize));
        self.reset_link_selection();
    }

    fn follow_link(&mut self) {
        let Some(note) = self.selected_note() else { return };
        let Some(i) = self.link_state.selected() else { return };
        let Some(target) = note.links.get(i).cloned() else { return };
        let original = link_original(&note.content, &target).unwrap_or_else(|| target.clone());
        if let Some(idx) = resolve_link(&self.notes, &target) {
            let p = if self.split { self.pane_focus } else { 0 };
            self.pane_jump_to(p, idx);
            if let Some((_, h)) = target.split_once('#') {
                let wanted = h.trim().to_lowercase();
                if let Some(ln) = heading_line(&self.notes[idx].content, &wanted) {
                    self.scroll_to_line(idx, ln);
                }
            }
            return;
        }
        if let Some(cur) = self.selected_note_idx(){
            self.history.push(cur);
        }
        self.forward.clear();
        let clean = original.split('#').next().unwrap_or(&original)
            .trim().trim_start_matches("./").replace('\\', "/");
        let (dir, name) = match clean.rsplit_once('/') {
            Some((parent, leaf)) => (self.vault.join(parent), leaf.to_string()),
            None => (self.current_dir(), clean.clone()),
        };
        self.create_note_in(&dir, &name);
    }

    fn go_back(&mut self) {
        if let Some(prev) = self.history.pop() {
            if let Some(cur) = self.selected_note_idx(){
                self.forward.push(cur);
            }
            self.select_note(prev);
            self.reset_link_selection();
        }
    }

    fn go_forward(&mut self) {
        if let Some(next) = self.forward.pop() {
            if let Some(cur) = self.selected_note_idx(){
                self.history.push(cur);
            }
            self.select_note(next);
            self.reset_link_selection();
        }
    }

    fn handle_click(&mut self, x: u16, y: u16) {
        if self.editor.is_some() || self.any_popup() {
            return;
        }
        if let Some(row) = row_in(self.notes_area, x, y) {
            let idx = row + self.list_state.offset();
            if idx < self.notes.len() {
                self.focus = Focus::Notes;
                let p = if self.split { self.pane_focus } else { 0 };
                self.pane_jump_to(p, idx);
            }
        } else if let Some(row) = row_in(self.links_rect, x, y) {
            let idx = row + self.link_state.offset();
            let count = self.selected_note().map_or(0, |n| n.links.len());
            if idx < count {
                self.focus = Focus::Links;
                self.link_state.select(Some(idx));
                self.follow_link();
            }
        } else if let Some(row) = row_in(self.back_rect, x, y) {
            let idx = row + self.back_state.offset();
            let target = self.backlinks().get(idx).map(|n| n.path.clone());
            if let Some(path) = target {
                self.focus = Focus::Backlinks;
                self.back_state.select(Some(idx));
                if let Some(note_idx) = self.notes.iter().position(|n| n.path == path) {
                    let p = if self.split { self.pane_focus } else { 0 };
                    self.pane_jump_to(p, note_idx);
                }
            }
        } else if let Some(ln) = self
            .clickable_tasks
            .iter()
            .find(|(tx, ty, _)| *ty == y && x >= *tx && x <= tx.saturating_add(4))
            .map(|(_, _, ln)| *ln)
        {
            self.toggle_task_at_line(ln); 
        } else if let Some((_, _, tag)) = self
            .clickable_tags
            .iter()
            .find(|(tx, ty, _)| *tx == x && *ty == y)
            .map(|(tx, ty, t)| (*tx, *ty, t.clone()))
        {
            self.open_tag(&tag);
        } else if let Some((_, _, link)) = self.preview_click(x, y) {
            if let Some(idx) = resolve_link(&self.notes, &link) {
                self.history.push(self.selected_note_idx().unwrap_or(0));
                self.forward.clear();
                self.select_note(idx);
                self.reset_link_selection();
            } else {
                if let Some(cur) = self.selected_note_idx() {
                    self.history.push(cur);
                }
                self.forward.clear();
                let clean = link.split('#').next().unwrap_or(&link)
                    .trim().trim_start_matches("./").replace('\\', "/");
                let (dir, name) = match clean.rsplit_once('/') {
                    Some((parent, leaf)) => (self.vault.join(parent), leaf.to_string()),
                    None => (self.current_dir(), clean.clone()),
                };
                self.create_note_in(&dir, &name);
            }
        }
    }

    fn preview_click(&self, x: u16, y: u16) -> Option<(u16, u16, String)> {
        self.clickable_links
            .iter()
            .find(|(lx, ly, _)| *lx == x && *ly == y)
            .map(|(lx, ly, link)| (*lx, *ly, link.clone()))
    }

    fn backlinks(&self) -> Vec<&Note> {
        let Some(sel) = self.selected_note_idx()else {
            return Vec::new();
        };
        self.notes
            .iter()
            .enumerate()
            .filter(|(i, n)| {
                *i != sel && n.links.iter().any(|l| resolve_link(&self.notes, l) == Some(sel))
            })
            .map(|(_, n)| n)
            .collect()
    }

    fn backlink_snippet(&self, note: &Note) -> String {
        let Some(sel) = self.selected_note_idx() else {
            return String::new();
        };
        for line in note.content.lines() {
            let linked = parse_links(line)
                .iter()
                .any(|l| resolve_link(&self.notes, l) == Some(sel));
            if linked {
                let clean: String = line.split_whitespace().collect::<Vec<_>>().join(" ");
                let mut snippet: String = clean.chars().take(80).collect();
                if clean.chars().count() > 80 {
                    snippet.push('_');
                }
                return snippet;
            }
        }
        String::new()
    }

    fn render_preview_clicks(&mut self, area: Rect) {
        self.clickable_links.clear();
        self.clickable_tags.clear();
        self.clickable_tasks.clear();
        let content = self.selected_note().map(|n| n.content.clone()).unwrap_or_default(); 
        {
            let mut y = area.y + 1;
            for (ln, line) in content.lines().enumerate() {
                y += 1;
                if y > area.y + area.height {
                    return;
                }
                let trimmed = line.trim_start();
                if parse_task(trimmed).is_some() {
                    let indent = line.len().saturating_sub(trimmed.len()) as u16;
                    self.clickable_tasks.push((area.x + 1 + indent, y, ln));
                }
                let mut x = area.x + 1;
                for word in line.split_whitespace() {
                    let word_len = word.chars().count() as u16;
                    let word_end = x + word_len;
                    if word_end > area.x + area.width {
                        break;
                    }
                    if word.starts_with("[[") && word.ends_with("]]") {
                        let link_text = &word[2..word.len() - 2];
                        if self.note_exists(link_text) {
                            self.clickable_links.push((x, y, link_text.to_string()));
                        }
                    } else if word.starts_with("#") && word.chars().all(|c| c.is_alphanumeric() || c == '_' || c == '-') {
                        let tag_text = &word[1..];
                        self.clickable_tags.push((x, y, tag_text.to_string()));
                    }
                    x += word_len as u16 + 1;
                }
            }
        }
    }

    fn palette_actions() -> Vec<(String, KeyCode)> {
        [
            ("New note", 'n'),
            ("Daily note", 'd'),
            ("Search and replace", '/'),
            ("Find in note", 'f'),
            ("Tags", 't'),
            ("Graph view", 'g'),
            ("Tasks", 'T'),
            ("Recent notes", 'o'),
            ("Toggle bookmark", 'b'),
            ("Bookmarks", 'B'),
            ("Random note", 'z'),
            ("Next tab", ']'),
            ("Previus tab", '['),
            ("Close tab", 'x'),
            ("Toggle split pane", '\\'),
            ("Pin note to split", '|'),
            ("Health check", 'u'),
            ("Outline", 'O'),
            ("Properties", 'p'),
            ("Rename note", 'R'),
            ("Duplicate note", 'Y'),
            ("Copy note path", 'C'),
            ("Copy wiki link", 'v'),
            ("Show in File Explorer", 'W'),
            ("Move note", 'm'),
            ("Trash", 'X'),
            ("Switch vault", 'G'),
            ("Help", '?'),
            ("Sort notes", 's'),
            ("Edit note", 'e'),
            ("External editor", 'E'),
            ("Delete note", 'D'),
            ("Reload vault", 'r'),
            ("Back", 'h'),
            ("Forward", 'l'),
            ("Quit", 'q'),
        ]
        .iter()
        .map(|(label, c)| (label.to_string(), KeyCode::Char(*c)))
        .collect()
    }

    fn open_palette(&mut self) {
        self.palette_open = true;
        self.palette_query.clear();
        self.update_palette();
    }

    fn update_palette(&mut self) {
        let q = self.palette_query.clone();
        self.palette_matches = Self::palette_actions()
            .into_iter()
            .filter(|(label, _)| fuzzy(&q, label))
            .collect();
        self.palette_state.select(if self.palette_matches.is_empty() {
            None
        } else {
            Some(0)
        });
    }

    fn handle_palette_key(&mut self, code: KeyCode) {
        match code {
            KeyCode::Esc => self.palette_open = false,
            KeyCode::Down | KeyCode::Tab => self.palette_state.select_next(),
            KeyCode::Up | KeyCode::BackTab => self.palette_state.select_previous(),
            KeyCode::Enter => {
                let picked = self
                    .palette_state
                    .selected()
                    .and_then(|i| self.palette_matches.get(i))
                    .map(|(_, c)| *c);
                self.palette_open = false;
                if let Some(code) = picked {
                    self.handle_key(code);
                }
            }
            KeyCode::Backspace => {
                self.palette_query.pop();
                self.update_palette();
            }
            KeyCode::Char(c) => {
                self.palette_query.push(c);
                self.update_palette();
            }
            _ => {}
        }
    }

    fn handle_key(&mut self, code: KeyCode) {
        if self.palette_open {
            self.handle_palette_key(code);
            return;
        }
        if self.find_open {
            self.handle_find_key(code);
            return;
        }
        if self.switcher_open {
            self.handle_switcher_key(code);
            return;
        }
        if self.prompt_open {
            self.handle_prompt_key(code);
            return;
        }
        if self.search_open {
            self.handle_search_key(code);
            return;
        }
        if self.tag_open {
            self.handle_tag_key(code);
            return;
        }
        if self.graph_open {
            self.handle_graph_key(code);
            return;
        }
        if self.help_open {
            match code {
                KeyCode::Down | KeyCode::Char('j') => {
                    self.help_scroll = self.help_scroll.saturating_add(1)
                }
                KeyCode::Up | KeyCode::Char('k') => {
                    self.help_scroll = self.help_scroll.saturating_sub(1)
                }
                KeyCode::PageDown => self.help_scroll = self.help_scroll.saturating_add(1),
                KeyCode::PageUp => self.help_scroll = self.help_scroll.saturating_sub(1),
                _ => self.help_open = false,
            }
            return;
        }
        if self.confirm_delete {
            self.confirm_delete = false;
            if code == KeyCode::Char('y') {
                self.delete_selected();
            }
            return;
        }
        if self.health_open {
            self.handle_health_key(code);
            return;
        }
        if self.outline_open {
            self.handle_outline_key(code);
            return;
        }
        if self.vault_open {
            self.handle_vault_key(code);
            return;
        }
        if self.tasks_open {
            self.handle_tasks_key(code);
            return;
        }
        if self.recent_open {
            self.handle_recent_key(code);
            return;
        }
        if self.trash_open {
            self.handle_trash_key(code);
            return;
        }
        if self.props_open {
            self.handle_props_key(code);
            return;
        }
        if self.bookmarks_open {
            self.handle_bookmarks_key(code);
            return;
        }
        let code = match code {
            KeyCode::Char(c) => self
                .keymap
                .get(&c)
                .and_then(|a| action_to_code(a))
                .unwrap_or(KeyCode::Char(c)),
            other => other,
        };
        match code {
            KeyCode::Char('q') | KeyCode::Esc => self.should_quit = true,
            KeyCode::Tab | KeyCode::BackTab => {
                if self.split {
                    if self.pane_focus == 0 {
                        self.pane_focus = 1;
                        self.focus = Focus::Preview;
                        self.status = "Focus: split pane".to_string();
                    } else {
                        self.pane_focus = 0;
                        self.focus = Focus::Preview;
                        self.status = "Focus: main pane".to_string();
                    }
                } else {
                    self.focus = match self.focus {
                        Focus::Notes => Focus::Links,
                        Focus::Links => Focus::Backlinks,
                        Focus::Backlinks => Focus::Preview,
                        Focus::Preview => Focus::Notes,
                    };
                }
            }
            KeyCode::Down | KeyCode::Char('j') => match self.focus {
                Focus::Notes => self.move_note_selection(1),
                Focus::Links => self.link_state.select_next(),
                Focus::Backlinks => self.back_state.select_next(),
                Focus::Preview => {
                    if self.split && self.pane_focus == 1 { self.split_cursor = self.split_cursor.saturating_add(1); }
                    else { self.move_view_cursor(1); }
                }
            }, 
            KeyCode::Up | KeyCode::Char('k') => match self.focus {
                Focus::Notes => self.move_note_selection(-1),
                Focus::Links => self.link_state.select_previous(),
                Focus::Backlinks => self.back_state.select_previous(),
                Focus::Preview => {
                    if self.split && self.pane_focus == 1 { self.split_cursor = self.split_cursor.saturating_sub(1); }
                    else { self.move_view_cursor(-1); }
                }
            },
            KeyCode::Enter => {
                if self.focus == Focus::Links {
                    self.follow_link();
                } else if self.focus == Focus::Backlinks {
                    let target = self
                        .back_state
                        .selected()
                        .and_then(|i| self.backlinks().get(i).map(|n| n.path.clone()));
                    if let Some(path) = target {
                        if let Some(note_idx) = self.notes.iter().position(|n| n.path == path) {
                            let p = if self.split { self.pane_focus } else { 0 };
                            self.pane_jump_to(p, note_idx);
                        }
                    }
                } else if self.focus == Focus::Notes {
                    self.toggle_folder();
                }
            }
            KeyCode::PageDown => self.scroll_preview(10),
            KeyCode::PageUp => self.scroll_preview(-10),
            KeyCode::Home => self.preview_scroll = 0,
            KeyCode::End => self.preview_scroll = u16::MAX,
            KeyCode::Backspace | KeyCode::Char('h') => self.go_back(),
            KeyCode::Char('l') => self.go_forward(),
            KeyCode::Char('r') => self.reload(),
            KeyCode::Char('[') => self.prev_tab(),
            KeyCode::Char(']') => self.next_tab(),
            KeyCode::Char('x') if self.focus != Focus::Preview => self.close_active_tab(),
            KeyCode::Char('\\') => {
                self.split = !self.split;
                if self.split && self.split_idx.is_none() {
                    self.split_idx = self.selected_note_idx();
                }
                self.status = if self.split { "Split on".to_string() } else { "Split off".to_string() };
            }
            KeyCode::Char('|') => {
                self.split_idx = self.selected_note_idx();
                self.split = true;
                self.split_scroll = 0;
                self.status = "Pinned note to split pane".to_string();
            }
            KeyCode::Char('-') if self.split => {
                self.split_scroll = self.split_scroll.saturating_sub(3);
            }
            KeyCode::Char('=') if self.split => {
                self.split_scroll = self.split_scroll.saturating_add(3);
            }
            KeyCode::Char('c') if self.focus == Focus::Preview => {
                self.clickable_links.clear();
                self.clickable_tags.clear();
            },
            KeyCode::Char('e') => self.start_editing(),
            KeyCode::Char('E') => self.edit_requested = true,
            KeyCode::Char('n') => {
                self.prompt_text.clear();
                self.prompt_rename = false;
                self.prompt_move = false;
                self.prompt_open = true;
            }
            KeyCode::Char('d') => self.open_daily(),
            KeyCode::Char('/') => self.open_search(),
            KeyCode::Char('f') => self.open_find(),
            KeyCode::Char('t') => self.open_tags(),
            KeyCode::Char('g') => self.open_graph(),
            KeyCode::Char('?') => {
                self.help_scroll = 0;
                self.help_open = true;
            }
            KeyCode::Char('W') => self.show_in_explorer(),
            KeyCode::Char('v') => self.copy_wiki_link(),
            KeyCode::Char('D') => {
                if self.selected_note().is_some() {
                    self.confirm_delete = true;
                }
            }
            KeyCode::Char('R') => {
                if let Some(name) = self.selected_note().map(|n| n.name.clone()) {
                    self.prompt_text = name;
                    self.prompt_rename = true;
                    self.prompt_open = true;
                }
            }
            KeyCode::Char('Y') => self.duplicate_selected(),
            KeyCode::Char('C') => self.copy_note_path(),
            KeyCode::Char('m') => {
                if let Some(rel) = self.selected_note().map(|n| n.rel.clone()) {
                    let folder = rel.rsplit_once('/').map(|(p, _)| p.to_string()).unwrap_or_default();
                    self.prompt_text = folder;
                    self.prompt_move = true;
                    self.prompt_rename = false;
                    self.prompt_open = true;
                }
            }
            KeyCode::Char('T') => self.open_tasks(),
            KeyCode::Char('o') => self.open_recent(),
            KeyCode::Char('b') => self.toggle_bookmark(),
            KeyCode::Char('B') => self.open_bookmarks(),
            KeyCode::Char('z') => self.open_random_note(),
            KeyCode::Char('u') => self.open_health(),
            KeyCode::Char('p') => self.open_props(),
            KeyCode::Char('X') => self.open_trash(),
            KeyCode::Char('G') => self.open_vaults(),
            KeyCode::Char(':') => self.open_palette(),
            KeyCode::Char('s') => {
                self.sort_modified = !self.sort_modified;
                self.refresh_after_edit();
                self.status = if self.sort_modified {
                    "Sorted by last modified".to_string()
                } else {
                    "Sorted by name".to_string()
                };
            }
            KeyCode::Char('O') => self.open_outline(),
            _ => {}
        }
    }
}

fn row_in(area: Rect, x: u16, y: u16) -> Option<usize> {
    if x > area.x
        && x < area.x + area.width.saturating_sub(1)
        && y > area.y 
        && y < area.y + area.height.saturating_sub(1)
    {
        Some((y - area.y - 1) as usize)
    } else {
        None
    }
}

fn fuzzy(query: &str, name: &str) -> bool {
    let lower = name.to_lowercase();
    let mut chars = lower.chars();
    query
        .to_lowercase()
        .chars()
        .all(|qc| chars.any(|c| c == qc))
}

fn find_close(chars: &[char], from: usize, marker: &[char]) -> Option<usize> {
    let n = marker.len();
    if chars.len() < n {
        return None;
    }
    (from..=chars.len() - n).find(|&j| chars[j..j + n] == *marker)
}

fn push_buf(spans: &mut Vec<Span<'static>>, buf: &mut String, base: Style) {
    if !buf.is_empty() {
        spans.push(Span::styled(std::mem::take(buf), base));
    }
}

fn inline_spans(text: &str, base: Style) -> Vec<Span<'static>> {
    let chars: Vec<char> = text.chars().collect();
    let mut spans: Vec<Span<'static>> = Vec::new();
    let mut buf = String::new();
    let mut i = 0;

    while i < chars.len() {
        let c = chars[i];

        // [[wikilink]]
        if c == '[' && chars.get(i + 1) == Some(&'[') {
            if let Some(end) = find_close(&chars, i + 2, &[']', ']']) {
                push_buf(&mut spans, &mut buf, base);
                let s: String = chars[i..end + 2].iter().collect();
                spans.push(Span::styled(s, base.fg(Color::Yellow)));
                i = end + 2;
                continue;
            }
        }

        // **bold**
        if c == '*' && chars.get(i + 1) == Some(&'*') {
            if let Some(end) = find_close(&chars, i + 2, &['*', '*']) {
                if end > i + 2 {
                    push_buf(&mut spans, &mut buf, base);
                    let s: String = chars[i + 2..end].iter().collect();
                    spans.push(Span::styled(s, base.add_modifier(Modifier::BOLD)));
                    i = end + 2;
                    continue;
                }
            }
        }

        // *italic*
        if c == '*'
            && chars
                .get(i + 1)
                .map_or(false, |n| !n.is_whitespace() && *n != '*')
        {
            if let Some(end) = find_close(&chars, i + 1, &['*']) {
                push_buf(&mut spans, &mut buf, base);
                let s: String = chars[i + 1..end].iter().collect();
                spans.push(Span::styled(s, base.add_modifier(Modifier::ITALIC)));
                i = end + 1;
                continue;
            }
        }

        // `inline code`
        if c == '`' {
            if let Some(end) = find_close(&chars, i + 1, &['`']) {
                push_buf(&mut spans, &mut buf, base);
                let s: String = chars[i + 1..end].iter().collect();
                spans.push(Span::styled(s, base.fg(Color::Green)));
                i = end + 1;
                continue;
            }
        }

        buf.push(c);
        i += 1;
    }
    push_buf(&mut spans, &mut buf, base);
    spans
}

fn expand_embeds(content: &str, notes: &[Note], depth: u8) -> String {
    if depth > 3 {
        return content.to_string();
    }
    let re = Regex::new(r"!\[\[([^\]]+)\]\]").unwrap();
    re.replace_all(content, |caps: &regex::Captures| {
        let raw = caps[1].trim();
        let (target, heading) = raw.split_once('#').unwrap_or((raw, ""));
        let Some(idx) = resolve_link(notes, target) else {
            return format!("Missing embed: [[{raw}]]");
        };
        let text = notes[idx].content.as_str();
        if heading.is_empty() {
            return expand_embeds(text, notes, depth + 1);
        }
        let wanted = heading.trim();
        if let Some(block) = wanted.strip_prefix('^') {
            let needle = format!(" ^{}", block.to_lowercase());
            let found = text.lines().find(|l| l.to_lowercase().ends_with(&needle));
            return match found {
                Some(line) => {
                    let cleaned = Regex::new(r"\s+\^[A-Za-z0-9-]+\s*$")
                        .unwrap()
                        .replace(line, "")
                        .into_owned();
                    expand_embeds(&cleaned, notes, depth + 1)
                }
                None => format!("Block not found: [[{raw}]]"),
            };
        }
        let wanted = wanted.to_lowercase();
        let lines: Vec<&str> = text.lines().collect();
        let Some(start) = heading_line(text, &wanted) else {
            return format!("Heading not found: [[{raw}]]");
        };
        let level = lines[start].chars().take_while(|&c| c == '#').count();
        let mut out = vec![lines[start].to_string()];
        for line in lines.iter().skip(start + 1) {
            let t = line.trim_start();
            let l = t.chars().take_while(|&c| c == '#').count();
            if (1..=6).contains(&l) && l <= level && t.chars().nth(l) == Some(' ') {
                break;
            }
            out.push((*line).to_string());
        }
        expand_embeds(&out.join("\n"), notes, depth + 1)
    })
    .into_owned()
}

fn render_markdown(content: &str, width: usize) -> Vec<Line<'static>> {
    let dim = Style::new().fg(Color::DarkGray);
    let mut lines: Vec<Line<'static>> = Vec::new();
    let mut in_code = false;
    let mut in_front = false;

    for (i, raw) in content.lines().enumerate() {
        // YAML frontmatter at the top of the file
        if i == 0 && raw.trim() == "---" {
            in_front = true;
            lines.push(Line::styled(raw.to_string(), dim));
            continue;
        }
        if in_front {
            lines.push(Line::styled(raw.to_string(), dim));
            if raw.trim() == "---" {
                in_front = false;
            }
            continue;
        }

        // Fenced code blocks
        if raw.trim_start().starts_with("```") {
            in_code = !in_code;
            lines.push(Line::styled(raw.to_string(), dim));
            continue;
        }
        if in_code {
            lines.push(Line::styled(raw.to_string(), Style::new().fg(Color::Green)));
            continue;
        }

        let trimmed = raw.trim_start();
        let indent = &raw[..raw.len() - trimmed.len()];

        // Horizontal rule (***, ---, ___)
        let t = trimmed.trim();
        if t.len() >= 3
            && (t.chars().all(|c| c == '*')
                || t.chars().all(|c| c == '-')
                || t.chars().all(|c| c == '_'))
        {
            lines.push(Line::styled("─".repeat(width), dim));
            continue;
        }

        // Headings
        let level = trimmed.chars().take_while(|&c| c == '#').count();
        if (1..=6).contains(&level) && trimmed.chars().nth(level) == Some(' ') {
            let text = trimmed[level + 1..].trim().to_string();
            match level {
                1 => {
                    let style = Style::new().fg(Color::Cyan).add_modifier(Modifier::BOLD);
                    lines.push(Line::styled(text.to_uppercase(), style));
                    lines.push(Line::styled("═".repeat(width), Style::new().fg(Color::Cyan)));
                }
                2 => {
                    let style = Style::new().fg(Color::Blue).add_modifier(Modifier::BOLD);
                    let underline = "─".repeat(text.chars().count());
                    lines.push(Line::styled(text, style));
                    lines.push(Line::styled(underline, Style::new().fg(Color::Blue)));
                }
                3 => {
                    let style = Style::new().fg(Color::Magenta).add_modifier(Modifier::BOLD);
                    lines.push(Line::styled(format!("▌ {text}"), style));
                }
                _ => {
                    let style = Style::new().fg(Color::Magenta).add_modifier(Modifier::ITALIC);
                    lines.push(Line::styled(text, style));
                }
            }
            continue;
        }

        if trimmed.starts_with('>') {
            let mut depth = 0;
            let mut rest = trimmed;
            while let Some(r) = rest.strip_prefix('>') {
                depth += 1;
                rest = r.trim_start();
            }
            if let Some(inner) = rest.strip_prefix("[!") {
                if let Some(end) = inner.find(']') {
                    let kind = inner[..end].trim().to_lowercase();
                    let title = inner[end + 1..]
                        .trim_start_matches('-')
                        .trim_start_matches('+')
                        .trim();
                    let label = if title.is_empty() {
                        kind.to_uppercase()
                    } else {
                        title.to_string()
                    };
                    let color = match kind.as_str() {
                        "tip" | "success" | "done" => Color::Green,
                        "warning" | "caution" | "attention" => Color::Yellow,
                        "danger" | "error" | "bug" | "failure" => Color::Red,
                        "example" | "quote" | "abstract" | "summary" => Color::Magenta,
                        "info" | "todo" => Color::Blue,
                        _ => Color::Cyan,
                    };
                    let style = Style::new().fg(color).add_modifier(Modifier::BOLD);
                    let mut spans = vec![Span::styled("| ".repeat(depth), Style::new().fg(color))];
                    spans.push(Span::styled(format!("[!{}] {}", kind, label), style));
                    lines.push(Line::from(spans));
                    continue;
                }
            }
            let qstyle = dim.add_modifier(Modifier::ITALIC);
            let mut spans = vec![Span::styled("| ".repeat(depth), dim)];
            spans.extend(inline_spans(rest, qstyle));
            lines.push(Line::from(spans));
            continue;
        }

        // Tasks: - [ ] and - [x]
        if let Some((done, text)) = parse_task(trimmed) {
            let (mark, mark_style) = if done {
                ("☑ ", Style::new().fg(Color::Green))
            } else {
                ("☐ ", Style::new().fg(Color::Yellow))
            };
            let body_style = if done {
                dim.add_modifier(Modifier::CROSSED_OUT)
            } else {
                Style::new()
            };
            let mut spans = vec![Span::raw(indent.to_string()), Span::styled(mark, mark_style)];
            spans.extend(inline_spans(text, body_style));
            lines.push(Line::from(spans));
            continue;
        }
        
        // Bullet lists (-, *, +), nested by indentation
        if trimmed.starts_with("- ") || trimmed.starts_with("* ") || trimmed.starts_with("+ ") {
            let depth = indent.len() / 2;
            let bullet = if depth % 2 == 0 { "•" } else { "◦" };
            let mut spans = vec![Span::raw(format!("{indent}{bullet}"))];
            spans.extend(inline_spans(&trimmed[2..], Style::new()));
            lines.push(Line::from(spans));
            continue;
        }

        // Ordered lists (1. 2. 3.)
        let digits = trimmed.chars().take_while(|c| c.is_ascii_digit()).count();
        if digits > 0 && trimmed[digits..].starts_with(". ") {
            let mut spans = vec![Span::styled(
                format!("{indent}{}", &trimmed[..digits + 2]),
                Style::new().fg(Color::Cyan),
            )];
            spans.extend(inline_spans(&trimmed[digits + 2..], Style::new()));
            lines.push(Line::from(spans));
            continue;
        }

        // Normal text
        lines.push(Line::from(inline_spans(raw, Style::new())));
    }
    lines
}

fn heading_line(content: &str, wanted: &str) -> Option<usize> {
    let mut in_code = false;
    let mut in_front = false;
    for (ln, raw) in content.lines().enumerate() {
        if ln == 0 && raw.trim() == "---" {
            in_front = true;
            continue;
        }
        if in_front {
            if raw.trim() == "---" {
                in_front = false;
            }
            continue;
        }
        if raw.trim_start().starts_with("```") {
            in_code = !in_code;
            continue;
        }
        if in_code {
            continue;
        }
        let trimmed = raw.trim_start();
        let level = trimmed.chars().take_while(|&c| c == '#').count();
        if (1..=6).contains(&level)
            && trimmed.chars().nth(level) == Some(' ')
            && trimmed[level + 1..].trim().to_lowercase() == wanted
        {
            return Some(ln);
        }
    }
    None
}

fn resolve_link(notes: &[Note], target: &str) -> Option<usize> {
    let t = target.split('#').next().unwrap_or(target)
        .trim().trim_start_matches("./").replace('\\', "/").to_lowercase();
    if let Some(i) = notes.iter().position(|n| n.rel.to_lowercase() == t) {
        return Some(i);
    }
    if t.contains('/') {
        return notes.iter().position(|n| n.rel.to_lowercase().ends_with(&format!("/{t}")));
    }
    if let Some(i) = notes.iter().position(|n| n.name.to_lowercase() == t) {
        return Some(i);
    }
    notes
        .iter()
        .position(|n| parse_aliases(&n.content).iter().any(|a| *a == t))
}

fn parse_links(content: &str) -> Vec<String> {
    let re = Regex::new(r"\[\[([^\]|]+)(?:[|][^\]]*)?\]\]").unwrap();
    let links: Vec<String> = re
        .captures_iter(content)
        .map(|c| c[1].trim().to_lowercase())
        .collect();
    links
}

fn parse_aliases(content: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let rest = match content.strip_prefix("---") {
        Some(r) => r,
        None => return out,
    };
    let end = match rest.find("\n---") {
        Some(e) => e,
        None => return out,
    };
    let mut in_aliases = false;
    for line in rest[..end].lines() {
        let t = line.trim();
        if let Some(raw) = t.strip_prefix("aliases:") {
            in_aliases = true;
            let items = raw.trim().trim_start_matches('[').trim_end_matches(']');
            for x in items.split(',') {
                let a = x.trim().trim_matches('\'');
                let a = a.trim_matches('"');
                if !a.is_empty() {
                    out.push(a.to_lowercase());
                }
            }
            continue;
        }
        if in_aliases {
            if let Some(x) = t.strip_prefix("- ") {
                let a = x.trim().trim_matches('\'');
                let a = a.trim_matches('"');
                if !a.is_empty() {
                    out.push(a.to_lowercase());
                }
            } else if !t.is_empty() {
                in_aliases = false;
            }
        }
    }
    out
}

fn parse_tags(content: &str) -> Vec<String> {
    let re = Regex::new(r"(?m)(?:^|\s)#([A-Za-z][\w/-]*)").unwrap();
    let mut tags: Vec<String> = re
        .captures_iter(content)
        .map(|c| c[1].to_lowercase())
        .collect();
    if let Some(rest) = content.strip_prefix("---") {
        if let Some(end) = rest.find("\n---") {
            let front = &rest[..end];
            let mut in_tags = false;
            for line in front.lines() {
                let t = line.trim();
                if let Some(raw) = t.strip_prefix("tags:") {
                    in_tags = true;
                    let items = raw.trim()
                        .trim_start_matches('[')
                        .trim_end_matches(']');
                    for x in items.split(',') {
                        let tag = x.trim()
                            .trim_matches('\'') 
                            .trim_matches('"')
                            .trim_start_matches('#');
                        if !tag.is_empty() {
                            tags.push(tag.to_lowercase());
                        }
                    }
                    continue;
                }
                if in_tags {
                    if let Some(x) = t.strip_prefix("- ") {
                        let tag = x.trim()
                            .trim_matches('\'')
                            .trim_matches('"')
                            .trim_start_matches('#');
                        if !tag.is_empty() {
                            tags.push(tag.to_lowercase());
                        }
                    } else if !t.is_empty() {
                        in_tags = false;
                    }
                }
            }
        }
    }
    tags.sort();
    tags.dedup();
    tags
}

fn graph_layout(visible: &[(usize, u8)], rx: f64, ry: f64, r1: f64) -> Vec<(f64, f64)> {
    let n1 = visible.iter().filter(|(_, r)| *r == 1).count();
    let n2 = visible.iter().filter(|(_, r)| *r == 2).count();
    let (mut i1, mut i2) = (0usize, 0usize);
    visible
        .iter()
        .map(|&(_, ring)| match ring {
            0 => (0.0, 0.0),
            1 => {
                let a = std::f64::consts::TAU * i1 as f64 / n1 as f64
                    - std::f64::consts::FRAC_PI_2;
                i1 += 1;
                (a.cos() * rx * r1, a.sin() * ry * r1)
            }
            _ => {
                let a = std::f64::consts::TAU * i2 as f64 / n2 as f64
                    - std::f64::consts::FRAC_PI_2;
                i2 += 1;
                (a.cos() * rx, a.sin() * ry)
            }
        })
        .collect()
}

fn ac_query(ta: &TextArea) -> Option<String> {
    let(row, col) = ta.cursor();
    let line = ta.lines().get(row)?;
    let before: String = line.chars().take(col).collect();
    let pos = before.rfind("[[")?;
    let after = &before[pos + 2..];
    if after.contains(|c| c == ']' || c == '|' || c == '#') {
        return None;
    }
    Some(after.to_string())
}

fn parse_task(trimmed: &str) -> Option<(bool, &str)> {
    for p in ["- ", "* ", "+ "] {
        if let Some(rest) = trimmed.strip_prefix(p) {
            if let Some(t) = rest.strip_prefix("[ ] ") {
                return Some((false, t));
            }
            if let Some(t) = rest
                .strip_prefix("[x] ")
                .or_else(|| rest.strip_prefix("[X] "))
            {
                return Some((true, t));
            }
        }
    }
    None
}

fn link_original(content: &str, lower: &str) -> Option<String> {
    let re = Regex::new(r"\[\[([^\]|]+)(?:[|][^\]]*)?\]\]").unwrap();
    let found = re
        .captures_iter(content)
        .map(|c| c[1].trim().to_string())
        .find(|s| s.to_lowercase() == lower);
    found
}

fn vault_stamp(vault: &Path) -> (usize, u128) {
    let mut count = 0usize;
    let mut sum = 0u128;
    for e in WalkDir::new(vault)
            .into_iter()
            .filter_entry(|e| e.depth() == 0 || !e.file_name().to_string_lossy().starts_with('.'))
            .filter_map(|e| e.ok())
    {
        if e.path().extension().map_or(false, |x| x == "md") {
            count += 1;
            if let Ok(m) = e.metadata() {
                if let Ok(t) = m.modified() {
                    if let Ok(d) = t.duration_since(std::time::UNIX_EPOCH) {
                        sum = sum.wrapping_add(d.as_nanos());
                    }
                }
            }
        }
    }
    (count, sum)
}

fn known_vaults(current: &Path) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = vec![current.to_path_buf()];
    if let Some(s) = read_config().get("vaults") {
        for p in s.split(';') {
            let p = p.trim();
            if p.is_empty() {
                continue;
            }
            let pb = PathBuf::from(p);
            if pb.is_dir() && !v.contains(&pb) {
                v.push(pb);
            }
        }
    }
    v
}

fn load_keymap() -> std::collections::HashMap<char, String> {
    let mut map = std::collections::HashMap::new();
    let cfg = read_config();
    for key in ["remap", "bind"] {
        if let Some(s) = cfg.get(key) {
            for pair in s.split(',') {
                let parts: Vec<&str> = pair.trim().split(':').collect();
                if parts.len() == 2 && !parts[0].is_empty() && !parts[1].is_empty() {
                    if let Some(from) = parts[0].chars().next() {
                        map.insert(from, parts[1].to_string());
                    }
                }
            }
        }
    }
    map
}

fn action_to_code(action: &str) -> Option<KeyCode> {
    let key = match action.to_lowercase().as_str() {
        "search" => '/',
        "tags" => 't',
        "graph" => 'g',
        "tasks" => 'T',
        "recent" => 'o',
        "health" => 'u',
        "outline" => 'O',
        "daily" => 'd',
        "new" => 'n',
        "rename" => 'R',
        "trash" => 'X',
        "vaults" => 'G',
        "help" => '?',
        "back" => 'h',
        "forward" => 'l',
        "reload" => 'r',
        "edit" => 'e',
        "external" => 'E',
        "delete" => 'D',
        "sort" => 's',
        other => return other.chars().next().map(KeyCode::Char),
    };
    Some(KeyCode::Char(key))
}

fn config_path() -> Option<PathBuf> {
    let base = env::var_os("APPDATA")
        .map(PathBuf::from)
        .or_else(|| env::var_os("XDG_CONFIG_HOME").map(PathBuf::from))
        .or_else(|| env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))?;
    Some(base.join("shale").join("config.txt"))
}

fn read_config() -> std::collections::HashMap<String, String> {
    let mut map = std::collections::HashMap::new();
    if let Some(text) = config_path().and_then(|p| fs::read_to_string(p).ok()) {
        for line in text.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            if let Some((k, v)) = line.split_once('=') {
                map.insert(
                    k.trim().to_lowercase(),
                    v.trim().trim_matches('"').to_string(),
                );
            }
        }
    }
    map
}

fn write_config(map: &std::collections::HashMap<String, String>) -> io::Result<PathBuf> {
    let path = config_path()
        .ok_or_else(|| io::Error::new(io::ErrorKind::Other, "no config folder found"))?;
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let mut keys: Vec<&String> = map.keys().collect();
    keys.sort();
    let text: String = keys.iter().map(|k| format!("{k} = {}\n", map[*k])).collect();
    fs::write(&path, text)?;
    Ok(path)
} 

fn self_pane_note<'a>(notes: &'a [Note], idx: Option<usize>) -> Option<&'a Note> {
    idx.and_then(|i| notes.get(i))
}

fn ui(frame: &mut Frame, app: &mut App) {
    let [tab_area, body, status_area] =
        Layout::vertical([Constraint::Length(1), Constraint::Min(3), Constraint::Length(1)]).areas(frame.area());
    let tab_line = if app.tabs.is_empty() {
        Line::styled(" (no tabs) ", Style::new().fg(Color::DarkGray))
    } else {
        let mut spans: Vec<Span> = Vec::new();
        let mut pos: u16 = 0;
        let mut active_start: u16 = 0;
        let mut active_end: u16 = 0;
        for (i, note_idx) in app.tabs.iter().enumerate() {
            let name = app.notes.get(*note_idx).map(|n| n.name.as_str()).unwrap_or("?");
            let w = name.chars().count() as u16 + 3;
            if i == app.active_tab {
                active_start = pos;
                active_end = pos + w;
            }
            let style = if i == app.active_tab {
                Style::new().fg(Color::Black).bg(Color::Cyan).add_modifier(Modifier::BOLD)
            } else {
                Style::new().fg(Color::DarkGray)
            }; 
            spans.push(Span::styled(format!(" {} ", name), style));
            spans.push(Span::raw(" "));
            pos += w;
        }
        let width = tab_area.width.saturating_sub(1);
        if active_start < app.tab_scroll {
            app.tab_scroll = active_start;
        }
        if active_end > app.tab_scroll + width {
            app.tab_scroll = active_end.saturating_sub(width);
        }
        Line::from(spans)
    };
    frame.render_widget(Paragraph::new(tab_line).scroll((0, app.tab_scroll)), tab_area);
    let left_pct: u16 = if app.show_left { 30 } else { 0 };
    let links_h: u16 = if app.show_links { 10 } else { 0 };
    let [left, right] = Layout::horizontal([
        Constraint::Percentage(left_pct),
        Constraint::Percentage(100 - left_pct),
    ])
    .areas(body);
    let [preview_area, links_area] =
        Layout::vertical([Constraint::Min(5), Constraint::Length(links_h)]).areas(right);
    app.preview_width = preview_area.width.saturating_sub(2) as usize;
    let [out_area, back_area] = 
        Layout::horizontal([Constraint::Percentage(50), Constraint::Percentage(50)])
            .areas(links_area);
    app.notes_area = left;
    app.links_rect = out_area;
    app.back_rect = back_area;
    
    let status_line = if app.confirm_delete {
        let name = app
            .selected_note()
            .map(|n| n.name.clone())
            .unwrap_or_default();
        Line::styled(
            format!(" Move '{name}' to .trash? (y = yes, any other key = cancel) "),
            Style::new().fg(Color::Black).bg(Color::Red),
        )
    } else if !app.status.is_empty() {
        Line::styled(
            format!(" {} ", app.status),
            Style::new().fg(Color::Black).bg(Color::Green),
        )
    } else {
        let vault_name = app
            .vault
            .file_name()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_else(|| "vault".to_string());
        let words = app
            .selected_note()
            .map_or(0, |n| n.content.split_whitespace().count());
        let pane = match app.focus {
            Focus::Notes => "Notes",
            Focus::Links => "Links",
            Focus::Backlinks => "Backlinks",
            Focus::Preview =>  "Preview",
        };
        let star = if app
            .selected_note()
            .map_or(false, |n| app.bookmarks.iter().any(|p| *p == n.path))
        {
            "★ "
        } else {
            ""
        };
        Line::styled(
            format!(
                " {} | {}{} pane | {} notes | {} words ? help",
                vault_name,
                star,
                pane,
                app.notes.len(),
                words
            ),
            Style::new().fg(Color::DarkGray),
        )
    };
    frame.render_widget(Paragraph::new(status_line), status_area);

    // Left pane: note list
    let items: Vec<ListItem> = app
        .rows
        .iter()
        .map(|row| match row {
            TreeRow::Folder(path) => ListItem::new(Span::styled(
                format!("{path}/"),
                Style::new().fg(Color::Cyan).add_modifier(Modifier::BOLD),
            )),
            TreeRow::Note(i) => {
                let mark = if app.bookmarks.iter().any(|p| *p == app.notes[*i].path) {
                    "★ "
                } else {
                    "  "
                };
                ListItem::new(format!("{mark}{}", app.notes[*i].rel))
            }
        })
        .collect();
    let list = List::new(items)
        .block(
            Block::bordered()
                .title(" Notes ")
                .border_style(if app.focus == Focus::Notes {
                    Style::new().fg(Color::Yellow)
                } else {
                    Style::new()
                }),
        )
        .highlight_style(Style::new().add_modifier(Modifier::REVERSED))
        .highlight_symbol("> ");
    frame.render_stateful_widget(list, left, &mut app.list_state);

    if app.editor.is_some() {
        let [render_area, editor_area] = 
            Layout::vertical([Constraint::Min(1), Constraint::Percentage(45)]).areas(preview_area);
        let draft = app
            .editor
            .as_ref()
            .map(|ta| ta.lines().join("\n"))
            .unwrap_or_default();
        let expanded = expand_embeds(&draft, &app.notes, 0);
        let rendered = render_markdown(&expanded, render_area.width.saturating_sub(2) as usize);
        let max_scroll = rendered.len().saturating_sub(1) as u16;
        app.preview_scroll = app.preview_scroll.min(max_scroll);
        let back = app.backlinks().len();
        let live_title = format!(
            " Live preview - {}{}",
            app.selected_note().map(|n| n.name.as_str()).unwrap_or(""),
            if back > 0 { format!(" ({back} backlinks)")} else { String::new() }
        );
        frame.render_widget(
            Paragraph::new(rendered)
                .block(Block::bordered().title(live_title))
                .wrap(Wrap { trim: false })
                .scroll((app.preview_scroll, 0)),
            render_area,
        );
        let name = app
            .selected_note()
            .map(|n| n.name.clone())
            .unwrap_or_default();
        let title = if app.discard_warned {
            " Unsaved changes! Esc = discard, Ctrl+S = save".to_string()
        } else if app.editor_dirty {
            format!(" Editing {name} [modified] - Ctrl+S save, Ctrl+Z undo, Ctrl+Y redo, Esc exit")
        } else {
            format!(" Editing {name} - Ctrl+S save, Ctrl+Z undo, Ctrl+Y redo, Esc exit")
        };
        if let Some(ta) = app.editor.as_mut() {
            ta.set_block(
                Block::bordered()
                    .title(title)
                    .border_style(Style::new().fg(Color::Yellow)),
            );
            frame.render_widget(&*ta, editor_area);
        }
    } else {
        let back = app.backlinks().len();
        let (main_area, split_area) = if app.split {
            let [l, r] = Layout::horizontal([Constraint::Percentage(50), Constraint::Percentage(50)]).areas(preview_area);
            (l, Some(r))
        } else {
            (preview_area, None)
        };
        app.preview_width = main_area.width.saturating_sub(2) as usize;
        let (title, content) = match app.selected_note() {
            Some(n) => {
                let title = if back > 0 {
                    format!(" {} ({} backlinks) ", n.name, back)
                } else {
                    format!(" {} ", n.name)
                };
                (title, n.content.clone())
            }
            None => (
                " Preview ".to_string(),
                "This vault has no notes yet. \n\nPress n to create one or d for today's note.".to_string(),
            ),
        };
        let expanded = expand_embeds(&content, &app.notes, 0);
        let mut rendered =render_markdown(&expanded, main_area.width.saturating_sub(2) as usize);
        app.clickable_links.clear();
        app.clickable_tags.clear();
        let max_scroll = rendered.len().saturating_sub(1) as u16;
        app.preview_scroll = app.preview_scroll.min(max_scroll);
        app.cursor_row = app.cursor_row.min(rendered.len().saturating_sub(1));
        let visible_rows = main_area.height.saturating_sub(2) as usize;
        if app.cursor_row >= app.preview_scroll as usize + visible_rows {
            app.preview_scroll = (app.cursor_row + 1 - visible_rows) as u16;
        } else if app.cursor_row < app.preview_scroll as usize {
            app.preview_scroll = app.cursor_row as u16;
        }
        if let Some(line) = rendered.get_mut(app.cursor_row) {
            for span in &mut line.spans {
                span.style = span.style.add_modifier(Modifier::REVERSED);
            }
        }
        let preview = Paragraph::new(rendered)
            .block(
                Block::bordered().title(title).border_style(
                    if app.focus == Focus::Preview {
                        Style::new().fg(Color::Yellow)
                    } else {
                        Style::new()
                    },
                ),
            )
            .wrap(Wrap { trim: false })
            .scroll((app.preview_scroll, 0));
        frame.render_widget(preview, main_area);
        if app.focus == Focus::Preview {
            app.render_preview_clicks(main_area);
        }
        if let Some(sarea) = split_area {
            let (stitle, scontent) = match app.split_idx.and_then(|i| app.notes.get(i)) {
                Some(n) => (format!(" {} [split{}] ", n.name, if app.pane_focus == 1 { " *" } else { "" }), n.content.clone()),
                None => (" Split ".to_string(), "No note pinned. Press | to pin current note.".to_string()),
            };
            let sexp = expand_embeds(&scontent, &app.notes, 0);
            let mut srendered = render_markdown(&sexp, sarea.width.saturating_sub(2) as usize);
            app.split_cursor = app.split_cursor.min(srendered.len().saturating_sub(1));
            let svisible = sarea.height.saturating_sub(2) as usize;
            if app.split_cursor >= app.split_scroll as usize + svisible {
                app.split_scroll = (app.split_cursor + 1 - svisible) as u16;
            } else if app.split_cursor < app.split_scroll as usize {
                app.split_scroll = app.split_cursor as u16;
            }
            if app.pane_focus == 1 {
                if let Some(line) = srendered.get_mut(app.split_cursor) {
                    for span in &mut line.spans {
                        span.style = span.style.add_modifier(Modifier::REVERSED);
                    }
                }
            }
            let smax = srendered.len().saturating_sub(1) as u16;
            app.split_scroll = app.split_scroll.min(smax);
            frame.render_widget(
                Paragraph::new(srendered)
                    .block(
                        Block::bordered()
                            .title(stitle)
                            .border_style(if app.pane_focus == 1 { Style::new().fg(Color::Yellow) } else { Style::new() }),
                        )
                    .wrap(Wrap { trim: false })
                    .scroll((app.split_scroll, 0)),
                sarea,
            );
        }

        if app.notes.is_empty() {
            let area = frame.area();
            let w = area.width.min(58);
            let h = 9.min(area.height);
            let popup = Rect::new(
                area.x + area.width.saturating_sub(w) / 2,
                area.y + area.height.saturating_sub(h) / 2,
                w,
                h,
            );
            frame.render_widget(Clear, popup);
            let lines = vec![
                Line::from(" This vault has no markdown notes yet."),
                Line::from(""),
                Line::from("     n   create a note"),
                Line::from("     d   open today's daily note"),
                Line::from("     G   switch or add a vault"),
                Line::from("     ?   all keybindings"),
            ];
            frame.render_widget(
                Paragraph::new(lines).block(Block::bordered().title(" Welcome to shale ")),
                popup,
            );
        }
    }

    let outgoing: Vec<ListItem> = app
        .selected_note()
        .map(|n| {
            n.links
                .iter()
                .map(|l| {
                    if app.note_exists(l) {
                        ListItem::new(l.clone())
                    } else {
                        ListItem::new(format!("{l} (missing)"))
                    }
                })
                .collect()
        })
        .unwrap_or_default();
    let out_title = format!(" Links ({}) ", outgoing.len());
    let out_list = List::new(outgoing)
        .block(
            Block::bordered()
                .title(out_title)
                .border_style(if app.focus == Focus::Links {
                    Style::new().fg(Color::Yellow)
                } else {
                    Style::new()
                }),
        )
        .highlight_style(Style::new().add_modifier(Modifier::REVERSED))
        .highlight_symbol("> ");
    frame.render_stateful_widget(out_list, out_area, &mut app.link_state);

    let max = back_area.width.saturating_sub(3) as usize;
    let backs: Vec<ListItem> = app
        .backlinks()
        .iter()
        .map(|n| {
            let snippet = app.backlink_snippet(n);
            let mut label = if snippet.is_empty() {
                n.rel.clone()
            } else {
                format!("{}  ·  {}", n.rel, snippet)
            };
            if label.chars().count() > max {
                label = label.chars().take(max.saturating_sub(1)).collect::<String>() + "_";
            }
            ListItem::new(label)
        })
        .collect();
    let back_title = format!(" Backlinks ({}) ", backs.len());
    let back_list = List::new(backs)
        .block(
            Block::bordered()
                .title(back_title)
                .border_style(if app.focus == Focus::Backlinks {
                    Style::new().fg(Color::Yellow)
                } else {
                    Style::new()
                }),
        )
        .highlight_style(Style::new().add_modifier(Modifier::REVERSED))
        .highlight_symbol("> ");
    frame.render_stateful_widget(back_list, back_area, &mut app.back_state);

    if app.switcher_open {
        let area = frame.area();
        let w = area.width * 6 / 10;
        let h = area.height.saturating_sub(2).min(14);
        let popup = Rect::new(area.x + (area.width - w) / 2, area.y + 2, w, h);
        frame.render_widget(Clear, popup);

        let [input_area, results_area] =
            Layout::vertical([Constraint::Length(3), Constraint::Min(1)]).areas(popup);
        
        frame.render_widget(
            Paragraph::new(format!("{}_", app.query))
                .block(Block::bordered().title(" Go to note ")),
            input_area,
        );

        let items: Vec<ListItem> = app
            .matches
            .iter()
            .map(|&i| ListItem::new(app.notes[i].rel.as_str()))
            .collect();
        let results = List::new(items)
            .block(Block::bordered())
            .highlight_style(Style::new().add_modifier(Modifier::REVERSED))
            .highlight_symbol("> ");
        frame.render_stateful_widget(results, results_area, &mut app.switcher_state);
    }

    if app.props_open {
        let area = frame.area();
        let w = area.width * 6 / 10;
        let h = (app.props_items.len() as u16 + 2)
            .max(3)
            .min(area.height.saturating_sub(4));
        let popup = Rect::new(area.x + (area.width - w) / 2, area.y + 2, w, h);
        frame.render_widget(Clear, popup);
        let items: Vec<ListItem> = app
            .props_items
            .iter()
            .map(|(key, value)| ListItem::new(format!("{key}: {value}")))
            .collect();
        let list = List::new(items)
            .block(Block::bordered().title(" Properties - Enter = edit, a = add, Esc = close "))
            .highlight_style(Style::new().add_modifier(Modifier::REVERSED))
            .highlight_symbol("> ");
        frame.render_stateful_widget(list, popup, &mut app.props_state);
    }
    
    if app.search_open {
        let area = frame.area();
        let w = area.width * 8 / 10;
        let h = area.height.saturating_sub(4);
        let popup = Rect::new(area.x + (area.width - w) / 2, area.y + 2, w, h);
        frame.render_widget(Clear, popup);
        let [input_area, replace_area, results_area] = 
            Layout::vertical([
                Constraint::Length(3),
                Constraint::Length(3),
                Constraint::Min(1),
            ])
            .areas(popup);
        
        frame.render_widget(
            Paragraph::new(format!("{}_", app.search_query)).block(
                Block::bordered()
                    .title(" Search all notes ")
                    .border_style(if app.replace_focus {
                        Style::new()
                    } else {
                        Style::new().fg(Color::Yellow)
                    }),
            ),
            input_area,
        );
        frame.render_widget(
            Paragraph::new(format!("{}_", app.replace_text)).block(
                Block::bordered()
                    .title(" Replace with (Tab toggles, Enter = replace all) ")
                    .border_style(if app.replace_focus {
                        Style::new().fg(Color::Yellow)
                    } else {
                        Style::new()
                    }),
            ),
            replace_area,
        );
        let items: Vec<ListItem> = app
            .search_results
            .iter()
            .map(|(i, _, snippet)| {
                ListItem::new(Line::from(vec![
                    Span::styled(
                        format!("{}: ", app.notes[*i].name),
                        Style::new().fg(Color::Cyan),
                    ),
                    Span::raw(snippet.clone()),
                ]))
            })
            .collect();
        let title = format!(" {} matches ", app.search_results.len());
        let list = List::new(items)
            .block(Block::bordered().title(title))
            .highlight_style(Style::new().add_modifier(Modifier::REVERSED))
            .highlight_symbol("> ");
        frame.render_stateful_widget(list, results_area, &mut app.search_state);
    }

    if app.prompt_open {
        let area = frame.area();
        let w = area.width * 6 / 10 ;
        let popup = Rect::new(area.x + (area.width - w) / 2, area.y +2, w, 3);
        frame.render_widget(Clear, popup);
        let title = if app.prompt_prop {
            " New property - type key: value (Enter = add, Esc = cancel) "
        } else if app.prompt_prop {
            " Edit property (Enter = save, Esc = cancel) "
        } else if app.prompt_move {
            " Move note to folder (vault-relative, Enter = move, Esc = cancel) "
        } else if app.prompt_rename {
            " Rename note (Enter = save, Esc = cancel) "
        } else {
            " New note name (Enter = create, Esc = cancel) "
        };
        frame.render_widget(
            Paragraph::new(format!("{}_", app.prompt_text))
                .block(Block::bordered().title(title)),
            popup,
        );
    }
    
    if app.tag_open {
        let area = frame.area();
        let w = area.width * 6 / 10;
        let h = area.height.saturating_sub(4).min(20);
        let popup = Rect::new(area.x + (area.width - w) / 2, area.y + 2, w, h);
        frame.render_widget(Clear, popup);

        let (title, items): (String, Vec<ListItem>) = match app.tag_stage {
            None => (
                format!(" Tags ({}) - Enter = view notes, Esc = close ", app.tag_list.len()),
                app.tag_list
                    .iter()
                    .map(|(t, v)| ListItem::new(format!("#{t} ({})", v.len())))
                    .collect(),
            ),
            Some(ti) => {
                let (t, v) = &app.tag_list[ti];
                (
                    format!(" #{t} - Enter = open, Esc = back "),
                    v.iter()
                        .map(|&i| ListItem::new(app.notes[i].name.clone()))
                        .collect(),
                )
            }
        };
        let results = List::new(items)
            .block(Block::bordered().title(title))
            .highlight_style(Style::new().add_modifier(Modifier::REVERSED))
            .highlight_symbol("> ");
        frame.render_stateful_widget(results, popup, &mut app.tag_state);
    }

    if app.graph_open {
        let area = frame.area();
        let visible = app.graph_visible();
        let sel = app.graph_sel.min(visible.len().saturating_sub(1));

        // Canvas units are braille dots: 2 per cell wide, 4 per cell tall
        let wd = area.width.saturating_sub(2) as f64 * 2.0;
        let hd = area.height.saturating_sub(2) as f64 * 4.0;
        let rx = wd / 2.0 * 0.72;
        let ry = hd / 2.0 * 0.80;
        let r1 = if app.graph_depth >= 2 { 0.5 } else { 0.85 };
        let pos = graph_layout(&visible, rx, ry, r1);

        let mut edges: Vec<(f64, f64, f64, f64)> = Vec::new();
        for (k, &(note_idx, ring)) in visible.iter().enumerate() {
            match ring {
                1 => edges.push((pos[0].0, pos[0].1, pos[k].0, pos[k].1)),
                2 => {
                    let parent = visible
                        .iter()
                        .position(|&(p, r)| r == 1 && app.graph_adj[p].contains(&note_idx));
                    if let Some(p) = parent {
                        edges.push((pos[p].0, pos[p].1, pos[k].0, pos[k].1));
                    }
                }
                _ => {}
            }
        }

        let labels: Vec<(f64, f64, String, Style)> = visible
            .iter()
            .enumerate()
            .map(|(k, &(note_idx, ring))| {
                let name: String = app.notes[note_idx].name.chars().take(18).collect();
                let text = format!("● {name}");
                let mut style = match ring {
                    0 => Style::new().fg(Color::Cyan).add_modifier(Modifier::BOLD),
                    1 => Style::new().fg(Color::White),
                    _ => Style::new().fg(Color::Gray),
                };
                if k == sel {
                    style = Style::new()
                        .fg(Color::Black)
                        .bg(Color::Yellow)
                        .add_modifier(Modifier::BOLD);
                }
                // Center the label on the node
                let x = pos[k].0 - text.chars().count() as f64;
                (x, pos[k].1, text, style)
            })
            .collect();

        let title = format!(
            " Graph: {} ({} shown) - j/k move, Enter recenter, 1/2 depth, Esc close ",
            app.notes[app.graph_center].name,
            visible.len()
        );
        let canvas = Canvas::default()
            .block(Block::bordered().title(title))
            .marker(Marker::Braille)
            .x_bounds([-wd / 2.0, wd / 2.0])
            .y_bounds([-hd / 2.0, hd / 2.0])
            .paint(|ctx| {
                for &(x1, y1, x2, y2) in &edges {
                    ctx.draw(&CanvasLine {
                        x1,
                        y1,
                        x2,
                        y2,
                        color: Color::DarkGray,
                    });
                }
                for (x, y, text, style) in &labels {
                    ctx.print(*x, *y, Line::styled(text.clone(), *style));
                }
            });
        frame.render_widget(Clear, area);
        frame.render_widget(canvas, area);
    }

    if app.help_open {
        let head = Style::new().fg(Color::Cyan).add_modifier(Modifier::BOLD);
        let lines: Vec<Line> = vec![
            Line::styled("Move around", head),
            Line::from("  j / k, arrows   move in the focused list"),
            Line::from("  Tab             switch Notes / Links focus"),
            Line::from("  Enter           follow the selected link"),
            Line::from("  Backspace, h    back         l  forward"),
            Line::from("  PgUp / PgDn     scroll the preview (or mouse wheel)"),
            Line::from("  click           select a note or follow a link"),
            Line::from("  Ctrl+D/Ctrl+U   half-page down/up"),
            Line::from("  Ctrl+B/Ctrl+O   hide or show notes list / links panes"),
            Line::styled("Find", head),
            Line::from("  Ctrl+P          quick switcher"),
            Line::from("  /               search (tag:/path:/file:), Tab = replace field, Enter = replace all"),
            Line::from("  t               browse tags"),
            Line::from("  g               graph view"),
            Line::from("  u               unresolved links and orphans"),
            Line::from("  p               frontmatter properties (a adds one)"),
            Line::from("  O               outline (headings of this note)"),
            Line::styled("Write", head),
            Line::from("  e               edit (Ctrl+S save, Ctrl+Z/Y undo/redo, Ctrl+Enter follow link)"),
            Line::from("  E               edit in an external editor"),
            Line::from("  n               new note        d   daily note"),
            Line::from("  R               rename (updates links)    D   delete to .trash"),
            Line::from("  C               copy note path"),
            Line::from("  v               copy wiki link ([[name]])"),
            Line::from("  W               show in File Explorer"),
            Line::from("  T               task list (Space toggles)"),
            Line::from("  o               recent notes"),
            Line::from("  b               bookmark note   B   bookmarks list"),
            Line::from("  z               random note"),
            Line::styled("Other", head),
            Line::from("  r               reload the vault from disk"),
            Line::from("  ?               this help"),
            Line::from("  q, Esc          quit"),
            Line::from("  s               toggle sort (name / modified)"),
            Line::from("  Ctrl+g          switch vault"),
            Line::from("  \\              toggle split   | pin to split  Tab switches pane when split on"),
            Line::from("  - / =           scroll split pane"),
            Line::from(""),
            Line::styled(
                "j/k or PgUp/PgDn scroll, any other key closes", 
                Style::new().fg(Color::DarkGray)
            ),
        ];
        let area = frame.area();
        let w = (area.width * 7 / 10).max(50).min(area.width);
        let h = (lines.len() as u16 + 2).min(area.height);
        let popup = Rect::new(
            area.x + (area.width - w) / 2,
            area.y + area.height.saturating_sub(h) / 2,
            w,
            h,
        );
        frame.render_widget(Clear, popup);
        let max_scroll = (lines.len() as u16).saturating_sub(h.saturating_sub(2));
        app.help_scroll = app.help_scroll.min(max_scroll);
        frame.render_widget(
            Paragraph::new(lines)
                .block(Block::bordered().title(" Help "))
                .scroll((app.help_scroll, 0)),
            popup,
        );
    }

    if app.tasks_open {
        let area = frame.area();
        let w = area.width * 8 / 10;
        let h = area.height.saturating_sub(4);
        let popup = Rect::new(area.x + (area.width - w) / 2, area.y + 2, w, h);
        frame.render_widget(Clear, popup);
        let items: Vec<ListItem> = app
            .tasks
            .iter()
            .map(|t| {
                let (mark, style) = if t.done {
                    ("☑ ", Style::new().fg(Color::Green))
                } else {
                    ("☐ ", Style::new().fg(Color::Yellow))
                };
                ListItem::new(Line::from(vec![
                    Span::styled(mark, style),
                    Span::raw(t.text.clone()),
                    Span::styled(
                        format!("  - {}", app.notes[t.note].name),
                        Style::new().fg(Color::DarkGray),
                    ),
                ]))
            })
            .collect();
        let title = format!(
            " Tasks ({}) - Space = toggle, Enter = open note, a = {} done, Esc = close",
            app.tasks.len(),
            if app.tasks_show_done { "hide" } else { "show" } 
        );
        let list = List::new(items)
            .block(Block::bordered().title(title))
            .highlight_style(Style::new().add_modifier(Modifier::REVERSED))
            .highlight_symbol("> ");
        frame.render_stateful_widget(list, popup, &mut app.task_state);
    }

    if app.bookmarks_open {
        let area = frame.area();
        let w = area.width * 5 / 10;
        let h = (app.bookmark_items.len() as u16 + 2)
            .max(3)
            .min(area.height.saturating_sub(4));
        let popup = Rect::new(area.x + (area.width - w) / 2, area.y + 2, w, h);
        frame.render_widget(Clear, popup);
        let items: Vec<ListItem> = app
            .bookmark_items
            .iter()
            .map(|&i| ListItem::new(app.notes[i].rel.as_str()))
            .collect();
        let list = List::new(items)
            .block(Block::bordered().title(" Bookmark - Enter = open, d = remove, Esc = close "))
            .highlight_style(Style::new().add_modifier(Modifier::REVERSED))
            .highlight_symbol("> ");
        frame.render_stateful_widget(list, popup, &mut app.bookmark_state);
    }

    if app.bookmarks_open {
        let area = frame.area();
        let w = area.width * 5 / 10;
        let h = (app.bookmark_items.len() as u16 + 2)
            .max(3)
            .max(area.height.saturating_sub(4));
        let popup = Rect::new(area.x + (area.width - w) / 2, area.y + 2, w, h);
        frame.render_widget(Clear, popup);
        let items: Vec<ListItem> = app
            .bookmark_items
            .iter()
            .map(|&i| ListItem::new(app.notes[i].rel.as_str()))
            .collect();
        let list = List::new(items)
            .block(Block::bordered().title("  Bookmarks - Enter = open, d = remove, Esc = close "))
            .highlight_style(Style::new().add_modifier(Modifier::REVERSED))
            .highlight_symbol("> ");
        frame.render_stateful_widget(list, popup, &mut app.bookmark_state);
    }

    if app.recent_open {
        let area = frame.area();
        let w = area.width * 5 / 10;
        let h = (app.recent_items.len() as u16 + 2)
            .max(3)
            .min(area.height.saturating_sub(4));
        let popup = Rect::new(area.x + (area.width - w) / 2, area.y + 2, w, h,);
        frame.render_widget(Clear, popup);
        let items: Vec<ListItem> = app
            .recent_items
            .iter()
            .map(|&i| ListItem::new(app.notes[i].rel.as_str()))
            .collect();
        let list = List::new(items)
            .block(Block::bordered().title(" Recent - Enter = open, Esc = close "))
            .highlight_style(Style::new().add_modifier(Modifier::REVERSED))
            .highlight_symbol("> ");
        frame.render_stateful_widget(list, popup, &mut app.recent_state);
    }

    if app.trash_open {
        let area = frame.area();
        let w = area.width * 6 /10;
        let h = (app.trash_items.len() as u16 + 2)
            .max(3)
            .min(area.height.saturating_sub(4));
        let popup = Rect::new(area.x + (area.width - w) / 2, area.y + 2, w, h);
        frame.render_widget(Clear, popup);
        let items: Vec<ListItem> = app
            .trash_items
            .iter()
            .map(|(_, name)| ListItem::new(name.clone()))
            .collect();
        let list = List::new(items)
            .block(Block::bordered().title(" Trash - Enter = restore, Esc = close "))
            .highlight_style(Style::new().add_modifier(Modifier::REVERSED))
            .highlight_symbol("> ");
        frame.render_stateful_widget(list, popup, &mut app.trash_state);
    }

    if app.health_open {
        let area = frame.area();
        let w = area.width * 8 / 10;
        let h = area.height.saturating_sub(4);
        let popup = Rect::new(area.x + (area.width - w) / 2, area.y + 2, w, h);
        frame.render_widget(Clear, popup);
        let items: Vec<ListItem> = app
            .health_items
            .iter()
            .map(|(_, text)| {
                let color = if text.starts_with("missing") || text.starts_with("unlinked") {
                    Color::Yellow
                } else {
                    Color::DarkGray
                };
                ListItem::new(Span::styled(text.clone(), Style::new().fg(color)))
            })
            .collect();
        let title = format!(
            " Unresolved links, orphans and unlinked mentions ({}) - Enter = open, Esc = close ",
            app.health_items.len()
        );
        let list = List::new(items)
            .block(Block::bordered().title(title))
            .highlight_style(Style::new().add_modifier(Modifier::REVERSED))
            .highlight_symbol("> ");
        frame.render_stateful_widget(list, popup, &mut app.health_state);
    }

    if app.outline_open {
        let area = frame.area();
        let w = area.width * 6 / 10;
        let h = area.height.saturating_sub(4).min(24);
        let popup = Rect::new(area.x + (area.width - w) / 2, area.y + 2, w, h);
        frame.render_widget(Clear, popup);
        let items: Vec<ListItem> = app
            .outline_items
            .iter()
            .map(|(level, _, text)| {
                let color = match level {
                    1 => Color::Cyan,
                    2 => Color::Blue,
                    _ => Color::Magenta,
                };
                ListItem::new(Span::styled(
                    format!("{}{}", " ".repeat(level - 1), text),
                    Style::new().fg(color),
                ))
            })
            .collect();
        let title = format!(
            " Outline ({}) - Enter = jump, Esc = close ",
            app.outline_items.len()
        );
        let list = List::new(items)
            .block(Block::bordered().title(title))
            .highlight_style(Style::new().add_modifier(Modifier::REVERSED))
            .highlight_symbol("> ");
        frame.render_stateful_widget(list, popup, &mut app.outline_state);
    }

    if app.vault_open {
        let area = frame.area();
        let w = area.width * 7 / 10;
        let h = (app.vault_items.len() as u16 + 2)
            .max(3)
            .min(area.height.saturating_sub(4));
        let popup = Rect::new(area.x + (area.width - w) / 2, area.y + 2, w, h);
        frame.render_widget(Clear, popup);
        let items: Vec<ListItem> = app
            .vault_items
            .iter()
            .map(|p| {
                let mark = if *p == app.vault { "◆" } else { " " };
                ListItem::new(format!("{mark} {}", p.display()))
            })
            .collect();
        let list = List::new(items)
            .block(Block::bordered().title(" Vaults - Enter = open, Esc = close "))
            .highlight_style(Style::new().add_modifier(Modifier::REVERSED))
            .highlight_symbol("> ");
        frame.render_stateful_widget(list, popup, &mut app.vault_state);
    }

    if app.ac_open {
        let n = app.ac_matches.len() as u16;
        let h = (n + 2).min(preview_area.height);
        let w = preview_area.width.min(36);
        let popup = Rect::new(
            preview_area.x + preview_area.width.min(2),
            preview_area.y + preview_area.height.saturating_sub(h + 1),
            w,
            h,
        );
        frame.render_widget(Clear, popup);
        let items: Vec<ListItem> = app
            .ac_matches
            .iter()
            .map(|&i| ListItem::new(app.notes[i].name.as_str()))
            .collect();
        let list = List::new(items)
            .block(Block::bordered().title(" Link to... "))
            .highlight_style(Style::new().add_modifier(Modifier::REVERSED))
            .highlight_symbol("> ");
        frame.render_stateful_widget(list, popup, &mut app.ac_state);
    }
    if app.find_open {
        let area = frame.area();
        let w = area.width * 6 / 10;
        let h = (app.find_matches.len() as u16 + 4)
            .max(5)
            .min(area.height.saturating_sub(2));
        let popup = Rect::new(area.x + (area.width - w) / 2, area.y + 2, w, h);
        frame.render_widget(Clear, popup);
        let [input_area, list_area] = 
            Layout::vertical([Constraint::Length(3), Constraint::Min(1)]).areas(popup);
        frame.render_widget(
            Paragraph::new(format!("{}_", app.find_query))
                .block(Block::bordered().title(" Find in note (Enter = jump, Esc = close ")),
            input_area,
        );
        let items: Vec<ListItem> = app
            .find_matches
            .iter()
            .map(|(ln, text,)| ListItem::new(format!("{:>4}: {}", ln + 1, text)))
            .collect();
        let list = List::new(items)
            .block(Block::bordered())
            .highlight_style(Style::new().add_modifier(Modifier::REVERSED))
            .highlight_symbol("> ");
        frame.render_stateful_widget(list, list_area, &mut app.find_state);
    }
    if app.palette_open {
        let area = frame.area();
        let w = area.width * 7 / 10;
        let h = (app.palette_matches.len() as u16 + 4)
            .max(5)
            .min(area.height.saturating_sub(2));
        let popup = Rect::new(
            area.x + (area.width - w) / 2,
            area.y + area.height.saturating_sub(h + 1),
            w,
            h,
        );
        frame.render_widget(Clear, popup);
        let [input_area, list_area] = 
            Layout::vertical([Constraint::Length(3), Constraint::Min(1)]).areas(popup);
        frame.render_widget(
            Paragraph::new(format!(":{}_", app.palette_query))
                .block(Block::bordered().title(" Command palette ")),
            input_area,
        );
        let items: Vec<ListItem> = app
            .palette_matches
            .iter()
            .map(|(label, _)| ListItem::new(label.clone()))
            .collect();
        let list = List::new(items)
            .block(Block::bordered())
            .highlight_style(Style::new().add_modifier(Modifier::REVERSED))
            .highlight_symbol("> ");
        frame.render_stateful_widget(list, list_area, &mut app.palette_state);
    }
}

fn open_editor(terminal: &mut DefaultTerminal, app: &mut App) -> io::Result<()> {
    let Some(path) = app.selected_note().map(|n| n.path.clone()) else {
        return Ok (());
    };
    let editor = env::var("EDITOR")
    .ok()
    .or_else(|| read_config().get("editor").cloned())
    .unwrap_or_else(|| {
        if cfg!(windows) { "notepad".to_string() } else { "vi".to_string() }
    });

    // Hand the terminal back before launching the editor
    execute!(io::stdout(), DisableMouseCapture)?;
    ratatui::restore();

    let _ = if cfg!(windows) {
        Command::new("cmd").arg("/C").arg(&editor).arg(&path).status()
    } else {
        let mut parts = editor.split_whitespace();
        let prog = parts.next().unwrap_or("vi");
        Command::new(prog).args(parts).arg(&path).status()
    };

    // Take the terminal back
    *terminal = ratatui::init();
    execute!(io::stdout(), EnableMouseCapture)?;
    app.refresh_after_edit();
    Ok(())
}

fn run(terminal: &mut DefaultTerminal, app: &mut App) -> io::Result<()> {
    while !app.should_quit {
        terminal.draw(|f| ui(f, app))?;
        if event::poll(Duration::from_millis(500))? {
            match event::read()? {
                Event::Key(key) if key.kind == KeyEventKind::Press => {
                    app.status.clear();
                    if app.editor.is_some() {
                        app.handle_editor_key(key);
                    } else if key.modifiers.contains(KeyModifiers::CONTROL)
                        && key.code == KeyCode::Char('p')
                    {
                        app.open_switcher();
                    } else if key.modifiers.contains(KeyModifiers::CONTROL)
                        && matches!(key.code, KeyCode::Char('d') | KeyCode::Char('u'))
                    {
                        if !app.any_popup() {
                            let rows = terminal.size()?.height;
                            let half = (rows.saturating_sub(11) / 2).max(1) as i32;
                            let delta = if key.code == KeyCode::Char('d') { half } else { -half };
                            app.scroll_preview(delta);
                        }
                    } else if key.modifiers.contains(KeyModifiers::CONTROL)
                        && matches!(key.code, KeyCode::Char('b') | KeyCode::Char('o'))
                    {
                        if !app.any_popup() {
                            if key.code == KeyCode::Char('b') {
                                app.show_left = !app.show_left;
                            } else {
                                app.show_links = !app.show_links;
                            }
                        }
                    } else if key.modifiers.contains(KeyModifiers::CONTROL)
                        && key.code == KeyCode::Char('g')
                    {
                        if !app.any_popup() {
                            app.open_vaults();
                        }
                    } else {
                        app.handle_key(key.code);
                    }
                }
                Event::Mouse(mouse) => match mouse.kind {
                    MouseEventKind::ScrollDown => app.scroll_preview(3),
                    MouseEventKind::ScrollUp => app.scroll_preview(-3),
                    MouseEventKind::Down(MouseButton::Left) => {
                        app.handle_click(mouse.column, mouse.row)
                    }
                    _ => {}
                },
                _ => {}
            }
        }
        app.tick();
        if app.edit_requested {
            app.edit_requested = false;
            open_editor(terminal, app)?;
        }
    }
    Ok(())
}

fn main() -> io::Result<()> {
    let args: Vec<String> = env::args().skip(1).collect();
    let mut config = read_config();

    if args.len() == 2 && args[0] == "--set-vault" {
        config.insert("vault".to_string(), args[1].clone());
        let path = write_config(&config)?;
        println!("Saved vault path to {}", path.display());
        return Ok(());
    }

    if args.len() == 2 && args[0] == "--add-vault" {
        let existing = config.get("vaults").cloned().unwrap_or_default();
        let mut list: Vec<String> = existing
            .split(';')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
        if !list.contains(&args[1]) {
            list.push(args[1].clone());
        }
        config.insert("vaults".to_string(), list.join(";"));
        let path = write_config(&config)?;
        println!("Saved vault list to {}", path.display());
        return Ok(());
    }

    let mut vault = args
        .first()
        .cloned()
        .or_else(|| config.get("vault").cloned())
        .unwrap_or_else(|| ".".to_string());
    if vault.trim().is_empty() {
        vault = ".".to_string();
    }
    // Accept unquoted paths with spaces
    if args.len() > 1 && !Path::new(&vault).is_dir() {
        let joined = args.join(" ");
        if Path::new(&joined).is_dir() {
            vault = joined;
        }
    }
    if !Path::new(&vault).is_dir() {
        eprintln!("Vault folder not found: {vault}");
        println!("Create it? [y/N]");
        let mut answer = String::new();
        io::stdin().read_line(&mut answer)?;
        if answer.trim().eq_ignore_ascii_case("y") {
            fs::create_dir_all(&vault)?;
        } else {
            return Ok(());
        }
    }

    let mut app = App::new(Path::new(&vault));

    let mut terminal = ratatui::init();
    execute!(io::stdout(), EnableMouseCapture)?;
    let result = run(&mut terminal, &mut app);
    execute!(io::stdout(), DisableMouseCapture)?;
    ratatui::restore();
    result
}