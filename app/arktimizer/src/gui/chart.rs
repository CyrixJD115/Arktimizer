//! Frame-time chart: every frame of a run, with 60/30/20 fps guide lines and an optional baseline overlay.

use std::sync::Arc;

use iced::widget::canvas::{self, Frame, Geometry, Path, Stroke, Text};
use iced::{Color, Point, Rectangle, Renderer, Size, Theme, mouse};

use super::style::*;

pub struct FrameChart {
    pub frames: Arc<Vec<f32>>,
    pub base: Option<Arc<Vec<f32>>>,
}

/// Reduce to at most `n` points per series, keeping each bucket's worst (largest) frame time so spikes stay visible.
fn bucket_max(v: &[f32], n: usize) -> Vec<f32> {
    if v.len() <= n {
        return v.to_vec();
    }
    let per = v.len() as f32 / n as f32;
    (0..n)
        .map(|i| {
            let a = (i as f32 * per) as usize;
            let b = (((i + 1) as f32 * per) as usize).min(v.len()).max(a + 1);
            v[a..b].iter().copied().fold(0.0, f32::max)
        })
        .collect()
}

impl<Message> canvas::Program<Message> for FrameChart {
    type State = ();

    fn draw(&self, _: &(), renderer: &Renderer, _: &Theme, bounds: Rectangle, _: mouse::Cursor) -> Vec<Geometry> {
        let mut f = Frame::new(renderer, bounds.size());
        let (w, h) = (bounds.width, bounds.height);
        let left = 44.0;
        let (pw, ph) = (w - left - 8.0, h - 22.0);
        f.fill_rectangle(Point::new(left, 0.0), Size::new(pw, ph), alpha(SIDEBAR, 1.0));

        let all_max = self.frames.iter().chain(self.base.iter().flat_map(|b| b.iter())).copied().fold(0.0, f32::max);
        // y range: at least 40 ms so 60/30 fps lines show; clamp huge outliers to keep the plot readable.
        let ymax = all_max.clamp(40.0, 120.0);
        let y = |ms: f32| (1.0 - (ms.min(ymax) / ymax)) * ph;

        for (ms, label) in [(16.7_f32, "60 fps"), (33.3, "30 fps"), (50.0, "20 fps")] {
            if ms > ymax {
                continue;
            }
            let yy = y(ms);
            f.stroke(
                &Path::line(Point::new(left, yy), Point::new(left + pw, yy)),
                Stroke::default().with_color(alpha(MUTED, 0.25)).with_width(1.0),
            );
            f.fill_text(Text {
                content: label.to_string(),
                position: Point::new(2.0, yy - 7.0),
                color: FAINT,
                size: 11.0.into(),
                ..Default::default()
            });
        }
        f.fill_text(Text {
            content: format!("frame time (ms), worst per pixel column · top = {ymax:.0} ms"),
            position: Point::new(left, ph + 6.0),
            color: FAINT,
            size: 11.0.into(),
            ..Default::default()
        });

        let n = pw.max(10.0) as usize;
        let mut series: Vec<(Vec<f32>, Color, f32)> = Vec::new();
        if let Some(b) = &self.base {
            series.push((bucket_max(b, n), alpha(AMBER, 0.75), 1.2));
        }
        series.push((bucket_max(&self.frames, n), ACCENT, 1.4));
        for (pts, c, width) in series {
            if pts.len() < 2 {
                continue;
            }
            let step = pw / (pts.len() - 1) as f32;
            let path = Path::new(|p| {
                p.move_to(Point::new(left, y(pts[0])));
                for (i, v) in pts.iter().enumerate().skip(1) {
                    p.line_to(Point::new(left + i as f32 * step, y(*v)));
                }
            });
            f.stroke(&path, Stroke::default().with_color(c).with_width(width));
        }
        vec![f.into_geometry()]
    }
}
