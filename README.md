## Project overview
Native, cross-terminal pdf viewers written in Rust, it renders actual pdf pages directly inside terminals.

The application itselfwill be kitty terminal first focus, and cross-terminal compatible.

<img src="public/screenshot.jpg" alt="example">

## Terminal compatibility
| Terminal         | Protocol   | Rendering Quality |
|------------------|----------------------|-------------------|
| Kitty            | Kitty Graphics       | Excellent         |
| Ghostty          | Kitty Graphics       | Excellent         |
| WezTerm          | Kitty / iTerm2       | Excellent         |
| iTerm2           | iTerm2 Inline Images | Excellent         |
| Konsole          | Kitty / Sixel        | High              |
| Rio              | iTerm2               | High              |
| Windows Terminal | Sixel                | High              |
| VS Code Terminal | Sixel                | High              |
| foot             | Sixel                | High              |
| Alacritty        | Unicode half-blocks  | Limited           |

## Tech stack
| Component            | Technology           |
|----------------------|----------------------|
| Programming language | Rust, Edition 2024   |
| TUI                  | `ratatui`            |
| Graphics             | `ratatui-image`      |
| Events               | `crossterm`          |
| Rendering engine     | PDFium               |
| PDF bindings         | `pdfium-render`      |
| Image manipulation   | `image`              |
| Compression          | `flate2`             |
| Image caching        | `lru`                |
| Concurrency          | `std::thread`        |
| Thread communication | `crossbeam-channel`  |
| CLI                  | `clap`               |
| Serialization        | `serde`              |
| Configuration        | `toml`               |
| Error handling       | `thiserror`, `anyhow`|
| Logging              | `tracing`            |
| Benchmarking         | `criterion`          |
| Build                | Cargo                |
| Package management   | Cargo, Nix           |
| Application license  | MIT                  |

For protocol, the app itself allowed users to override the backend. (example below)
```bash
pdfs $file --backend auto
pdfs $file --backend kitty
pdfs $file --backend sixel
```

## Configuration
Use the XDG configuration directory on linux.
```txt
~/.config/pdfs/config.toml
```

Example configuration:
```toml
[viewer]
default_zoom = 100
fit = "width"
continuous = true
dark_mode = false
show_sidebar = false
page_gap = 1

[graphics]
backend = "auto"
adaptive_resolution = true

[terminal]
mouse = true
alternate_screen = true

[appearance]
theme = "terminal"
show_statusbar = true
show_page_numbers = true

[keybindings]
quit = "q"
search = "/"
next_page = "n"
previous_page = "p"
zoom_in = "+"
zoom_out = "-"
```

## Installation
Run the following command to install.
```bash
curl -fsSL https://pdfs.pages.dev/install.sh | sh
```

Once installed, CLI commands view be available.
```bash
pdfs --help
```
To get more on the CLI.

## Web stack
- Nextjs
- Tailwindcss
- React