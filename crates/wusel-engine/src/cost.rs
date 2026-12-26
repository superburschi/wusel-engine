// SPDX-License-Identifier: GPL-3.0-or-later

//! `WUSEL_DEBUG_COST=<pictures>` with `--shot`: what a picture costs at several steps of the zoom, with the
//! drawing from afar (`far.rs`) and without, and what a tick of the match costs. Nothing is written.

use crate::{fps::FrameStats, scene::Scene, until_loaded};
use std::time::Instant;
use wusel_gpu::{gpu::Gpu, shot::Sheet};

/// How many pictures, if anybody asks.
pub fn asked() -> Option<u32> {
    std::env::var("WUSEL_DEBUG_COST").ok()?.parse().ok()
}

/// The match goes on by half a tick each picture, as it does with thirty a second.
pub fn tell(gpu: &Gpu, format: wgpu::TextureFormat, size: (u32, u32), scene: &mut Scene, many: u32) -> anyhow::Result<()> {
    let sheet = Sheet::new(gpu, format, size);
    let view = sheet.view();
    let all = || gpu.device.poll(wgpu::PollType::wait_indefinitely());
    println!("{} × {} with {}", size.0, size.1, gpu.name);
    for zoom in [0.05, 0.09, 0.11, 0.19, 0.21, 0.5] {
        scene.look_from(zoom);
        for (never, name) in [(true, "as near"), (false, "from afar")] {
            if zoom >= crate::far::BELOW && !never {
                continue;
            }
            scene.never_far = never;
            let begun = Instant::now();
            until_loaded(|| {
                scene.render(gpu, &view, size.0, size.1);
                scene.loading()
            });
            // (the first ones still send what is new)
            for _ in 0..4 {
                scene.render(gpu, &view, size.0, size.1);
            }
            all()?;
            let loaded = begun.elapsed();
            let mut stats = FrameStats::always();
            let (mut took, first) = (Vec::new(), Instant::now());
            // (after ten seconds the count would begin anew)
            while took.is_empty() || took.len() < many as usize && first.elapsed().as_secs() < 8 {
                let begun = Instant::now();
                scene.advance(wusel_game::game::MS_PER_TICK as f32 / 2.0);
                let ticked = begun.elapsed();
                scene.render(gpu, &view, size.0, size.1);
                let worked = begun.elapsed();
                all()?;
                let whole = begun.elapsed();
                stats.frame(whole, worked, ticked);
                took.push(whole - ticked);
            }
            took.sort_unstable();
            let ms = |at: usize| took[at].as_secs_f32() * 1000.0;
            println!("zoom {zoom} {name}: {:.1} ms a picture without the match, at least {:.1}; ready after {loaded:.1?}", ms(took.len() / 2), ms(0));
            println!("    {}", stats.summary().unwrap_or_default());
        }
    }
    Ok(())
}
