use crate::error::{PdfError, Result};
use image::{DynamicImage, imageops};
use pdfium_render::prelude::*;
use std::path::Path;

// pdfium adapter, only renderer worker theades touch this
pub struct Engine {
    document: PdfDocument<'static>
}

impl Engine {
    pub fn open(path: &Path) -> Result<Self> {
        let bindings = match std::env::var("PDFIUM_LIB_PATH") {
            Ok(dir) if !dir.is_empty() => Pdfium::bind_to_library(Pdfium::pdfium_platform_library_name_at_path(&dir)),
            _ => Pdfium::bind_to_system_library()
        }
        .map_err(|e| PdfError::Library(e.to_string()))?;
        
        // shortcut
        let pdfium: &'static Pdfium = Box::leak(Box::new(Pdfium::new(bindings)));
        let document = pdfium.load_pdf_from_file(path, None).map_err(|e| PdfError::Open(e.to_string()))?;
        Ok(Self { document })
    }

    pub fn page_sizes(&self) -> Result<Vec<(f32, f32)>> {
        let mut out = Vec::new();
        for page in self.document.pages().iter() {
            out.push((page.width().value, page.height().value));
        }
        Ok(out)
    }

    pub fn render(&self, page_index: usize, scale: f32, rotation: u16, dark: bool) -> Result<DynamicImage> {
        let page = self.document.pages().get(page_index.try_into().unwrap())
            .map_err(|_| PdfError::Page(page_index))?;
        let w = (page.width().value * scale).clamp(1.0, 4096.0) as i32;

        // full page rasterize (shortcut)
        let cfg = PdfRenderConfig::new().set_target_width(w).set_maximum_height(4096);
        let mut img = page.render_with_config(&cfg).map_err(|e| PdfError::Open(e.to_string()))?.as_image().map_err(|e| PdfError::Open(e.to_string()))?;
        img = match rotation {
            90 => imageops::rotate90(&img),
            180 => imageops::rotate180(&img),
            270 => imageops::rotate270(&img),
            _ => img
        };
        if dark { imageops::invert(&mut img); }
        Ok(img)
    }
}