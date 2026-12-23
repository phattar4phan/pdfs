use crate::cache::{Cache, Key};
use crate::cli::Fit;
use crate::config::Config;
use crate::graphics::Surface;
use crate::render::{Rendered, Request};
use crate::viewport::Viewport;
use crossbeam_channel::Sender;
use image::DynamicImage;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers, MouseEvent, MouseEventKind};
use std::collections::HashSet;
use std::sync::Arc;

pub struct App {
    pub cfg: Config,
    pub view: Viewport,
    pub sizes: Vec<(f32, f32)>,
    pub title: String,
    pub dark: bool,
    pub quit: bool,
    pub help: bool,
    pub area: (u16, u16), // cells, from last draw
    pub surface: Surface,
    pub proto_key: Option<(Key, u32, u32)>,
    cache: Cache,
    tx: Sender<Request>,
    generation: u64,
    inflight: HashSet<Key>,
    image: Option<(Key, Arc<DynamicImage>)>,
    pending_g: bool,
    quality: f32, // adaptive resolution factor, 0.5..=1.0
}

impl App {
    pub fn new(
        cfg: Config,
        surface: Surface,
        tx: Sender<Request>,
        sizes: Vec<(f32, f32)>,
        title: String,
    ) -> Self {
        let cache = Cache::new(cfg.performance.cache_mib);
        let zoom = if cfg.viewer.default_zoom > 0.0 { cfg.viewer.default_zoom / 100.0 } else { 1.0 };
        let view = Viewport {
            page: 0,
            zoom,
            fit: cfg.viewer.fit,
            continuous: cfg.viewer.continuous,
            rotation: 0,
            scroll_x: 0.0,
            scroll_y: 0.0,
        };
        let dark = cfg.viewer.dark_mode;
        Self {
            cfg, view, sizes, title, dark,
            quit: false, help: false,
            area: (80, 24),
            surface,
            proto_key: None,
            cache, tx,
            generation: 0,
            inflight: HashSet::new(),
            image: None,
            pending_g: false,
            quality: 1.0,
        }
    }

    pub fn page_pt(&self) -> (f32, f32) { self.sizes[self.view.page] }

    pub fn area_px(&self) -> (f32, f32) {
        let (fw, fh) = self.surface.font_size();
        (self.area.0 as f32 * fw as f32, self.area.1 as f32 * fh as f32)
    }

    pub fn scale(&self) -> f32 {
        let raw = self.view.scale(self.area_px(), self.page_pt());
        let (w, h) = self.view.effective_dims(self.page_pt());
        let cap_px = self.cfg.performance.max_megapixels.max(1) as f32 * 1_000_000.0;
        let mut s = raw.min((cap_px / (w * h)).sqrt());
        let dim = if self.surface.pixel_backend() { 4096.0 } else { 2048.0 };
        s = s.min(dim / w).min(dim / h);
        (s * self.quality).max(0.01)
    }

    pub fn zoom_percent(&self) -> u32 { (self.scale() * 100.0) as u32 }

    pub fn desired_key(&self) -> Key {
        Key {
            page: self.view.page,
            scale: ((self.scale() * 100.0) as u32).max(1),
            rotation: self.view.rotation,
            dark: self.dark,
        }
    }

    pub fn current(&self) -> Option<(Key, Arc<DynamicImage>)> { self.image.clone() }

    // true when noting is in flight and a page is on screen as main loop can poll slowly and idle cpu stays near zero
    pub fn is_idle(&self) -> bool {
        self.inflight.is_empty() && self.image.is_some()
    }

    fn request(&mut self, key: Key) {
        let req = Request { key, generation: self.generation };
        if self.tx.try_send(req).is_ok() { self.inflight.insert(key); }
    }

    // request current page if missing, prefetch and show cache hit
    pub fn ensure(&mut self) {
        let key = self.desired_key();
        if !self.inflight.contains(&key) && self.cache.get(&key).is_none() {
            self.request(key);
        }
        let before = self.cfg.performance.prefetch_before;
        let after = self.cfg.performance.prefetch_after;
        let lo = self.view.page.saturating_sub(before);
        let hi = (self.view.page + after).min(self.sizes.len() - 1);
        for p in lo..=hi {
            if p == self.view.page { continue; }
            let k = Key { page: p, ..key };
            if !self.inflight.contains(&k) && self.cache.get(&k).is_none() {
                self.request(k);
            }
        }
        if let Some(img) = self.cache.get(&key) {
            self.image = Some((key, img));
        }
    }

    pub fn on_rendered(&mut self, r: Rendered) {
        self.inflight.remove(&r.key);
        self.cache.put(r.key, r.image.clone());
        if self.cfg.performance.quality_adaptive && r.key.page == self.view.page {
            if r.elapsed_ms > 400 && self.quality > 0.5 {
                self.quality = (self.quality * 0.75).max(0.5);
            } else if r.elapsed_ms < 80 && self.quality < 1.0 {
                self.quality = (self.quality * 1.25).min(1.0);
            }
        }
        if r.generation == self.generation && r.key == self.desired_key() {
            self.image = Some((r.key, r.image));
        }
    }

    fn bump(&mut self) {
        self.generation += 1;
        self.inflight.clear();
        self.image = None;
        self.proto_key = None;
        self.surface.clear();
    }

    pub fn goto(&mut self, page_1based: usize) {
        let p = page_1based.saturating_sub(1).min(self.sizes.len() - 1);
        if p != self.view.page {
            self.view.page = p;
            self.view.scroll_x = 0.0;
            self.view.scroll_y = 0.0;
            self.bump();
        }
        self.ensure();
    }

    fn cell_pt(&self) -> (f32, f32) {
        let (fw, fh) = self.surface.font_size();
        let s = self.scale();
        (fw as f32 / s, fh as f32 / s)
    }

    fn scroll(&mut self, dx: f32, dy: f32) {
        let s = self.scale();
        let (aw, ah) = self.area_px();
        let vp = (aw / s, ah / s);
        if self.view.scroll_by(dx, dy, &self.sizes, vp) { self.bump(); }
        self.ensure();
    }

    fn zoom_by(&mut self, factor: f32) {
        self.view.zoom = (self.scale() * factor).clamp(0.05, 16.0);
        self.view.fit = Fit::Manual;
        self.bump();
        self.ensure();
    }

    fn set_fit(&mut self, fit: Fit) {
        self.view.fit = fit;
        self.bump();
        self.ensure();
    }

    pub fn on_resize(&mut self) {
        self.bump();
        self.ensure();
    }

    pub fn on_mouse(&mut self, m: MouseEvent) {
        let (_, lh) = self.cell_pt();
        match m.kind {
            MouseEventKind::ScrollDown => self.scroll(0.0, lh * 3.0),
            MouseEventKind::ScrollUp => self.scroll(0.0, -lh * 3.0),
            _ => {}
        }
    }

    pub fn on_key(&mut self, k: KeyEvent) {
        if k.code != KeyCode::Char('g') { self.pending_g = false; }
        let ctrl = k.modifiers.contains(KeyModifiers::CONTROL);
        let (cw, lh) = self.cell_pt();
        let half = self.area_px().1 / self.scale() / 2.0;
        match (k.code, ctrl) {
            (KeyCode::Char('q'), _) => self.quit = true,
            (KeyCode::Char('?'), _) => self.help = !self.help,
            (KeyCode::Char('d'), true) => self.scroll(0.0, half),
            (KeyCode::Char('u'), true) => self.scroll(0.0, -half),
            (KeyCode::Char('g'), false) => {
                if self.pending_g { self.pending_g = false; self.goto(1); }
                else { self.pending_g = true; }
            }
            (KeyCode::Char('G'), false) => self.goto(self.sizes.len()),
            (KeyCode::Char('j'), _) | (KeyCode::Down, _) => self.scroll(0.0, lh),
            (KeyCode::Char('k'), _) | (KeyCode::Up, _) => self.scroll(0.0, -lh),
            (KeyCode::Char('h'), _) | (KeyCode::Left, _) => self.scroll(-cw * 3.0, 0.0),
            (KeyCode::Char('l'), _) | (KeyCode::Right, _) => self.scroll(cw * 3.0, 0.0),
            (KeyCode::Char('n'), _) => self.goto(self.view.page + 2),
            (KeyCode::Char('p'), _) => self.goto(self.view.page),
            (KeyCode::Char('+'), _) | (KeyCode::Char('='), _) => self.zoom_by(1.1),
            (KeyCode::Char('-'), _) => self.zoom_by(1.0 / 1.1),
            (KeyCode::Char('0'), _) => {
                self.view.zoom = self.cfg.viewer.default_zoom.max(1.0) / 100.0;
                self.set_fit(self.cfg.viewer.fit);
            }
            (KeyCode::Char('w'), _) => self.set_fit(Fit::Width),
            (KeyCode::Char('f'), _) => self.set_fit(Fit::Page),
            (KeyCode::Char('r'), _) => {
                self.view.rotation = (self.view.rotation + 90) % 360;
                self.bump();
                self.ensure();
            }
            (KeyCode::Char('d'), false) => {
                self.dark = !self.dark;
                self.bump();
                self.ensure();
            }
            _ => {}
        }
    }
}