//! Paint a built-in Nimbus Painter or Icon into a transparent ARGB tile.
//! The guest subsequently draws that tile through its public Graphics object.
use super::*;
use crate::plaf::synth::{Region, SynthStyle};
struct Pixels<'a> {
    argb: &'a mut [u32],
    size: Dimension,
}
fn over(source: u32, target: u32) -> u32 {
    let source_alpha = source >> 24;
    if source_alpha == 255 || target >> 24 == 0 {
        return source;
    }
    if source_alpha == 0 {
        return target;
    }
    let remaining = ((target >> 24) * (255 - source_alpha) + 127) / 255;
    let alpha = source_alpha + remaining;
    let mut pixel = alpha << 24;
    for shift in [0, 8, 16] {
        let value =
            ((source >> shift) & 255) * source_alpha + ((target >> shift) & 255) * remaining;
        pixel |= ((value + alpha / 2) / alpha) << shift;
    }
    pixel
}
impl Graphics for Pixels<'_> {
    fn fill(&mut self, color: u32, r: Rectangle) {
        let x = r.x.clamp(0, self.size.width) as usize;
        let right = r.x.saturating_add(r.width).clamp(0, self.size.width) as usize;
        if right <= x {
            return;
        }
        for y in r.y.max(0)..r.y.saturating_add(r.height).min(self.size.height) {
            let row = y as usize * self.size.width as usize;
            let pixels = &mut self.argb[row + x..row + right];
            if color >> 24 == 255 {
                pixels.fill(color);
            } else {
                for p in pixels {
                    *p = over(color, *p)
                }
            }
        }
    }
    // Raster converts every path, ellipse, and stroke into horizontal spans.
    fn line(&mut self, _: u32, _: i32, _: i32, _: i32, _: i32) {
        unreachable!("non-rasterized Nimbus line")
    }
    fn stroke(&mut self, _: u32, _: Rectangle, _: f32, _: i32) {
        unreachable!("non-rasterized Nimbus stroke")
    }
    fn tile(&mut self, _: usize, _: Rectangle, _: (i32, i32)) {
        unreachable!("nested tile")
    }
    fn exclude(&mut self, _: Rectangle) {
        unreachable!("unexpected Nimbus clip")
    }
    fn restore_clip(&mut self) {
        unreachable!("unexpected Nimbus clip")
    }
    fn label(&mut self, _: &str, _: u32, _: Rectangle) {
        unreachable!("unexpected Nimbus label")
    }
}
impl NimbusDefaults {
    pub fn icon_size(id: usize) -> Option<Dimension> {
        Self::standard().icons.get(id).map(|ic| ic.size)
    }
    pub fn render(
        argb: &mut [u32],
        id: i32,
        size: Dimension,
        state: u32,
        background: Option<u32>,
        scale: f32,
    ) -> bool {
        if size.width <= 0
            || size.height <= 0
            || size.width.checked_mul(size.height).map(|n| n as usize) != Some(argb.len())
        {
            return false;
        }
        let bounds = Rectangle::new(0, 0, size.width, size.height);
        let mut target = Pixels { argb, size };
        if id < 0 {
            let Some(icon) = Self::standard().icons.get((!id) as usize) else {
                return false;
            };
            let mut component = JComponent::default();
            component.background = background;
            let ctx = SynthContext {
                component: &component,
                region: Region::new(icon.prefix),
                style: &SynthStyle::default(),
                state,
            };
            icon.paint_with(
                &SynthPainterImpl {
                    scale,
                    ..SynthPainterImpl::default()
                },
                &ctx,
                &mut target,
                bounds,
            );
            return true;
        }
        let Some(spec) = Self::standard().painters.get(id as usize) else {
            return false;
        };
        let mut raster = Raster::new(&mut target, bounds);
        let geometry = AbstractRegionPainter::prepare(&spec.ctx, size, scale);
        spec.draw(
            &mut Canvas {
                geometry: &geometry,
                graphics: &mut raster,
                defaults: &mut defaults(),
            },
            background,
        )
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn background_and_icon() {
        let mut data = defaults();
        let Some(Value::Painter(id)) = data.get("Button[Enabled].backgroundPainter") else {
            panic!("expected button painter")
        };
        let mut pixels = vec![0; 32 * 20];
        assert!(NimbusDefaults::render(
            &mut pixels,
            id as i32,
            Dimension::new(32, 20),
            1,
            None,
            1.0
        ));
        assert_ne!(pixels[10 * 32 + 16] >> 24, 0);
        let Some(Value::Icon(icon)) = data.get("CheckBox.icon") else {
            panic!("expected checkbox icon")
        };
        assert_eq!(
            NimbusDefaults::icon_size(icon),
            Some(Dimension::new(18, 18))
        );
        let mut pixels = vec![0; 18 * 18];
        assert!(NimbusDefaults::render(
            &mut pixels,
            !(icon as i32),
            Dimension::new(18, 18),
            1,
            None,
            1.0
        ));
        assert!(pixels.iter().any(|&p| p != 0));
        assert_eq!(over(0x80ff0000, 0xff0000ff), 0xff80007f);
    }
}
