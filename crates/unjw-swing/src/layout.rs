//! SizeRequirements used by BoxLayout and OverlayLayout.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SizeRequirements {
    pub minimum: i32,
    pub preferred: i32,
    pub maximum: i32,
    pub alignment: f32,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Allocation {
    pub offset: i32,
    pub span: i32,
}

impl SizeRequirements {
    pub fn new(minimum: i32, preferred: i32, maximum: i32, alignment: f32) -> Self {
        Self {
            minimum,
            preferred,
            maximum,
            alignment: alignment.clamp(0., 1.),
        }
    }
    pub fn tiled(children: &[Self]) -> Self {
        children.iter().fold(Self::new(0, 0, 0, 0.5), |total, c| {
            Self::new(
                total.minimum.saturating_add(c.minimum),
                total.preferred.saturating_add(c.preferred),
                total.maximum.saturating_add(c.maximum),
                0.5,
            )
        })
    }
    pub fn aligned(children: &[Self]) -> Self {
        let mut before = [0; 3];
        let mut after = [0; 3];
        for c in children {
            for (i, size) in [c.minimum, c.preferred, c.maximum].into_iter().enumerate() {
                let ascent = (size as f32 * c.alignment) as i32;
                before[i] = before[i].max(ascent);
                after[i] = after[i].max(size - ascent);
            }
        }
        let size = |i: usize| before[i].saturating_add(after[i]);
        Self::new(
            size(0),
            size(1),
            size(2),
            if size(0) > 0 {
                before[0] as f32 / size(0) as f32
            } else {
                0.
            },
        )
    }
    pub fn aligned_positions(
        &self,
        allocated: i32,
        children: &[Self],
        normal: bool,
    ) -> Vec<Allocation> {
        let ascent = |size: i32, a: f32| (size as f32 * if normal { a } else { 1. - a }) as i32;
        let leading = ascent(allocated, self.alignment);
        children
            .iter()
            .map(|c| {
                let max = ascent(c.maximum, c.alignment);
                let a = leading.min(max);
                let b = (allocated - leading).min(c.maximum - max);
                Allocation {
                    offset: leading - a,
                    span: a.saturating_add(b),
                }
            })
            .collect()
    }
    pub fn tiled_positions(allocated: i32, children: &[Self], forward: bool) -> Vec<Allocation> {
        // Keep the aggregate wider than the individual requests.
        let preferred: i64 = children.iter().map(|c| i64::from(c.preferred)).sum();
        let delta = i64::from(allocated) - preferred;
        let play = |c: &Self| {
            if delta < 0 {
                c.preferred - c.minimum
            } else {
                c.maximum - c.preferred
            }
        };
        let available: i64 = children.iter().map(|c| i64::from(play(c))).sum();
        let factor = if available == 0 {
            0.
        } else {
            delta.abs().min(available) as f32 / available as f32
        };
        let mut pos = if forward { 0 } else { allocated };
        children
            .iter()
            .map(|c| {
                let adjustment = factor * play(c) as f32;
                let span = if delta < 0 {
                    (c.preferred as f32 - adjustment) as i32
                } else {
                    c.preferred.saturating_add(adjustment as i32)
                };
                let offset = if forward { pos } else { pos - span };
                pos = if forward {
                    pos.saturating_add(span)
                } else {
                    offset.max(0)
                };
                Allocation { offset, span }
            })
            .collect()
    }
}
