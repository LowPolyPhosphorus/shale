use crate::*;

pub(crate) fn row_in(area: Rect, x: u16, y: u16) -> Option<usize> {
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

pub(crate) fn fuzzy(query: &str, name: &str) -> bool {
    let lower = name.to_lowercase();
    let mut chars = lower.chars();
    query
        .to_lowercase()
        .chars()
        .all(|qc| chars.any(|c| c == qc))
}

pub(crate) fn find_close(chars: &[char], from: usize, marker: &[char]) -> Option<usize> {
    let n = marker.len();
    if chars.len() < n {
        return None;
    }
    (from..=chars.len() - n).find(|&j| chars[j..j + n] == *marker)
}

pub(crate) fn push_buf(spans: &mut Vec<Span<'static>>, buf: &mut String, base: Style) {
    if !buf.is_empty() {
        spans.push(Span::styled(std::mem::take(buf), base));
    }
}

pub(crate) fn inline_spans(text: &str, base: Style, notes: &[Note]) -> Vec<Span<'static>> {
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
                let inner = &s[2..s.len().saturating_sub(2)];
                let target = inner.split('|').next().unwrap_or(inner)
                    .split('#').next().unwrap_or(inner)
                    .trim();
                let link_style = if resolve_link(notes, target).is_some() {
                    base.fg(Color::Yellow)
                } else {
                    base.fg(Color::Red)
                };
                spans.push(Span::styled(s, link_style));
                i = end + 2;
                continue;
            }
        }

        // ![alt](path) / ![[image]] inline image placeholder
        if c == '!' && chars.get(i + 1) == Some(&'[') {
            if chars.get(i + 2) == Some(&'[') {
                if let Some(end) = find_close(&chars, i + 3, &[']', ']']) {
                    push_buf(&mut spans, &mut buf, base);
                    let inner: String = chars[i + 3..end].iter().collect();
                    let target = inner.split('|').next().unwrap_or(&inner).trim();
                    spans.push(Span::styled(format!("[image: {target}]"), base.fg(Color::Cyan)));
                    i = end + 2;
                    continue;
                }
            } else if let Some(close_br) = find_close(&chars, i + 2, &[']']) {
                if chars.get(close_br + 1) == Some(&'(') {
                    if let Some(close_par) = find_close(&chars, close_br + 2, &[')']) {
                        push_buf(&mut spans, &mut buf, base);
                        let alt: String = chars[i + 2..close_br].iter().collect();
                        let alt = alt.split('|').next().unwrap_or(&alt).trim();
                        let label = if alt.is_empty() {
                            "image".to_string()
                        } else {
                            format!("image: {alt}")
                        };
                        spans.push(Span::styled(format!("[{label}]"), base.fg(Color::Cyan)));
                        i = close_par + 1;
                        continue;
                    }
                }
            }
        }

        // [text](note.md)
        if c == '['
            && chars.get(i + 1) != Some(&'[')
            && !(i > 0 && chars[i - 1] == '!')
        {
            if let Some(close_br) = find_close(&chars, i + 1, &[']']) {
                if chars.get(close_br + 1) == Some(&'(') {
                    if let Some(close_par) = find_close(&chars, close_br + 2, &[')']) {
                        let target: String = chars[close_br + 2..close_par].iter().collect();
                        let t = target.split('#').next().unwrap_or(&target).trim();
                        let t = t.trim_end_matches(".md");
                        let is_url = t.starts_with("http://") || t.starts_with("https://");
                        let is_anchor = target.trim_start().starts_with('#');
                        let ext = t.rsplit('.').next().unwrap_or("").to_lowercase();
                        let is_file = matches!(
                            ext.as_str(),
                            "png" | "jpg" | "jpeg" | "gif" | "svg" | "webp" | "pdf" | "mp4"
                        );
                        if !is_file {
                            push_buf(&mut spans, &mut buf, base);
                            let label: String = chars[i + 1..close_br].iter().collect();
                            let style = if is_url || is_anchor {
                                base.fg(Color::Cyan)
                            } else if resolve_link(notes, t).is_some() {
                                base.fg(Color::Red)
                            } else {
                                base.fg(Color::Red)
                            };
                            spans.push(Span::styled(label, style));
                            i = close_par + 1;
                            continue;
                        }
                    }
                } 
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

pub(crate) fn expand_embeds(content: &str, notes: &[Note], depth: u8) -> String {
    if depth > 3 {
        return content.to_string();
    }
    let re = Regex::new(r"!\[\[([^\]]+)\]\]").unwrap();
    re.replace_all(content, |caps: &regex::Captures| {
        let raw = caps[1].trim();
        let (target, heading) = raw.split_once('#').unwrap_or((raw, ""));
        let Some(idx) = resolve_link(notes, target) else {
            return caps[0].to_string();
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

pub(crate) fn render_markdown(
    content: &str,
    width: usize,
    notes: &[Note],
    base: &Path,
    vault: &Path,
) -> Vec<Line<'static>> {
    let dim = Style::new().fg(Color::DarkGray);
    let mut lines: Vec<Line<'static>> = Vec::new();
    let mut in_code = false;
    let mut in_front = false;
    let mut code_lang = String::new();
    let mut callout_color: Option<Color> = None;
    let src: Vec<&str> = content.lines().collect();
    let mut skip_to = 0usize;
    IMAGE_HITS.with(|h| h.borrow_mut().clear());

    for (i, raw) in content.lines().enumerate() {
        if i < skip_to {
            continue;
        }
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
            code_lang = if in_code {
                raw.trim_start()
                    .trim_start_matches('`')
                    .split_whitespace()
                    .next()
                    .unwrap_or("")
                    .to_lowercase()
            } else {
                String::new()
            };
            lines.push(Line::styled(raw.to_string(), dim));
            continue;
        }
        if in_code {
            lines.push(Line::from(highlight_code(&code_lang, raw)));
            continue;
        }
        // GFM tables
        if raw.contains('|')
            && src
                .get(i + 1)
                .map_or(false, |l| is_table_separator(l))
        {
            let mut end = i + 2;
            while end < src.len() {
                let l = src[end];
                if l.trim().is_empty() || !l.contains('|') {
                    break;
                }
                end += 1;
            }
            let rows: Vec<&str> = src[i..end].to_vec();
            lines.extend(render_table(&rows, width));
            skip_to = end;
            continue;
        }

        let trimmed = raw.trim_start();
        let indent = &raw[..raw.len() - trimmed.len()];

        // Image blocks
        if let Some(spec) = image_spec(trimmed.trim()) {
            let (block, src) = render_image_lines(&spec, base, vault, width);
            let start = lines.len();
            let height = block.len();
            lines.extend(block);
            if let Some(p) = src {
                IMAGE_HITS.with(|h| h.borrow_mut().push((start, height, p)));
            }
            continue;
        }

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
            let bar = "│ ".repeat(depth);
            if let Some(inner) = rest.strip_prefix("[!") {
                if let Some(end) = inner.find(']') {
                    let kind = inner[..end].trim().to_lowercase();
                    let custom = inner[end + 1..]
                        .trim_start_matches('-')
                        .trim_start_matches('+')
                        .trim();
                    let (canonical, icon, color) = callout_info(&kind);
                    callout_color = Some(color);
                    let label = if custom.is_empty() {
                        canonical.to_string()
                    } else {
                        custom.to_string()
                    };
                    let style = Style::new().fg(color).add_modifier(Modifier::BOLD);
                    let mut spans = vec![Span::styled(bar, Style::new().fg(color))];
                    spans.push(Span::styled(format!("{icon} {label}"), style));
                    lines.push(Line::from(spans));
                    continue;
                }
            }
            if let Some(color) = callout_color {
                let mut spans = vec![Span::styled(bar, Style::new().fg(color))];
                spans.extend(inline_spans(rest, dim.add_modifier(Modifier::ITALIC), notes));
                lines.push(Line::from(spans));
            } else {
                let qstyle = dim.add_modifier(Modifier::ITALIC);
                let mut spans = vec![Span::styled(bar, dim)];
                spans.extend(inline_spans(rest, qstyle, notes));
                lines.push(Line::from(spans));
            }
            continue;
        }
        callout_color = None;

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
            spans.extend(inline_spans(text, body_style, notes));
            lines.push(Line::from(spans));
            continue;
        }
        
        // Bullet lists (-, *, +), nested by indentation
        if trimmed.starts_with("- ") || trimmed.starts_with("* ") || trimmed.starts_with("+ ") {
            let depth = indent.len() / 2;
            let bullet = if depth % 2 == 0 { "•" } else { "◦" };
            let mut spans = vec![Span::raw(format!("{indent}{bullet}"))];
            spans.extend(inline_spans(&trimmed[2..], Style::new(), notes));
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
            spans.extend(inline_spans(&trimmed[digits + 2..], Style::new(), notes));
            lines.push(Line::from(spans));
            continue;
        }

        // Normal text
        lines.push(Line::from(inline_spans(raw, Style::new(), notes)));
    }
    lines
}

pub(crate) fn heading_line(content: &str, wanted: &str) -> Option<usize> {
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

pub(crate) fn block_line(content: &str, wanted: &str) -> Option<usize> {
    let needle = wanted.trim().trim_start_matches('^').to_lowercase();
    if needle.is_empty() {
        return None;
    }
    for (ln, raw) in content.lines().enumerate() {
        let trimmed = raw.trim_end();
        if let Some(pos) = trimmed.rfind(" ^") {
            let id = trimmed[pos + 2..].trim().trim_start_matches('^');
            if id.to_lowercase() == needle {
                return Some(ln);
            }
        } else if let Some(id) = trimmed.strip_prefix('^') {
            let id = id.trim();
            if !id.is_empty() && id.to_lowercase() == needle {
                return Some(ln);
            }
        }
    }
    None
}

pub(crate) fn parse_block_ids(content: &str) -> Vec<String> {
    let mut out = Vec::new();
    for raw in content.lines() {
        let trimmed = raw.trim_end();
        let id = if let Some(pos) = trimmed.rfind(" ^") {
            Some(trimmed[pos + 2..].trim().trim_start_matches('^'))
        } else {
            trimmed.strip_prefix('^').map(str::trim)
        };
        if let Some(id) = id {
            let id = id.trim();
            if !id.is_empty() && !id.contains(char::is_whitespace) {
                out.push(id.to_string());
            }
        }
    }
    out.sort();
    out.dedup();
    out
}

pub(crate) fn resolve_link(notes: &[Note], target: &str) -> Option<usize> {
    let t = target.split('#').next().unwrap_or(target)
        .trim().trim_start_matches("./").replace('\\', "/").to_lowercase();
    let t = t.trim_end_matches(".md").to_string();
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

fn split_link_target(inner: &str) -> (&str, &str) {
    match inner.find(['#', '|']) {
        Some(i) => (&inner[..i], &inner[i..]),
        None => (inner, ""),
    }
}

pub(crate) fn normalize_link_target(target: &str) -> String {
    target
        .trim()
        .trim_start_matches("./")
        .replace('\\', "/")
        .to_lowercase()
}

pub(crate) fn rewrite_wiki_links(
    content: &str,
    mut replace: impl FnMut(&str) -> Option<String>,
) -> (String, usize) {
    let re = Regex::new(r"\[\[([^\]]+)\]\]").unwrap();
    let mut count = 0usize;
    let out = re
        .replace_all(content, |caps: &regex::Captures| {
            let inner = &caps[1];
            let (target, rest) = split_link_target(inner);
            let norm = normalize_link_target(target);
            if let Some(new_target) = replace(&norm) {
                count += 1;
                format!("[[{}{}]]", new_target, rest)
            } else {
                caps[0].to_string()
            }
        })
        .into_owned();
    let md = Regex::new(r"(!?\[[^\]]*\]\()([^)]+)(\))").unwrap();
    let out = md   
        .replace_all(&out, |caps: &regex::Captures| {
            let target = &caps[2];
            let (path, hash) = target.split_once('#').unwrap_or((target, ""));
            let norm = normalize_link_target(path)
                .trim_end_matches(".md")
                .to_string();
            if let Some(new_target) = replace(&norm) {
                count += 1;
                let mut link = format!("{}{}.md", &caps[1], new_target);
                if !hash.is_empty() {
                    link.push('#');
                    link.push_str(hash);
                }
                link.push_str(&caps[3]);
                link
            } else {
                caps[0].to_string()
            }
        })
        .into_owned();
    (out, count)
}

pub(crate) fn parse_links(content: &str) -> Vec<String> {
    let re = Regex::new(r"\[\[([^\]|]+)(?:[|][^\]]*)?\]\]").unwrap();
    let mut links: Vec<String> = re
        .captures_iter(content)
        .map(|c| c[1].trim().to_lowercase())
        .collect();
    let md = Regex::new(r"\[[^\]]*\]\(([^)]+)\)").unwrap();
    for caps in md.captures_iter(content) {
        let raw = caps[1].trim();
        let (path, hash) = raw.split_once('#').unwrap_or((raw, ""));
        let path = path.trim().trim_end_matches(".md");
        let ext = path.rsplit('.').next().unwrap_or("").to_lowercase();
        let is_file = matches!(
            ext.as_str(),
            "png" | "jpg" | "jpeg" | "gif" | "svg" | "webp" | "pdf" | "mp4"
        );
        if !path.is_empty() && !path.starts_with("http") && !is_file {
            let mut link = path.replace('\\', "/").to_lowercase();
            if !hash.is_empty() {
                link.push('#');
                link.push_str(hash.trim());
            }
            links.push(link);
        }
    }
    links
}

pub(crate) fn parse_aliases(content: &str) -> Vec<String> {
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

pub(crate) fn parse_tags(content: &str) -> Vec<String> {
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

pub(crate) fn rename_front_tag(content: &str, from: &str, to: &str) -> String {
    let Some(rest) = content.strip_prefix("---") else {
        return content.to_string();
    };
    let Some(end) = rest.find("\n---") else {
        return content.to_string();
    };
    let (front, tail) = rest.split_at(end);
    let mut out = String::from("---");
    let mut in_tags = false;
    for line in front.lines() {
        let t = line.trim();
        let mut new_line = line.to_string();
        if let Some(raw) = t.strip_prefix("tags:") {
            in_tags = true;
            if raw.contains('[') && raw.contains(']') {
                if let (Some(a), Some(b)) = (t.find('['), t.rfind(']')) {
                    let items: Vec<String> = t[a + 1..b]
                        .split(',')
                        .map(|x| {
                            let v = x.trim().trim_matches(|c| c == '"' || c == '\'');
                            if v.eq_ignore_ascii_case(from) {
                                to.to_string()
                            } else {
                                x.trim().to_string()
                            }
                        })
                        .collect();
                    new_line = format!("tags: [{}]", items.join(", "));
                }
            } else if raw
                .trim()
                .trim_matches(|c| c == '"' || c == '\'')
                .eq_ignore_ascii_case(from)
            {
                new_line = format!("tags: {}", to);
            }
        } else if in_tags && t.starts_with("- ") {
            let v = t.trim_start_matches("- ").trim();
            if v.trim_matches(|c| c == '"' || c == '\'').eq_ignore_ascii_case(from) {
                new_line = format!("- {}", to);
            }
        } else if !t.is_empty() {
            in_tags = false;
        }
        out.push('\n');
        out.push_str(&new_line);
    }
    out.push_str(tail);
    out
}

pub(crate) fn graph_layout(visible: &[(usize, u8)], rx: f64, ry: f64, r1: f64) -> Vec<(f64, f64)> {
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

pub(crate) fn graph_forces(
    visible: &[(usize, u8)],
    adj: &[Vec<usize>],
    rx: f64,
    ry: f64,
) -> Vec<(f64, f64)> {
    let n = visible.len();
    let mut pos: Vec<(f64, f64)> = (0..n)
        .map(|i| {
            let a = std::f64::consts::TAU * i as f64 / n.max(1) as f64;
            (a.cos() * rx * 0.4, a.sin() * ry * 0.4)
        })
        .collect();
    if n < 2 {
        return pos;
    }
    let pinned = visible.iter().position(|&(_, r)| r == 0);
    if let Some(p) = pinned {
        pos[p] = (0.0, 0.0);
    }
    let mut index = std::collections::HashMap::new();
    for (k, &(note, _)) in visible.iter().enumerate() {
        index.insert(note, k);
    }
    let k = ((rx * ry) / n as f64).sqrt() * 0.55;
    let steps = 120;
    for step in 0..steps {
        let mut disp = vec![(0.0f64, 0.0f64); n];
        for i in 0..n {
            for j in (i + 1)..n {
                let dx = pos[i].0 - pos[j].0;
                let dy = pos[i].1 - pos[j].1;
                let d2 = (dx * dx + dy * dy).max(4.0);
                let d = d2.sqrt();
                let f = k * k / d2 * 2.5;
                let (ux, uy) = (dx / d, dy / d);
                disp[i].0 += ux * f;
                disp[i].1 += ux * f;
                disp[j].0 += uy * f;
                disp[j].1 += uy * f;
            }
        }
        for i in 0..n {
            for &nb in &adj[visible[i].0] {
                if let Some(&j) = index.get(&nb) {
                    if j <= i {
                        continue;
                    }
                    let dx = pos[i].0 - pos[j].0;
                    let dy = pos[j].1 - pos[i].1;
                    let d = (dx * dx + dy * dy).sqrt().max(4.0);
                    let f = d / (k * 2.0);
                    let (ux, uy) = (dx / d, dy / d);
                    disp[i].0 += ux * f;
                    disp[i].1 += uy * f;
                    disp[j].0 += ux * f;
                    disp[j].1 += uy * f; 
                }
            }
        }
        let cool = 1.0 - step as f64 / steps as f64;
        for i in 0..n {
            if Some(i) == pinned {
                continue;
            }
            let (dx, dy) = disp[i];
            let d = (dx * dx + dy * dy).sqrt().max(0.001);
            let f = d.min(k * 2.0) * (0.3 + 0.7 * cool);
            pos[i].0 = (pos[i].0 + dx / d * f).clamp(-rx, rx);
            pos[i].1 = (pos[i].1 + dy / d * f).clamp(-ry, ry);
        }
    }
    pos
}

pub(crate) fn parse_headings(content: &str) -> Vec<String> {
    let mut out = Vec::new();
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
        if (1..=6).contains(&level) && trimmed.chars().nth(level) == Some(' ') {
            out.push(trimmed[level + 1..].trim().to_string());
        }
    }
    out
}

#[allow(dead_code)]
pub(crate) fn ac_query(ta: &TextArea) -> Option<String> {
    let(row, col) = ta.cursor();
    let line = ta.lines().get(row)?;
    let before: String = line.chars().take(col).collect();
    let pos = before.rfind("[[")?;
    let after = &before[pos + 2..];
    if after.contains(|c| c == ']' || c == '|') {
        return None;
    }
    Some(after.to_string())
}

pub(crate) fn parse_task(trimmed: &str) -> Option<(bool, &str)> {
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

pub(crate) fn link_original(content: &str, lower: &str) -> Option<String> {
    let re = Regex::new(r"\[\[([^\]|]+)(?:[|][^\]]*)?\]\]").unwrap();
    let found = re
        .captures_iter(content)
        .map(|c| c[1].trim().to_string())
        .find(|s| s.to_lowercase() == lower);
    found
}

pub(crate) fn vault_stamp(vault: &Path) -> (usize, u128) {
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

pub(crate) fn known_vaults(current: &Path) -> Vec<PathBuf> {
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

#[derive(Clone, Copy, PartialEq)]
enum TableAlign {
    Left,
    Right,
    Center,
}

fn split_table_row(line: &str) -> Vec<String> {
    let t = line.trim();
    let t = t.strip_prefix('|').unwrap_or(t);
    let t = t.strip_suffix('|').unwrap_or(t);
    t.split('|').map(|c| c.trim().to_string()).collect()
}

fn is_table_separator(line: &str) -> bool {
    let t = line.trim();
    if !t.contains('|') {
        return false;
    }
    let cells = split_table_row(t);
    !cells.is_empty()
        && cells.iter().all(|c| {
            let c = c.trim();
            !c.is_empty()
                && c.chars().all(|ch| ch == '-' || ch == ':')
                && c.chars().any(|ch| ch == '-')
        })
}

fn wrap_table_cell(text: &str, w: usize) -> Vec<String> {
    let w = w.max(1);
    let mut out: Vec<String> = Vec::new();
    let mut line = String::new();
    for word in text.split_whitespace() {
        let wl = word.chars().count();
        if wl > w {
            if !line.is_empty() {
                out.push(std::mem::take(&mut line));
            }
            let mut chunk = String::new();
            for ch in word.chars() {
                chunk.push(ch);
                if chunk.chars().count() == w {
                    out.push(std::mem::take(&mut chunk));
                }
            }
            line = chunk;
        } else if line.is_empty() {
            line = word.to_string();
        } else if line.chars().count() + 1 + wl <= w {
            line.push(' ');
            line.push_str(word);
        } else {
            out.push(std::mem::take(&mut line));
            line = word.to_string();
        }
    }
    if !line.is_empty() {
        out.push(line);
    }
    if out.is_empty() {
        out.push(String::new());
    }
    out
}

fn render_table(rows: &[&str], width: usize) -> Vec<Line<'static>> {
    if rows.len() < 2 {
        return Vec::new();
    }
    let header = split_table_row(rows[0]);
    let aligns: Vec<TableAlign> = split_table_row(rows[1])
        .iter()
        .map(|c| {
            let l = c.starts_with(':');
            let r = c.ends_with(':');
            match (l, r) {
                (true, true) => TableAlign::Center,
                (false, true) => TableAlign::Right,
                _ => TableAlign::Left,
            }
        })
        .collect();
    let body: Vec<Vec<String>> = rows[2..].iter().map(|r| split_table_row(r)).collect();
    let ncols = header
        .len()
        .max(aligns.len())
        .max(body.iter().map(|r| r.len()).max().unwrap_or(0));
    if ncols == 0 {
        return Vec::new();
    }
    let mut widths = vec![3usize; ncols];
    for (c, cell) in header.iter().enumerate().take(ncols) {
        widths[c] = widths[c].max(cell.chars().count());
    }
    for row in &body {
        for c in 0..ncols {
            if let Some(cell) = row.get(c) {
                widths[c] = widths[c].max(cell.chars().count());
            }
        }
    }
    let max_total = width.saturating_sub(3 * ncols + 1).max(ncols);
    while widths.iter().sum::<usize>() > max_total {
        let mut idx = 0;
        for c in 1..ncols {
            if widths[c] > widths[idx] {
                idx = c;
            }
        }
        if widths[idx] <= 1 {
            break;
        }
        widths[idx] -= 1;
    }

    let border = Style::new().fg(Color::DarkGray);
    let mut out: Vec<Line<'static>> = Vec::new();

    let rule = |left: char, mid: char, right: char| -> Line<'static> {
        let mut s = String::new();
        s.push(left);
        for c in 0..ncols {
            s.push_str(&"─".repeat(widths[c] + 2));
            if c + 1 < ncols {
                s.push(mid);
            }
        }
        s.push(right);
        Line::styled(s, border)
    };
    out.push(rule('┌', '┬', '┐'));

    let push_row = |out: &mut Vec<Line<'static>>, cells: &[String], bold: bool| {
        let wrapped: Vec<Vec<String>> = (0..ncols)
            .map(|c| {
                wrap_table_cell(
                    cells.get(c).map(|s| s.as_str()).unwrap_or(""),
                    widths[c],
                )
            })
            .collect();
        let height = wrapped.iter().map(|w| w.len()).max().unwrap_or(1);
        for r in 0..height {
            let mut spans: Vec<Span<'static>> = vec![Span::styled("│", border)];
            for c in 0..ncols {
                let txt = wrapped[c].get(r).cloned().unwrap_or_default();
                let txt_len = txt.chars().count();
                let pad = widths[c].saturating_sub(txt_len);
                let (lp, rp) = match aligns.get(c).copied().unwrap_or(TableAlign::Left) {
                    TableAlign::Left => (0, pad),
                    TableAlign::Right => (pad, 0),
                    TableAlign::Center => (pad / 2, pad - pad / 2),
                };
                let cell = format!(" {}{}{} ", " ".repeat(lp), txt, " ".repeat(rp));
                let style = if bold {
                    Style::new().fg(Color::Cyan).add_modifier(Modifier::BOLD)
                } else {
                    Style::new()
                };
                spans.push(Span::styled(cell, style));
                spans.push(Span::styled("│", border));
            }
            out.push(Line::from(spans));
        }
    };

    push_row(&mut out, &header, true);
    out.push(rule('├', '┼', '┤'));
    for row in &body {
        push_row(&mut out, row, false);
    }
    out.push(rule('└', '┴', '┘'));
    out
}

fn callout_info(kind: &str) -> (&'static str, &'static str, Color) {
    let canonical = match kind {
        "abstract" | "summary" | "tldr" => "Abstract",
        "info" => "Info",
        "todo" => "Todo",
        "tip" | "hint" | "important" => "Tip",
        "success" | "check" | "done" => "Success",
        "question" | "help" | "faq" => "Question",
        "warning" | "caution" | "attention" => "Warning",
        "failure" | "fail" | "missing" => "Failure",
        "danger" | "error" => "Danger",
        "bug" => "Bug",
        "example" => "Example",
        "quote" | "cite" => "Quote",
        _ => "Note",
    };
    let icon = match canonical {
        "Abstract" => "≡",
        "Info" => "ℹ",
        "Todo" => "☐",
        "Tip" => "✦",
        "Success" => "✔",
        "Question" => "?",
        "Warning" => "△",
        "Failure" => "✖",
        "Danger" => "✖",
        "Bug" => "✸",
        "Example" => "❯",
        "Quote" => "❝",
        _ => "ℹ",
    };
    let color = match canonical {
        "Tip" | "Success" => Color::Green,
        "Warning" | "Question" | "Todo" => Color::Yellow,
        "Failure" | "Danger" | "Bug" => Color::Red,
        "Abstract" | "Example" | "Quote" => Color::Magenta,
        "Info" => Color::Blue,
        _ => Color::Cyan,
    };
    (canonical, icon, color)
}

fn code_keywords(lang: &str) -> &'static [&'static str] {
    match lang {
        "rust" | "rs" => &[
            "fn", "let", "mut", "pub", "use", "mod", "struct", "enum", "impl", "trait", "match",
            "if", "else", "for", "while", "loop", "return", "self", "Self", "crate", "super",
            "where", "as", "in", "const", "static", "ref", "move", "async", "await", "dyn",
            "unsafe", "type", "break", "continue", "true", "false", "None", "Some", "Ok", "Err",
        ],
        "toml" => &["true", "false"],
        "json" => &["true", "false", "null"],
        "bash" | "sh" | "shell" | "zsh" => &[
            "if", "then", "else", "elif", "fi", "for", "in", "do", "done", "while", "until",
            "case", "esac", "function", "select", "time", "export", "local", "readonly",
            "return", "exit", "source", "alias", "echo", "printf", "cd", "set", "unset",
        ],
        "javascript" | "js" | "typescript" | "ts" | "jsx" | "tsx" => &[
            "const", "let", "var", "function", "return", "if", "else", "for", "while", "class",
            "new", "import", "export", "from", "default", "async", "await", "try", "catch",
            "finally", "throw", "typeof", "instanceof", "null", "undefined", "true", "false",
            "this", "switch", "case", "break", "continue", "extends", "implements", "interface",
            "type", "enum", "public", "private", "protected", "readonly", "static",
        ],
        "python" | "py" => &[
            "def", "class", "return", "if", "elif", "else", "for", "while", "import", "from",
            "as", "try", "except", "finally", "with", "lambda", "yield", "pass", "break",
            "continue", "and", "or", "not", "in", "is", "None", "True", "False", "self",
            "global", "nonlocal", "raise", "assert", "del", "async", "await",
        ],
        "go" => &[
            "func", "package", "import", "var", "const", "type", "struct", "interface", "map",
            "chan", "go", "defer", "return", "if", "else", "for", "range", "switch", "case",
            "break", "continue", "nil", "true", "false", "select", "fallthrough",
        ],
        "yaml" | "yml" => &["true", "false", "null", "yes", "no", "on", "off"],
        "c" | "cpp" | "h" | "hpp" => &[
            "int", "char", "float", "double", "void", "struct", "union", "enum", "typedef",
            "return", "if", "else", "for", "while", "switch", "case", "break", "continue",
            "goto", "sizeof", "const", "static", "extern", "unsigned", "signed", "long",
            "short", "true", "false", "NULL", "class", "public", "private", "protected",
            "namespace", "template", "new", "delete", "using", "virtual",
        ],
        _ => &[],
    }
}

fn code_comment_marker(lang: &str) -> Option<&'static str> {
    match lang {
        "python" | "py" | "bash" | "sh" | "shell" | "zsh" | "yaml" | "yml" | "toml" => Some("#"),
        "rust" | "rs" | "javascript" | "js" | "typescript" | "ts" | "jsx" | "tsx" | "go" | "c"
        | "cpp" | "h" | "hpp" | "java" => Some("//"),
        _ => None,
    }
}

fn highlight_code(lang: &str, line: &str) -> Vec<Span<'static>> {
    let lang = lang.to_lowercase();
    let keywords = code_keywords(&lang);
    let marker = code_comment_marker(&lang);
    let chars: Vec<char> = line.chars().collect();
    let mut spans: Vec<Span<'static>> = Vec::new();
    let mut buf = String::new();
    let mut i = 0usize;

    let plain = Style::new();
    let kw = Style::new().fg(Color::Magenta).add_modifier(Modifier::BOLD);
    let string_style = Style::new().fg(Color::Green);
    let num_style = Style::new().fg(Color::Yellow);
    let com_style = Style::new().fg(Color::DarkGray).add_modifier(Modifier::ITALIC);
    let key_style = Style::new().fg(Color::Cyan);
    let key_lang = matches!(lang.as_str(), "toml" | "yaml" | "yml" | "json");

    while i < chars.len() {
        let c = chars[i];

        if let Some(m) = marker {
            let mc: Vec<char> = m.chars().collect();
            if c == mc[0] && chars.len() >= i + mc.len() && chars[i..i + mc.len()] == mc[..] {
                push_buf(&mut spans, &mut buf, plain);
                let rest: String = chars[i..].iter().collect();
                spans.push(Span::styled(rest, com_style));
                return spans;
            }
        }

        if c == '"' || c == '\'' || c == '`' {
            push_buf(&mut spans, &mut buf, plain);
            let mut j = i + 1;
            let mut s = String::new();
            s.push(c);
            while j < chars.len() {
                let ch = chars[j];
                s.push(ch);
                if ch == '\\' && j + 1 < chars.len() {
                    s.push(chars[j + 1]);
                    j += 2;
                    continue;
                }
                j += 1;
                if ch == c {
                    break;
                }
            }
            spans.push(Span::styled(s, string_style));
            i = j;
            continue;
        }

        if c.is_ascii_digit() {
            push_buf(&mut spans, &mut buf, plain);
            let mut j = i;
            let mut s = String::new();
            while j < chars.len()
                && (chars[j].is_ascii_alphanumeric() || chars[j] == '_' || chars[j] == '.')
            {
                s.push(chars[j]);
                j += 1;
            }
            spans.push(Span::styled(s, num_style));
            i = j;
            continue;
        }

        if c.is_alphanumeric() || c == '_' {
            let mut j = i;
            let mut word = String::new();
            while j < chars.len() && (chars[j].is_alphanumeric() || chars[j] == '_') {
                word.push(chars[j]);
                j += 1;
            }
            let is_kw = keywords.contains(&word.as_str());
            let is_key = key_lang && j < chars.len() && chars[j] == ':';
            if is_kw || is_key {
                push_buf(&mut spans, &mut buf, plain);
                spans.push(Span::styled(word, if is_kw { kw } else { key_style }));
            } else {
                buf.push_str(&word);
            }
            i = j;
            continue;
        }

        buf.push(c);
        i += 1;
    }
    push_buf(&mut spans, &mut buf, plain);
    spans
}

fn image_spec(line: &str) -> Option<(String, String, Option<usize>)> {
    if let Some(rest) = line.strip_prefix("![[") {
        if let Some(inner) = rest.strip_suffix("]]") {
            let (name, w) = match inner.split_once('|') {
                Some((n, w)) => (n, Some(w)),
                None => (inner, None),
            };
            let name = name.split('#').next().unwrap_or(name).trim();
            if name.is_empty() {
                return None;
            }
            let w = w.and_then(|s| s.trim().parse::<usize>().ok());
            let alt = Path::new(name)
                .file_stem()
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_else(|| name.to_string());
            return Some((name.to_string(), alt, w));
        }
    }
    if let Some(rest) = line.strip_prefix("![") {
        if let Some(mid) = rest.find("](") {
            if rest.ends_with(')') {
                let alt_raw = &rest[..mid];
                let target = rest[mid + 2..rest.len() - 1].trim();
                if target.is_empty() {
                    return None;
                }
                let (alt, w) = match alt_raw.split_once('|') {
                    Some((a, w)) => (a, Some(w)),
                    None => (alt_raw, None),
                };
                let w = w.and_then(|s| s.trim().parse::<usize>().ok());
                return Some((target.to_string(), alt.to_string(), w));
            }
        }
    }
    None
}

fn resolve_image_path(base: &Path, vault: &Path, target: &str) -> Option<PathBuf> {
    let t = target.trim().trim_start_matches("./");
    let p = Path::new(t);
    if p.is_absolute() {
        return if p.is_file() {
            Some(p.to_path_buf())
        } else {
            None
        };
    }
    for root in [base, vault] {
        let cand = root.join(p);
        if cand.is_file() {
            return Some(cand);
        }
    }
    let name = p.file_name()?;
    for e in WalkDir::new(vault)
        .max_depth(6)
        .into_iter()
        .filter_map(|e| e.ok())
    {
        if e.file_type().is_file() && e.file_name() == name {
            return Some(e.path().to_path_buf());
        }
    }
    None
}

fn image_cache() -> &'static std::sync::Mutex<
    std::collections::HashMap<(PathBuf, usize, usize), Vec<Line<'static>>>,
> {
    static CACHE: std::sync::OnceLock<
        std::sync::Mutex<
            std::collections::HashMap<(PathBuf, usize, usize), Vec<Line<'static>>>,
        >,
    > = std::sync::OnceLock::new();
    CACHE.get_or_init(|| std::sync::Mutex::new(std::collections::HashMap::new()))
}

const QUADRANTS: [char; 16] = [
    ' ', '▘', '▝', '▀', '▖', '▌', '▞', '▛', '▗', '▚', '▐', '▜', '▄', '▙', '▟', '█',
];

thread_local! {
    static IMAGE_HITS: std::cell::RefCell<Vec<(usize, usize, PathBuf)>> =
        const { std::cell::RefCell::new(Vec::new()) };
}

pub(crate) fn take_image_hits() -> Vec<(usize, usize, PathBuf)> {
    IMAGE_HITS.with(|h| std::mem::take(&mut *h.borrow_mut()))
}

fn color_dist(a: (u8, u8, u8), b: (u8, u8, u8)) -> u32 {
    let dr = a.0 as i32 - b.0 as i32;
    let dg = a.1 as i32 - b.1 as i32;
    let db = a.2 as i32 - b.2 as i32;
    (dr * dr + dg * dg + db * db) as u32
}

fn build_image_lines(
    path: &Path,
    width: usize,
    max_rows: usize,
) -> Option<Vec<Line<'static>>> {
    let img = image::open(path).ok()?;
    let iw = img.width().max(1) as usize;
    let ih = img.height().max(1) as usize;
    let width = width.max(1);

    let mut cols = width.min((iw + 1) / 2).max(1);
    let mut rows = ((cols as f64) * (ih as f64) / (2.0 * iw as f64)).round().max(1.0) as usize;
    if rows > max_rows {
        rows = max_rows.max(1);
        cols = ((2.0 * rows as f64) * (iw as f64) / (ih as f64)).round().max(4.0) as usize;
        cols = cols.min(width);
        rows = ((cols as f64) * (ih as f64) / (2.0 * iw as f64)).round().max(1.0) as usize;
        rows = rows.min(max_rows);
    }

    let rgba = img.to_rgba8();
    let small = image::imageops::resize(
        &rgba,
        (cols * 2) as u32,
        (rows * 2) as u32,
        image::imageops::FilterType::Lanczos3,
    );
    let left = width.saturating_sub(cols) / 2;
    let blend = |p: &image::Rgba<u8>| -> (u8, u8, u8) {
        let a = p[3] as u32;
        let f = |c: u8| ((c as u32 * a + 18 * (255 - a)) / 255) as u8;
        (f(p[0]), f(p[1]), f(p[2]))
    };

    let mut out: Vec<Line<'static>> = Vec::with_capacity(rows);
    for y in 0..rows {
        let mut spans: Vec<Span<'static>> = Vec::new();
        if left > 0 {
            spans.push(Span::raw(" ".repeat(left)));
        }
        let mut run = String::new();
        let mut cur: Option<(char, (u8, u8, u8), (u8, u8, u8))> = None;
        for x in 0..cols {
            let mut px = [(0u8, 0u8, 0u8); 4];
            px[0] = blend(small.get_pixel((x * 2) as u32, (y * 2) as u32));
            px[1] = blend(small.get_pixel((x * 2 + 1) as u32, (y * 2) as u32));
            px[2] = blend(small.get_pixel((x * 2) as u32, (y * 2 + 1) as u32));
            px[3] = blend(small.get_pixel((x * 2 + 1) as u32, (y * 2 + 1) as u32));

            let mut best = (u32::MAX, px[0], px[0]);
            for i in 0..4 {
                for j in (i + 1)..4 {
                    let (a, b) = (px[i], px[j]);
                    let err = (0..4)
                        .map(|k| color_dist(px[k], a).min(color_dist(px[k], b)))
                        .sum::<u32>();
                    if err < best.0 {
                        best = (err, a, b);
                    }
                }
            }
            let (_, fg, bg) = best;
            let mut mask = 0usize;
            for (k, p) in px.iter().enumerate() {
                if color_dist(*p, fg) <= color_dist(*p, bg) {
                    mask |= 1 << k;
                }
            }
            let ch = QUADRANTS[mask.min(15)];
            if cur != Some((ch, fg, bg)) {
                if let Some((_, f, b)) = cur {
                    spans.push(Span::styled(
                        std::mem::take(&mut run),
                        Style::new()
                            .fg(Color::Rgb(f.0, f.1, f.2))
                            .bg(Color::Rgb(b.0, b.1, b.2)),
                    ));
                }
                cur = Some((ch, fg, bg));
            }
            run.push(ch);
        }
        if let Some((_, f, b)) = cur {
            spans.push(Span::styled(
                run,
                Style::new()
                    .fg(Color::Rgb(f.0, f.1, f.2))
                    .bg(Color::Rgb(b.0, b.1, b.2)),
            ));
        }
        out.push(Line::from(spans));
    }
    Some(out)
}

fn render_image_lines(
    spec: &(String, String, Option<usize>),
    base: &Path,
    vault: &Path,
    width: usize,
) -> (Vec<Line<'static>>, Option<PathBuf>) {
    let (target, alt, req) = spec;
    let width = width.max(8);
    if target.starts_with("http://") || target.starts_with("https://") {
        let label = if alt.is_empty() {
            target.as_str()
        } else {
            alt.as_str()
        };
        return (
            vec![Line::styled(
                format!("[image] {label} - {target}"),
                Style::new().fg(Color::Cyan),
            )],
            None,
        );
    }
    let Some(path) = resolve_image_path(base, vault, target) else {
        return (
            vec![Line::styled(
                format!("[image] missing: {target}"),
                Style::new().fg(Color::Red),
            )],
            None,
        );
    };
    let target_w = req.unwrap_or(width).clamp(8, width);
    let max_rows = (width / 3).clamp(6, 24);
    let key = (path.clone(), target_w, max_rows);
    let cache = image_cache();
    if let Ok(map) = cache.lock() {
        if let Some(v) = map.get(&key) {
            return (v.clone(), Some(path.clone()));
        }
    }
    let Some(lines) = build_image_lines(&path, target_w, max_rows) else {
        return (
            vec![Line::styled(
                format!("[image] can't decode: {target}"),
                Style::new().fg(Color::Red),
            )],
            None,
        );
    };
    if let Ok(mut map) = cache.lock() {
        if map.len() > 64 {
            map.clear();
        }
        map.insert(key, lines.clone());
    }
    (lines, Some(path))
}

#[cfg(test)]
mod render_tests {
    use super::*;

    fn n(content: &str) -> Note {
        Note {
            name: "n".into(),
            path: PathBuf::from("n.md"),
            content: content.into(),
            links: vec![],
            modified: std::time::SystemTime::UNIX_EPOCH,
            rel: "n.md".into(),
        }
    }

    #[test]
    fn renders_table_code_callout() {
        let md = "| A | B |\n|---|---|\n| 1 | 2 |\n\n```rust\nlet x = 1; // hi\n```\n\n> [!tip] Hello\n> body\n";
        let notes = vec![n(md)];
        let lines = render_markdown(md, 60, &notes, Path::new("."), Path::new("."));
        let text: Vec<String> = lines
            .iter()
            .map(|l| l.spans.iter().map(|s| s.content.to_string()).collect())
            .collect();
        for t in &text {
            println!("{t}");
        }
        assert!(text.iter().any(|t| t.contains("┌")));
        assert!(text.iter().any(|t| t.contains("✦ Hello")));
        assert!(text.iter().any(|t| t.contains("let x = 1;")));
    }

    #[test]
    fn renders_image() {
        let path = std::env::temp_dir().join("shale_test_img.png");
        let mut img = image::RgbImage::new(8, 8);
        for (x, y, p) in img.enumerate_pixels_mut() {
            *p = image::Rgb([(x * 30) as u8, (y * 30) as u8, 120]);
        }
        img.save(&path).unwrap();
        let md = format!("![[{}|20]]", path.display());
        let notes = vec![n(&md)];
        let lines = render_markdown(&md, 40, &notes, Path::new("."), Path::new("."));
        assert!(!lines.is_empty());
        assert!(lines.iter().all(|l| !l.spans.is_empty()));
    }
}
