<p align="center">
    <img src="src/assets/logo.png" alt="shale logo" width="280">
</p>

<h1 align="center">Shale</h1>

<p align="center">
    A terminal notes app for Markdown vaults, written in Rust.<br>
    Wikilinks, backlinks, tags, tasks, tabs, split view, graphs, tags, tasks and an built-in editor, all from your keyboard.
</p>

![alt text](images/selected-note.png)

Shale reads a folder of `.md` files, the same layout Obsidian uses, so you can point it an existing vault and start browsing. Your notes stay in plain markdown files on disk. There is no database and no lock-in.

## Contents

- [Feature](#features)
- [Install](#install)
- [Usage](#usage)
- [Keybindings](#keybindings)
- [Configuration](#how-it-works)
- [Limitations](#limitations)
- [Project layout](#project-layout)
- [Contributing](#contributing)
- [License](#license)

## Features

- Wikilinks with backlinks, and `(missing)` links you can create with Enter
- Wikilinks to headings (`[[Note#Heading]]`) and resolution by vault-relative path
- Back and forward history
- Graph view of a note and its neighbours
- Quick switcher, vault-wide search and replace, and a tag browser (tags from inline text and YAML frontmatter)
- Collapsible folder tree, folder paths in the note list, backlinks and recent notes
- Built-in editor with `[[` link autocomplete and live preview while editing
- Editable frontmatter properties panel, with property creation
- Outline popup to jump to headings
- Unresolved links and orphans pane
- Embeds rendered in the preview
- Task list with checkboxes you can toggle
- Rename (updates links), delete to `.trash` with permanent delete from the trash popup, daily notes
- Multiple named vaults with a vault selector
- Remappable keybindings from the config file
- Sort by name or modified date, word count in the status bar
- Live reload when files change on disk
- Tabs: `[` / `]` switch tabs, `x` closes active tab (restored on launch).
- Split pane: `\` toggles split, `|` pins current note to split, `Tab` switches pane focus
- Bookmarks: `b` toggle bookmark, `B` open bookmarks list (saved in config).
- Search/palette: `:` command palette, `f` find in note, `/` search supports `tag:`, `path:`, `file:`.
- Editor: `Ctrl+Z` / `Ctrl+Y` undo/redo, `Ctrl+Enter` follows `[[link]]` under cursor.
- Note actions: `m` move, `Y` duplicate, `C` copy path, `v` copy wiki link, `W` show in file explorer, `z` random note.
- Preview: `Home` / `End` jump top/bottom, backlink count in title, clickable task checkboxes, callouts render.
- Links/embeds: unresolved `[[links]]` create on follow; supports `![[note#Heading]]` and `![[note#^block]]` embeds.
- Templates (config): `note_template = C:\path\to\note.md` uses `{{date}} {{time}} {{title}}`; `daily_template` uses `{date} {time} {title}`.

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

save a default vault once, then it runs with no arguments:

```
shale --set-vault "C:\path\to\your\vault"
shale
```

Rename and delete change real files, so try them on a copy first

## Why

I wanted my notes from Obsidian to stay in plain markdown and I made shale to open existing vaults as is.
It runs in any terminal, starts instantly, and gives you links, backlinks, graphs, and a search without a heavy app.

## Keys

| Key | Action |
| --- | --- |
| `j` `k` `↑` `↓` | Move in the focused list |
| `Tab` | Switch Notes and Links focus |
| `Enter` | Follow a link |
| `Backspace` `h` | Back |
| `l` | Forward |
| `PgUp` `PgDn` | Scroll the preview (or mouse wheel) |
| Click | Select a note or follow a link |
| `Ctrl+D` `Ctrl+U` | Half-page down, up |
| `Ctrl+B` `Ctrl+O` | Hide or show the notes list, links pane |
| `Ctrl+P` | Quick switcher |
| `/` | Search all notes (`Tab` = replace field, `Enter` = replace all) |
| `t` | Browse tags |
| `g` | Graph view |
| `u` | Unresolved links and orphans |
| `p` | Frontmatter properties (`a` adds one) |
| `O` | Outline (headings of the current note) |
| `e` | Edit in the app (`Ctrl+S` save, `Esc` exit) |
| `E` | Edit in an external editor |
| `n` | New note |
| `d` | Daily note |
| `R` | Rename (updates links) |
| `D` | Delete to `.trash` |
| `T` | Task list (`Space` toggles) |
| `o` | Recent notes |
| `s` | Toggle sort (name / modified) |
| `Ctrl+G` | Switch vault |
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

## Limitations

Notes in subfolders currently show in one flat list and links match on file name only, Embeds, frontmatter aliases and `[text](note.md)` links are not supported yet.

## License

[LICENSE](LICENSE)