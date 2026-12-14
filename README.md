<p align="center">
    <img src="src/assets/logo.png" alt="shale logo" width="280">
</p>

<h1 align="center">Shale</h1>

<p align="center">
    A terminal notes app for Markdown vaults, written in Rust.<br>
    Wikilinks, backlinks, tags, tasks, tabs, split view, graphs, a rendered preview and a built-in editor, all from your keyboard.
</p>

![alt text](images/selected-note.png)

Shale reads a folder of `.md` files, the same layout Obsidian uses, so you can point it at an existing vault and start browsing. Your notes stay in plain markdown files on disk. There is no database and no lock-in.

## Contents

- [Features](#features)
- [Install](#install)
- [Usage](#usage)
- [Keys](#keys)
- [Config](#config)
- [Limitations](#limitations)
- [License](#license)

## Features

### Notes and links

- Wikilinks with backlinks, unresolved links you can create with Enter
- Heading and block anchors, frontmatter aliases, and resolution by vault-relative path
- `[text](note.md)` markdown links, rewritten when a note is renamed or moved
- Embeds: `![[note]]`, `![[note#Heading]]` and `![[note#^block]]`
- Backlinks with a context line, unlinked mentions and a mention count
- Back and forward history, and a global jump palette

### Preview

- Headings, bold, italic, inline code, lists and task checkboxes
- GFM tables rendered as bordered boxes that fit the pane
- Fenced code with language-aware highlighting
- Obsidian callouts with icons, aliases and colors
- Inline images with quadrant rendering, click to open the original (work in progress)
- Clickable links, tags, tasks and images
- Horizontal rules, dimmed frontmatter, and per note scroll and cursor memory

### Graph

- Local graph for the current note and a whole vault graph
- Force directed layout, click a node to recenter, mouse wheel changes depth

### Editing

- Built-in editor with live preview, `[[` autocomplete for notes, headings and block refs
- Undo and redo, `Ctrl+Enter` follows the link under the cursor, `Ctrl+B` inserts a block id
- Frontmatter properties panel with property creation
- Note and daily note templates from config

### Search

- Vault search with `tag:`, `path:` and `file:` filters, plus replace all
- Find in note, quick switcher and tag browser
- Unresolved links and orphan health view

### Files and vaults

- Collapsible folder tree, sort by name or modified date
- Rename updates links, move, duplicate, copy path, copy wiki link, reveal in explorer
- Delete to `.trash`, permanent delete from the trash view
- Daily notes with a calendar picker
- Multiple named vaults, live reload when files change on disk

### Interface

- Tabs and a split pane with its own cursor and scroll position
- Bookmarks, tasks pane, outline popup and a shortcut hints box
- Mouse support for clicks, wheel scrolling, tabs and middle click to close
- Status bar with word count, command palette, remappable keys

![Graph view](images/graph.png)

![Editor](images/editor.png)

## Install

Download the latest build for your OS from the [latest release](https://github.com/LowPolyPhosphorus/shale/releases/latest):

| System | File |
| --- | --- |
| Windows | `shale-windows.exe` |
| Linux | `shale-linux` |
| macOS (Apple Silicon) | `shale-macos` |

Run it through terminal, not double clicking:

```
.\shale-windows.exe --set-vault "C:\path\to\your\vault"
.\shale-windows.exe
```

On macOS and Linux mark the file as runnable first:

```
chmod +x shale-linux
./shale-linux --set-vault ~/path/to/your/vault
```

If you have Rust installed, you can also build it yourself:

```
cargo install --git https://github.com/LowPolyPhosphorus/shale
```

## Usage

```
shale "C:\path\to\your\vault"
```

Save a default vault once, then it runs with no arguments:

```
shale --set-vault "C:\path\to\your\vault"
shale
```

Rename and delete change real files, so try them on a copy first.

## Keys

| Key | Action |
| --- | --- |
| `j` `k` `Up` `Down` | Move in the focused list |
| `Tab` | Switch focus between panes |
| `Enter` | Follow a link |
| `Backspace` `h` | Back |
| `l` | Forward |
| `PgUp` `PgDn` | Scroll the preview |
| Mouse wheel | Scroll, or change graph depth |
| Click | Select a note, follow a link, open an image |
| `/` | Search all notes (`Tab` replace field, `Enter` replace all) |
| `:` | Command palette |
| `f` | Find in note |
| `t` | Browse tags |
| `g` | Graph view |
| `u` | Unresolved links and orphans |
| `p` | Frontmatter properties (`a` adds one) |
| `O` | Outline (headings of the current note) |
| `e` | Edit in the app (`Ctrl+S` save, `Esc` exit) |
| `E` | Edit in an external editor |
| `n` | New note |
| `d` | Daily note (calendar picker) |
| `[` `]` | Previous and next tab |
| `x` | Close the active tab |
| `\` | Toggle split pane |
| `|` | Pin the current note to the split pane |
| `b` `B` | Toggle bookmark, open bookmarks |
| `R` | Rename (updates links) |
| `m` | Move to another folder |
| `Y` | Duplicate note |
| `C` `v` | Copy path, copy wiki link |
| `W` | Show in the file explorer |
| `z` | Open a random note |
| `D` | Delete to `.trash` |
| `T` | Task list (`Space` toggles) |
| `o` | Recent notes |
| `s` | Toggle sort (name or modified) |
| `H` | Toggle shortcut hints |
| `G` | Switch vault |
| `r` | Reload the vault from disk |
| `?` | Full key list |
| `q` `Esc` | Quit |

## Config

Optional file at `%APPDATA%\shale\config.txt` (or `~/config/shale/config.txt`):

```
vault = C:\Users\you\Documents\notes
editor = code --wait
daily_template = C:\path\to\daily-template.md
note_template = C:\path\to\note-template.md
```

Keys can be remapped with `remap = a:b,c:d` in the same file.

## Limitations

Image rendering is experimental. Local images are drawn with quadrant blocks and downscaled to fit, clicking opens the original file, and remote image URLs are shown as text instead of being fetched. There is no Kitty or Sixel pixel protocol yet, so large images stay soft. Tables wider than the pane shrink their widest columns and wrap, which can look cramped on a narrow terminal. Search scans notes in memory instead of maintaining a full text index.

## License

[LICENSE](LICENSE)
