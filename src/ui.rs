use crate::app::App;
use ratatui::layout::{Constraint, Layout, Rect, Size};
use ratatui::widgets::{Block, Clear, Paragraph};
use ratatui::Frame;
use ratatui_image::Image as TermImage;

const HELP: &str = "\
pdfs — keys
  j/k, arrows        scroll            n/p        next/prev page
  h/l                pan               gg / G     first/last page
  Ctrl+d / Ctrl+u    half page         mouse      wheel scroll
  + / - / 0          zoom / reset      w / f      fit width / fit page
  r                  rotate            d          dark mode
  ?                  help              q          quit";

pub fn draw(f: &mut Frame, app: &mut App) {
    let area = f.area();
    let chunks = Layout::vertical([Constraint::Min(0), Constraint::Length(1)]).split(area);
    let (body, status) = (chunks[0], chunks[1]);
    app.area = (body.width, body.height);
    app.ensure();

    if app.help {
        f.render_widget(Clear, body);
        f.render_widget(
            Paragraph::new(HELP).block(Block::bordered().title("Help")),
            body,
        );
    } else {
        draw_page(f, app, body);
    }

    let line = format!(
        "{}  {}/{}  {}%  {:?}  {:?}  ? Help  q Quit",
        app.title,
        app.view.page + 1,
        app.sizes.len(),
        app.zoom_percent(),
        app.view.fit,
        app.surface.backend_name(),
    );
    f.render_widget(Paragraph::new(line), status);
}

fn draw_page(f: &mut Frame, app: &mut App, body: Rect) {
    let Some((key, img)) = app.current() else {
        f.render_widget(
            Paragraph::new(format!("loading page {}…", app.view.page + 1)),
            body,
        );
        return;
    };
    let scale = app.scale();
    let (fw, fh) = app.surface.font_size();
    let area_px = (body.width as u32 * fw as u32, body.height as u32 * fh as u32);
    let ox = (app.view.scroll_x * scale).clamp(0.0, img.width() as f32) as u32;
    let oy = (app.view.scroll_y * scale).clamp(0.0, img.height() as f32) as u32;
    let w = (img.width() - ox).min(area_px.0);
    let h = (img.height() - oy).min(area_px.1);
    if w == 0 || h == 0 { return; }

    let pk = (key, ox, oy);
    if app.proto_key != Some(pk) {
        let cropped = img.crop_imm(ox, oy, w, h);
        app.surface.set_image(cropped, Size::new(body.width, body.height));
        app.proto_key = Some(pk);
    }
    if let Some(proto) = app.surface.protocol() {
        f.render_widget(TermImage::new(proto).allow_clipping(true), body);
    }
}