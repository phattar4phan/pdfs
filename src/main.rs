mod app;
mod cache;
mod cli;
mod config;
mod error;
mod graphics;
mod pdf;
mod render;
mod ui;
mod viewport;

use anyhow::anyhow;
use clap::Parser;
use cli::{Backend, Cli};
use config::Config;
use error::Result;
use ratatui::backend::CrosstermBackend;
use ratatui::crossterm::cursor;
use ratatui::crossterm::event::{self, Event, KeyEventKind};
use ratatui::crossterm::terminal::{
    disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen,
};
use ratatui::crossterm::{execute, event::DisableMouseCapture, event::EnableMouseCapture};
use ratatui::Terminal;
use std::io::stdout;
use std::path::Path;
use std::time::{Duration, Instant};

struct Guard;
impl Drop for Guard {
    fn drop(&mut self) {
        let _ = disable_raw_mode();
        let mut out = stdout();
        let _ = execute!(out, LeaveAlternateScreen, DisableMouseCapture, cursor::Show);
    }
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    if cli.list_backends {
        println!("auto\nkitty\nsixel\niterm2\nhalfblocks\ntext");
        return Ok(());
    }

    let (cfg, path) = config::resolve(&cli);

    if cli.debug {
        let file = std::fs::File::create("pdfs.log")?;
        tracing_subscriber::fmt().with_writer(file).with_ansi(false).init();
    }

    if cli.analyze {
        analyze(&cfg, &path, cli.backend)?;
        return Ok(());
    }

    let file = cli.file.ok_or_else(|| anyhow!("no pdf given: try pdfs --help"))?;

    let surface = graphics::Surface::new(cfg.graphics.backend)?;
    let max_dim = if surface.pixel_backend() { 4096 } else { 2048 };
    let engine = pdf::Engine::open(&file)?;
    let sizes = engine.page_sizes()?;
    if sizes.is_empty() { return Err(anyhow!("pdf has no pages")); }

    let (tx, rx) = render::spawn(engine, max_dim);
    let title = file.file_name()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    let mut app = app::App::new(cfg, surface, tx, sizes, title);
    if let Some(p) = cli.page { app.goto(p); }

    enable_raw_mode()?;
    let mut out = stdout();
    if app.cfg.terminal.alternate_screen { execute!(out, EnterAlternateScreen)?; }
    if app.cfg.terminal.mouse { execute!(out, EnableMouseCapture)?; }
    let _guard = Guard;
    let _ = execute!(out, cursor::Hide);

    let mut terminal = Terminal::new(CrosstermBackend::new(out))?;
    let mut pending_resize: Option<Instant> = None;
    loop {
        terminal.draw(|f| ui::draw(f, &mut app))?;
        while let Ok(r) = rx.try_recv() { app.on_rendered(r); }
        if app.quit { break; }

        if let Some(t) = pending_resize {
            if t.elapsed() >= Duration::from_millis(app.cfg.performance.resize_debounce_ms) {
                app.on_resize();
                pending_resize = None;
            }
        }

        let timeout = if app.is_idle() {
            Duration::from_millis(250)
        } else {
            Duration::from_millis(16)
        };
        if event::poll(timeout)? {
            match event::read()? {
                Event::Key(k) if k.kind == KeyEventKind::Press => app.on_key(k),
                Event::Mouse(m) => app.on_mouse(m),
                Event::Resize(..) => pending_resize = Some(Instant::now()),
                _ => {}
            }
        }
    }
    Ok(())
}

fn analyze(cfg: &Config, path: &Path, backend: Option<Backend>) -> Result<()> {
    let surface = graphics::Surface::new(backend.unwrap_or(cfg.graphics.backend))?;
    let (cols, rows) = ratatui::crossterm::terminal::size().unwrap_or((0, 0));
    let pdfium_ok = std::env::var("PDFIUM_LIB_PATH").map(|d| {
        pdfium_render::prelude::Pdfium::bind_to_library(
            pdfium_render::prelude::Pdfium::pdfium_platform_library_name_at_path(&d),
        ).is_ok()
    }).unwrap_or_else(|_| pdfium_render::prelude::Pdfium::bind_to_system_library().is_ok());
    let (fw, fh) = surface.font_size();
    let d = config::detect();
    let p = &cfg.performance;
    println!("TERM={}", std::env::var("TERM").unwrap_or_default());
    println!("backend requested: {:?}", backend.unwrap_or(cfg.graphics.backend));
    println!("backend detected:  {}", surface.backend_name());
    println!("font_size: {fw}x{fh}px, cells: {cols}x{rows}");
    println!("pdfium: {}", if pdfium_ok { "found" } else { "MISSING (enter nix shell)" });
    println!("config: {}", path.display());
    println!(
        "auto perf: {:?} tier, {} MiB RAM, {} cores, auto={}",
        d.tier, d.ram_mib, d.cores, p.auto
    );
    println!(
        "cache: {} MiB, prefetch: -{}/+{}, debounce: {} ms, max: {} MP, quality_adaptive: {}",
        p.cache_mib, p.prefetch_before, p.prefetch_after,
        p.resize_debounce_ms, p.max_megapixels, p.quality_adaptive
    );
    Ok(())
}