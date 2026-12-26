//! The picture of the window, in other colours for people who mix some of them up.

use crate::upscale::Upscale;
use crate::{Running, options};
use wusel_players::color::{Eyes, helped};

/// A picture on its way into the window: draw into `view`, then hand it to `crate::show`.
pub(crate) struct Frame {
    window: wgpu::SurfaceTexture,
    pub view: wgpu::TextureView,
    other_colours: bool,
}

/// The step from the colours as they are to the ones somebody can tell apart.
#[derive(Default)]
pub(crate) struct Filter(Option<(Eyes, Upscale)>);

/// Whom the picture has to help.
fn wanted() -> Option<Eyes> {
    match options::value("colour_filter") {
        0 => None,
        1 => Some(Eyes::RedGreen),
        _ => Some(Eyes::BlueYellow),
    }
}

impl Frame {
    pub fn new(r: &mut Running, window: wgpu::SurfaceTexture) -> Self {
        let wanted = wanted();
        let old = r.filter.0.take().filter(|f| Some(f.0) == wanted);
        r.filter.0 = old.or_else(|| wanted.map(|eyes| (eyes, Upscale::coloured(&r.gpu, r.format, helped(eyes)))));
        let size = (window.texture.width(), window.texture.height());
        let view = match &mut r.filter.0 {
            Some((_, filter)) => filter.target(&r.gpu, size),
            None => window.texture.create_view(&Default::default()),
        };
        Self { window, view, other_colours: wanted.is_some() }
    }

    /// Everything is drawn.
    pub fn present(self, r: &Running) {
        if let (true, Some((_, filter))) = (self.other_colours, &r.filter.0) {
            filter.present(&r.gpu, &self.window.texture.create_view(&Default::default()));
        }
        r.gpu.queue.present(self.window);
    }
}
