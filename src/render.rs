use crate::cache::Key;
use crate::pdf::Engine;
use crossbeam_channel::{bounded, Receiver, Sender};
use image::DynamicImage;
use std::sync::Arc;

pub struct Request {
    pub key: Key,
    pub generation: u64
}

pub struct Rendered {
    pub key: Key,
    pub generation: u64,
    pub image: Arc<DynamicImage>,
    pub elapsed_ms: u64,
}

// dedicated worker
// only the newest generation is rendered, stale generations are discarded
pub fn spawn(engine: Engine, max_dim: u32) -> (Sender<Request>, Receiver<Rendered>) {
    let (tx, rx) = bounded::<Request>(8);
    let (otx, orx) = bounded::<Rendered>(8);
    std::thread::spawn(move || {
        while let Ok(first) = rx.recv() {
            let mut batch = vec![first];
            while let Ok(next) = rx.try_recv() { batch.push(next); }
            let target = batch.iter().map(|r| r.generation).max().unwrap();
            for req in batch.into_iter().filter(|r| r.generation == target) {
                let scale = req.key.scale.max(1) as f32 / 100.0;
                let t = std::time::Instant::now();
                match engine.render(req.key.page, scale, req.key.rotation, req.key.dark, max_dim) {
                    Ok(img) => {
                        let _ = otx.send(Rendered {
                            key: req.key,
                            generation: req.generation,
                            elapsed_ms: t.elapsed().as_millis() as u64,
                            image: Arc::new(img),
                        });
                    }
                    Err(e) => tracing::warn!("render page {}: {e}", req.key.page),
                }
            }
        }
    });
    (tx, orx)
}