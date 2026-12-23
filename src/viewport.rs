use crate::cli::Fit;

#[derive(Clone, Debug)]
pub struct Viewport {
    pub page: usize,
    pub zoom: f32,
    pub fit: Fit,
    pub continuous: bool,
    pub rotation: u16, // 0, 90, 180, 270
    pub scroll_x: f32,
    pub scroll_y: f32,
}

impl Viewport {
    pub fn effective_dims(&self, page_pt: (f32, f32)) -> (f32, f32) {
        if self.rotation == 90 || self.rotation == 270 {
            (page_pt.1, page_pt.0)
        } else {
            page_pt
        }
    }

    pub fn scale(&self, area_px: (f32, f32), page_pt: (f32, f32)) -> f32 {
        let (w, h) = self.effective_dims(page_pt);
        match self.fit {
            Fit::Width => (area_px.0 / w).max(0.01),
            Fit::Page => (area_px.0 / w).min(area_px.1 / h).max(0.01),
            Fit::Manual => self.zoom,
        }
    }

    /// scroll by (dx, dy) points
    pub fn scroll_by(
        &mut self,
        dx: f32,
        dy: f32,
        sizes: &[(f32, f32)],
        viewport_pt: (f32, f32),
    ) -> bool {
        let mut changed = false;
        self.scroll_x += dx;
        self.scroll_y += dy;
        if self.continuous {
            loop {
                let h = self.effective_dims(sizes[self.page]).1;
                if self.scroll_y >= h && self.page + 1 < sizes.len() {
                    self.scroll_y -= h;
                    self.page += 1;
                    changed = true;
                } else { break; }
            }
            loop {
                if self.scroll_y < 0.0 && self.page > 0 {
                    self.page -= 1;
                    changed = true;
                    self.scroll_y += self.effective_dims(sizes[self.page]).1;
                } else { break; }
            }
        }
        let (w, h) = self.effective_dims(sizes[self.page]);
        self.scroll_x = self.scroll_x.clamp(0.0, (w - viewport_pt.0).max(0.0));
        self.scroll_y = self.scroll_y.clamp(0.0, (h - viewport_pt.1).max(0.0));
        changed
    }
}