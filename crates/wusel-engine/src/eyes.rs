//! The picture of the window, in other colours for people who mix some of them up; and one that can
//! be read for a film.

use crate::upscale::Upscale;
use crate::{Running, filming, options};
use wusel_players::color::{Eyes, helped};

/// A picture on its way into the window: draw into `view`, then hand it to `crate::show`.
pub(crate) struct Frame {
    window: wgpu::SurfaceTexture,
    pub view: wgpu::TextureView,
    has_step: bool,
}

/// The step from there into the window, if there is one: to the colours that somebody can tell apart,
/// or (`None`) as it is.
#[derive(Default)]
pub(crate) struct Filter(Option<(Option<Eyes>, Upscale)>);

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
        let eyes = wanted();
        let has_step = eyes.is_some() || filming::is_on() || r.fade.keeps();
        let old = r.filter.0.take().filter(|f| f.0 == eyes && has_step);
        let step = || match eyes {
            Some(eyes) => Upscale::coloured(&r.gpu, r.format, helped(eyes)),
            None => Upscale::new(&r.gpu, r.format),
        };
        r.filter.0 = old.or_else(|| has_step.then(|| (eyes, step())));
        let size = (window.texture.width(), window.texture.height());
        let view = match &mut r.filter.0 {
            Some((_, filter)) => filter.target(&r.gpu, size),
            None => window.texture.create_view(&Default::default()),
        };
        Self { window, view, has_step }
    }

    /// Where it lies until it is shown, if it can be kept.
    pub fn picture<'a>(&self, filter: &'a Filter) -> Option<&'a Upscale> {
        filter.0.as_ref().filter(|_| self.has_step).map(|f| &f.1)
    }

    /// Everything is drawn.
    pub fn present(self, r: &Running) {
        if let (true, Some((_, filter))) = (self.has_step, &r.filter.0) {
            filter.present(&r.gpu, &self.window.texture.create_view(&Default::default()));
        }
        r.gpu.queue.present(self.window);
    }
}
