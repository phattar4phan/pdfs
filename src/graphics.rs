use crate::cli::Backend;
use crate::error::Result;
use image::DynamicImage;
use ratatui::layout::Size;
use ratatui_image::protocol::Protocol;
use ratatui_image::Resize;

pub struct Surface {
    picker: Picker,
    protocol: Option<Protocol>,
}

impl Surface {
    pub fn new(backend: Backend) -> Result<Self> {
        let mut picker = Picker::from_query_stdio().unwrap_or_else(|_| Picker::halfblocks());
        let forced = match backend {
            Backend::Auto => None,
            Backend::Kitty => Some(ProtocolType::Kitty),
            Backend::Sixel => Some(ProtocolType::Sixel),
            Backend::Iterm2 => Some(ProtocolType::Iterm2),
            Backend::Text | Backend::Halfblocks => Some(ProtocolType::Halfblocks),
        };
        if let Some(p) = forced { picker.set_protocol_type(p); }
        Ok(Self { picker, protocol: None })
    }

    pub fn font_size(&self) -> (u16, u16) {
        let f = self.picker.font_size();
        (f.width.max(1), f.height.max(1))
    }

    pub fn backend_name(&self) -> String {
        format!("{:?}", self.picker.protocol_type())
    }

    pub fn pixel_backend(&self) -> bool {
        self.picker.protocol_type() != ProtocolType::Halfblocks
    }

    pub fn set_image(&mut self, img: DynamicImage, cells: Size) {
        match self.picker.new_protocol(img, cells, Resize::Fit(None)) {
            Ok(p) => self.protocol = Some(p),
            Err(e) => tracing::warn!("new_protocol: {e:?}"),
        }
    }

    pub fn clear(&mut self) { self.protocol = None; }

    pub fn protocol(&self) -> Option<&Protocol> { self.protocol.as_ref() }
}