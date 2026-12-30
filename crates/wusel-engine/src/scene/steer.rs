// SPDX-License-Identifier: GPL-3.0-or-later

//! Whoever plays moves the view: over the flat picture of the land, or with the camera in 3D, which can also turn,
//! tilt and walk (`wusel_view_3d::pose`). Where the camera of the flat picture is, stays the truth in both.

use super::Scene;
use wusel_input::touch;
use wusel_view_3d::pose::{Pose, Site};

/// How far the view in 3D turns and tilts for a pixel of the mouse, and somebody's head who walks there.
const TURN: [f32; 2] = [0.005, 0.004];
const HEAD: f32 = 0.0025;
/// The same for a second of a held key or a stick.
const TURNS: [f32; 2] = [1.8, 1.0];

impl Scene {
    /// Moves the view by pixels of the interface, to the right and down.
    pub fn scroll(&mut self, by: [f32; 2]) {
        self.moved(by, |pose, site| pose.scroll(site, by));
    }

    /// Somebody pushes the view to the right and down, both from -1 to 1, for some time: from above that is so many
    /// pixels, on foot some steps.
    pub fn steer(&mut self, way: [f32; 2], pixels: f32, seconds: f32) {
        self.moved(way.map(|v| v * pixels), |pose, site| pose.steer(site, way, pixels, seconds));
    }

    /// The hand has gone on from one place of the picture to another. `land`: it takes the land along, else the view
    /// goes the way of the hand.
    pub fn pull(&mut self, from: [f32; 2], to: [f32; 2], land: bool) {
        let by = [to[0] - from[0], to[1] - from[1]];
        let way = by.map(|v| if land { -v } else { v });
        self.moved(way, |pose, site| {
            if pose.walks() {
                let head = if land { -HEAD } else { HEAD };
                pose.look(by[0] * head, -by[1] * head);
                return site.camera.center;
            }
            if land { pose.drag(site, from, to) } else { pose.scroll(site, way) }
        });
    }

    fn moved(&mut self, by: [f32; 2], solid: impl FnOnce(&mut Pose, &Site) -> [f32; 2]) {
        let c = self.camera;
        let flat = [c.center[0] + by[0] / c.zoom, c.center[1] + by[1] / c.zoom];
        self.camera.center = self.with_pose(solid).unwrap_or(flat);
    }

    /// Turns the view to the right and looks further up, for so many pixels of the mouse. Like all that follows it
    /// does nothing to a flat picture.
    pub fn turn(&mut self, [right, up]: [f32; 2]) {
        self.with_pose(|pose, _| pose.look(right * TURN[0], up * TURN[1]));
    }

    /// The same for somebody who pushes it so strongly for some time.
    pub fn turn_on(&mut self, [right, up]: [f32; 2], seconds: f32) {
        self.with_pose(|pose, _| pose.look(right * TURNS[0] * seconds, up * TURNS[1] * seconds));
    }

    /// Turns by steps around what is seen there, and tilts.
    pub fn turn_steps(&mut self, [right, up]: [f32; 2], there: [f32; 2]) {
        let turned = self.with_pose(|pose, site| {
            let center = pose.turn_at(site, right * touch::TURN, there);
            pose.look(0.0, up * touch::TILT);
            center
        });
        self.camera.center = turned.unwrap_or(self.camera.center);
    }

    /// Looks as the flat picture does.
    pub fn straight(&mut self) {
        self.with_pose(|pose, site| pose.straight(site));
    }

    /// Gets on their feet in the land, or looks from above again.
    pub fn stand(&mut self) {
        self.camera.center = self.with_pose(|pose, site| pose.stand(site)).unwrap_or(self.camera.center);
    }

    /// On their feet in the land?
    pub fn walks(&self) -> bool {
        self.in_3d() && self.solid.walks()
    }

    /// The land is so large from now on (`Scene::zoom`), `times` as large as before, and what is seen at `there` stays
    /// there. Whoever walks rises instead.
    pub fn zoom_at(&mut self, zoom: f32, times: f32, there: Option<[f32; 2]>) {
        let before = self.camera.zoom;
        let zoom = zoom / self.enlarged;
        let middle = [self.view.0 as f32 / 2.0, self.view.1 as f32 / 2.0];
        let solid = self.with_pose(|pose, site| {
            let zoom = if pose.walks() { before * times } else { zoom };
            pose.zoom(site, zoom, there.unwrap_or(middle))
        });
        if let Some(camera) = solid {
            (self.camera.center, self.camera.zoom) = (camera.center, camera.zoom);
            return;
        }
        self.camera.zoom = zoom;
        if let Some(there) = there {
            let by = kept([there[0] - middle[0], there[1] - middle[1]], before, zoom);
            self.camera.center = [self.camera.center[0] + by[0], self.camera.center[1] + by[1]];
        }
    }
}

/// How far the middle of the view goes over the map if a point so far from it stays where it is.
fn kept(off: [f32; 2], before: f32, now: f32) -> [f32; 2] {
    off.map(|o| o * (1.0 / before - 1.0 / now))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_below_the_pointer_stays_there() {
        // on the screen a place of the map is (place - middle) * zoom from the middle
        let (middle, off, place) = ([500.0, 300.0], [200.0, -80.0], [600.0, 260.0]);
        let by = kept(off, 2.0, 4.0);
        assert_eq!([0, 1].map(|i| (place[i] - middle[i] - by[i]) * 4.0), off);
        assert_eq!(kept(off, 3.0, 3.0), [0.0; 2], "at the end of the zoom nothing moves");
    }
}
