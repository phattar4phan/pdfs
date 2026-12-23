use crate::cli::{Backend, Cli, Fit};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Serialize, Deserialize, Debug)]
#[serde(default)]
pub struct Config {
    pub viewer: Viewer,
    pub graphics: Graphics,
    pub performance: Performance,
    pub terminal: Term,
    pub appearance: Appearance,
}

#[derive(Serialize, Deserialize, Debug)]
#[serde(default)]
pub struct Viewer {
    pub default_zoom: f32,
    pub fit: Fit,
    pub continuous: bool,
    pub dark_mode: bool,
    pub show_sidebar: bool,
    pub page_gap: u16,
}
impl Default for Viewer {
    fn default() -> Self {
        Self { default_zoom: 100.0, fit: Fit::Width, continuous: true,
               dark_mode: false, show_sidebar: false, page_gap: 1 }
    }
}

#[derive(Serialize, Deserialize, Debug)]
#[serde(default)]
pub struct Graphics { pub backend: Backend, pub adaptive_resolution: bool }
impl Default for Graphics {
    fn default() -> Self { Self { backend: Backend::Auto, adaptive_resolution: true } }
}

#[derive(Serialize, Deserialize, Debug)]
#[serde(default)]
pub struct Performance {
    pub cache_mib: usize,
    pub prefetch_before: usize,
    pub prefetch_after: usize,
    pub resize_debounce_ms: u64,
}
impl Default for Performance {
    fn default() -> Self {
        Self { cache_mib: 128, prefetch_before: 1, prefetch_after: 2, resize_debounce_ms: 100 }
    }
}

#[derive(Serialize, Deserialize, Debug)]
#[serde(default)]
pub struct Term { pub mouse: bool, pub alternate_screen: bool }
impl Default for Term {
    fn default() -> Self { Self { mouse: true, alternate_screen: true } }
}

#[derive(Serialize, Deserialize, Debug)]
#[serde(default)]
pub struct Appearance { pub theme: String, pub show_statusbar: bool, pub show_page_numbers: bool }
impl Default for Appearance {
    fn default() -> Self {
        Self { theme: "terminal".into(), show_statusbar: true, show_page_numbers: true }
    }
}

impl Default for Config {
    fn default() -> Self {
        Self { viewer: Viewer::default(), graphics: Graphics::default(),
               performance: Performance::default(), terminal: Term::default(),
               appearance: Appearance::default() }
    }
}

pub fn path() -> PathBuf {
    if let Ok(x) = std::env::var("XDG_CONFIG_HOME") {
        if !x.is_empty() { return PathBuf::from(x).join("pdfs/config.toml"); }
    }
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
    PathBuf::from(home).join(".config/pdfs/config.toml")
}

pub fn resolve(cli: &Cli) -> (Config, PathBuf) {
    let path = path();
    let mut cfg: Config = std::fs::read_to_string(&path).ok()
        .and_then(|s| toml::from_str(&s).ok()).unwrap_or_default();
    let mut changed = false;

    if let Some(z) = cli.zoom {
        cfg.viewer.default_zoom = z.clamp(10.0, 800.0);
        cfg.viewer.fit = Fit::Manual;
        changed = true;
    }
    if let Some(f) = cli.fit { cfg.viewer.fit = f; changed = true; }
    if cli.continuous { cfg.viewer.continuous = true; changed = true; }
    if cli.dark { cfg.viewer.dark_mode = true; changed = true; }
    if let Some(c) = cli.cache { cfg.performance.cache_mib = c.max(16); changed = true; }
    if let Some(b) = cli.backend { cfg.graphics.backend = b; changed = true; }
    if cli.text { cfg.graphics.backend = Backend::Text; changed = true; }

    if cfg.viewer.default_zoom <= 0.0 { cfg.viewer.default_zoom = 100.0; }
    if cfg.performance.cache_mib == 0 { cfg.performance.cache_mib = 128; }

    if changed || !path.exists() {
        if let Some(parent) = path.parent() { let _ = std::fs::create_dir_all(parent); }
        if let Ok(s) = toml::to_string(&cfg) { let _ = std::fs::write(&path, s); }
    }
    (cfg, path)
}