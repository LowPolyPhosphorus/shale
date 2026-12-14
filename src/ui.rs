use crate::*;

pub(crate) fn ui(frame: &mut Frame, app: &mut App) {
    let cur_path = app.selected_note().map(|n| n.path.clone());
    if app.last_preview_note != cur_path {
        app.preview_scroll = cur_path
            .as_ref()
            .and_then(|p| app.scroll_memo.get(p))
            .copied()
            .unwrap_or(0);
        app.cursor_row = cur_path
            .as_ref()
            .and_then(|p| app.cursor_memo.get(p))
            .copied()
            .unwrap_or(0);
        app.last_preview_note = cur_path;
    }
    let [tab_area, body, status_area] =
        Layout::vertical([Constraint::Length(1), Constraint::Min(3), Constraint::Length(1)]).areas(frame.area());
        app.tabs_area = tab_area;
    app.clickable_images.clear();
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
        let ndir = app
            .selected_note()
            .and_then(|n| n.path.parent().map(|p| p.to_path_buf()))
            .unwrap_or_else(|| app.vault.clone());
        let rendered = render_markdown(
            &expanded,
            render_area.width.saturating_sub(2) as usize,
            &app.notes,
            &ndir,
            &app.vault,
        );
        let max_scroll = rendered.len().saturating_sub(1) as u16;
        app.preview_scroll = app.preview_scroll.min(max_scroll);
        let img_hits = take_image_hits();
        app.register_image_hits(img_hits, render_area, app.preview_scroll, 0);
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
            format!(" Editing {name} [modified] - Ctrl+S save, Ctrl+B block id, Ctrl+Z undo, Ctrl+Y redo, Esc exit")
        } else {
            format!(" Editing {name} - Ctrl+S save, Ctrl+B block id, Ctrl+Z undo, Ctrl+Y redo, Esc exit")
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
        let ndir = app
            .selected_note()
            .and_then(|n| n.path.parent().map(|p| p.to_path_buf()))
            .unwrap_or_else(|| app.vault.clone());
        let mut rendered = render_markdown(
            &expanded,
            main_area.width.saturating_sub(2) as usize,
            &app.notes,
            &ndir,
            &app.vault,
        );
        app.clickable_links.clear();
        app.clickable_tags.clear();
        app.clickable_tasks.clear();
        let max_scroll = rendered.len().saturating_sub(1) as u16;
        app.preview_scroll = app.preview_scroll.min(max_scroll);
        let img_hits = take_image_hits();
        app.register_image_hits(img_hits, main_area, app.preview_scroll, 0);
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
            app.render_preview_clicks(main_area, &content, 0);
        }
        if let Some(sarea) = split_area {
            let (stitle, scontent) = match app.split_idx.and_then(|i| app.notes.get(i)) {
                Some(n) => (format!(" {} [split{}] ", n.name, if app.pane_focus == 1 { " *" } else { "" }), n.content.clone()),
                None => (" Split ".to_string(), "No note pinned. Press | to pin current note.".to_string()),
            };
            let sexp = expand_embeds(&scontent, &app.notes, 0);
            let sdir = app
                .split_idx
                .and_then(|i| app.notes.get(i))
                .and_then(|n| n.path.parent().map(|p| p.to_path_buf()))
                .unwrap_or_else(|| app.vault.clone());
            let mut srendered = render_markdown(
                &sexp,
                sarea.width.saturating_sub(2) as usize,
                &app.notes,
                &sdir,
                &app.vault,
            );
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
            let img_hits = take_image_hits();
            app.register_image_hits(img_hits, sarea, app.split_scroll, 1);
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
           if app.focus == Focus::Preview { app.render_preview_clicks(sarea, &scontent, 1); }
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
        .map(|(ni, ln, snippet)| {
            let rel = app.notes.get(*ni).map(|n| n.rel.as_str()).unwrap_or("?");
            let mut label = if snippet.is_empty() {
                format!("{rel}:{ln}")
            } else {
                format!("{rel}:{ln} {snippet}")
            };
            if label.chars().count() > max {
                label = label.chars().take(max.saturating_sub(1)).collect::<String>() + "...";
            }
            ListItem::new(label)
        })
        .collect();
    let mentions = app
        .backlinks()
        .iter()
        .filter(|(_, _, s)| s.starts_with("≈ "))
        .count();
    let back_title = if mentions > 0 {
        format!(" Backlinks ({}, {}≈ mentions) ", backs.len(), mentions)
    } else {
        format!(" Backlinks ({}) ", backs.len())
    };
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

    if app.hints_open && app.editor.is_none() {
        let w = 32u16.min(body.width.saturating_sub(2));
        let h = 10u16.min(body.height.saturating_sub(2));
        let popup = Rect::new(
            body.right().saturating_sub(w + 1),
            body.bottom().saturating_sub(h + 1),
            w,
            h,
        );
        frame.render_widget(Clear, popup);
        let rows: Vec<(&str, &str)> = match app.focus {
            Focus::Notes => vec![
                ("j/k", "move"),
                ("Enter", "fold / open"),
                ("e", "edit"),
                ("n", "new note"),
                ("d", "calendar"),
                ("t", "tags"),
                ("?", "all keys"),
                ("H", "hide hints"),
            ],
            Focus::Preview => vec![
                ("j/k", "scroll"),
                ("Enter", "follow link"),
                ("e", "edit"),
                ("?", "all keys"),
                ("H", "hide hints"),
            ],
            Focus::Links => vec![
                ("j/k", "move"),
                ("Enter", "follow"),
                ("Esc/h", "back"),
                ("?", "all keys"),
                ("H", "hide hints"),
            ],
            Focus::Backlinks => vec![
                ("j/k", "move"),
                ("Enter", "jump"),
                ("Esc/h", "back"),
                ("?", "all keys"),
                ("H", "hide hints"),
            ],
        };
        let lines: Vec<Line> = rows
            .into_iter()
            .map(|(k, d)| {
                Line::from(vec![
                    Span::styled(format!(" {:<8}", k), Style::new().fg(Color::Cyan)),
                    Span::raw(d.to_string()),
                ])
            })
            .collect();
        let title = match app.focus {
            Focus::Notes => " Keys - Notes ",
            Focus::Preview => " Keys - Preview ",
            Focus::Links => " Keys - Links ",
            Focus::Backlinks => " Keys - Backlinks ",
        };
        frame.render_widget(
            Paragraph::new(lines).block(Block::bordered().title(title)),
            popup,
        );
    }

    if app.switcher_open {
        let area = frame.area();
        let w = area.width * 7 / 10;
        let h = area.height.saturating_sub(2).min(16);
        let popup = Rect::new(area.x + (area.width - w) / 2, area.y + 2, w, h);
        frame.render_widget(Clear, popup);

        let [input_area, results_area] =
            Layout::vertical([Constraint::Length(3), Constraint::Min(1)]).areas(popup);
        
        let title = if app.query.starts_with('>') {
            " Commands "
        } else if app.query.starts_with('#') {
            " Tags "
        } else if app.query.starts_with('@') {
            " Headings "
        } else {
            " Jump (notes | > commands | # tags | @ headings) "
        };
        frame.render_widget(
            Paragraph::new(format!("{}_", app.query))
                .block(Block::bordered().title(title)),
            input_area,
        );

        let items: Vec<ListItem> = app
            .matches
            .iter()
            .map(|m| match m {
                SwitcherItem::Note(i) => ListItem::new(app.notes[*i].rel.as_str()),
                SwitcherItem::Heading(i, _, h) => {
                    ListItem::new(format!("{}  # {}", app.notes[*i].rel, h))
                }
                SwitcherItem::Tag(t) => ListItem::new(format!("#{}", t)),
                SwitcherItem::Command(label, _) => ListItem::new(format!(">{}", label)),
            })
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
        } else if app.prompt_tag {
            " Rename tag (Enter = save, Esc = cancel) "
        } else {
            " New note name (Enter = create, Esc = cancel) "
        };
        frame.render_widget(
            Paragraph::new(format!("{}_", app.prompt_text))
                .block(Block::bordered().title(title)),
            popup,
        );
    }

    if app.calendar_open {
        use chrono::{Datelike, NaiveDate};
        let area = frame.area();
        let w = 30u16.min(area.width.saturating_sub(4));
        let h = 10u16.min(area.height.saturating_sub(4));
        let popup = Rect::new(
            area.x + (area.width.saturating_sub(w)) / 2,
            area.y + 2,
            w,
            h,
        );
        frame.render_widget(Clear, popup);
        let sel = app.calendar_sel;
        let today = chrono::Local::now().date_naive();
        let first = NaiveDate::from_ymd_opt(sel.year(), sel.month(), 1).unwrap();
        let (ny, nm) = if sel.month() == 2 {
            (sel.year() + 1, 1)
        } else {
            (sel.year(), sel.month() + 1)
        };
        let next = NaiveDate::from_ymd_opt(ny, nm, 1).unwrap();
        let days = (next - first).num_days() as u32;
        let lead = first.weekday().num_days_from_sunday() as usize;
        let mut rows: Vec<Line> = Vec::new();
        rows.push(Line::from(Span::styled(
            " Su Mo Tu We Th Fr Sa",
            Style::new().fg(Color::DarkGray),
        )));
        let mut week: Vec<Span> = Vec::new();
        for _ in 0..lead {
            week.push(Span::raw("   "));
        }
        for d in 1..=days {
            if week.len() == 7 {
                rows.push(Line::from(week.clone()));
                week.clear();
            }
            let date = NaiveDate::from_ymd_opt(sel.year(), sel.month(), d).unwrap();
            let mut style = Style::new();
            if date == today {
                style = style.fg(Color::Cyan);
            }
            if date == sel {
                style = style
                    .bg(Color::Cyan)
                    .fg(Color::Black)
                    .add_modifier(Modifier::BOLD);
            }
            week.push(Span::styled(format!("{:>2} ", d), style));
        }
        while week.len() < 7 {
            week.push(Span::raw("   "));
        }
        rows.push(Line::from(week));
        let title = format!(" {} - Enter = open ", sel.format("%B %Y"));
        frame.render_widget(
            Paragraph::new(rows).block(Block::bordered().title(title)),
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
        let pos: Vec<(f64, f64)> = if app.graph_global {
            graph_forces(&visible, &app.graph_adj, rx, ry)
        } else {
            graph_layout(&visible, rx, ry, r1)
        };
        let cols = area.width.saturating_sub(2).max(1) as f64;
        let rows = area.height.saturating_sub(2).max(1) as f64;
        let to_screen = |px: f64, py: f64| -> (u16, u16) {
            let fx = ((px + wd / 2.0) / wd * cols).max(0.0).min(cols- 1.0);
            let fy = ((hd / 2.0 - py) / hd * rows).max(0.0).min(rows - 1.0);
            (area.x + 1 + fx as u16, area.y + 1 + fy as u16)
        };

        let mut edges: Vec<(f64, f64, f64, f64)> = Vec::new();
        if app.graph_global {
            for i in 0..visible.len() {
                for &nb in &app.graph_adj[visible[i].0] {
                    if let Some(j) = visible.iter().position(|&(x, _)| x == nb) {
                        if j > i {
                            edges.push((pos[i].0, pos[i].1, pos[j].0, pos[j].1));
                        }
                    }
                }
            }
        } else {
            for (k, &(note_idx, ring)) in visible.iter().enumerate() {
                if ring == 0 {
                    continue;
                }
                let parent = visible
                    .iter()
                    .position(|&(p, r)| r + 1 == ring && app.graph_adj[p].contains(&note_idx));
                if let Some(p) = parent {
                    edges.push((pos[p].0, pos[p].1, pos[k].0, pos[k].1));
                }
            }
        }
        let labels: Vec<(f64, f64, String, Style)> = visible
            .iter()
            .enumerate()
            .map(|(k, &(note_idx, ring))| {
                let name: String = app.notes[note_idx].rel.chars().take(18).collect();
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
        app.graph_hit = labels
            .iter()
            .zip(visible.iter())
            .map(|((x, y, text, _), &(note_idx, _))| {
                let len = text.chars().count() as u16;
                let (sx, sy) = to_screen(*x, *y);
                (sx, sx.saturating_add(len), sy, note_idx)
            })
            .collect();

        let mode = if app.graph_global { "global " } else { "local" };    
        let title = format!(
            " Graph: ({mode}): {} ({} shown) - j/k move, Enter recenter, 1/2/3 depth, Esc close ",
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
            Line::from("  Ctrl+P          jump (notes, > commands, # tags, @ headings)"),
            Line::from("  /               search (tag:/path:/file:), Tab = replace field, Enter = replace all"),
            Line::from("  t               browse tags"),
            Line::from("  g               graph view"),
            Line::from("  G (in graph)    toggle whole-vault graph"),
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
            .map(|s| ListItem::new(s.as_str()))
            .collect();
        let list = List::new(items)
            .block(Block::bordered().title(" Link / Block... "))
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
    let cur = app.selected_note().map(|n| n.path.clone());
    if let Some(p) = cur {
        app.scroll_memo.insert(p.clone(), app.preview_scroll);
        app.cursor_memo.insert(p, app.cursor_row);
    }
}

