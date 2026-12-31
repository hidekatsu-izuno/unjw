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
            alignment: validate_alignment(alignment),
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

use crate::{Rectangle, border::Insets, panes::Dimension};
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LayoutChild {
    pub x: SizeRequirements,
    pub y: SizeRequirements,
    pub visible: bool,
}
impl LayoutChild {
    pub fn new(min: Dimension, pref: Dimension, max: Dimension) -> Self {
        Self {
            x: SizeRequirements::new(min.width, pref.width, max.width, 0.5),
            y: SizeRequirements::new(min.height, pref.height, max.height, 0.5),
            visible: true,
        }
    }
    pub fn change_shape(&mut self, min: Dimension, pref: Dimension, max: Dimension) {
        let mut shape = Self::new(min, pref, max);
        shape.x.alignment = self.x.alignment;
        shape.y.alignment = self.y.alignment;
        shape.visible = self.visible;
        *self = shape;
    }
    pub fn rigid_area(d: Dimension) -> Self {
        Self::new(d, d, d)
    }
    pub fn horizontal_strut(width: i32) -> Self {
        let d = Dimension::new(width, 0);
        Self::new(d, d, Dimension::new(width, 32767))
    }
    pub fn vertical_strut(height: i32) -> Self {
        let d = Dimension::new(0, height);
        Self::new(d, d, Dimension::new(32767, height))
    }
    pub fn glue() -> Self {
        Self::new(
            Default::default(),
            Default::default(),
            Dimension::new(32767, 32767),
        )
    }
    pub fn horizontal_glue() -> Self {
        Self::vertical_strut(0)
    }
    pub fn vertical_glue() -> Self {
        Self::horizontal_strut(0)
    }
}
pub type Filler = LayoutChild;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Axis {
    X,
    Y,
    Line,
    Page,
}
pub struct BoxLayout {
    pub axis: Axis,
}
pub struct OverlayLayout;
pub struct LayoutRequests {
    pub x: SizeRequirements,
    pub y: SizeRequirements,
    children: [Vec<SizeRequirements>; 2],
    tiled: [bool; 2],
    ltr: bool,
}
impl LayoutRequests {
    fn new(children: &[LayoutChild], tiled: [bool; 2], ltr: bool) -> Self {
        let requests = std::array::from_fn(|i| {
            children
                .iter()
                .map(|c| {
                    let r = if i == 0 { c.x } else { c.y };
                    if c.visible || !tiled.contains(&true) {
                        r
                    } else {
                        SizeRequirements::new(0, 0, 0, r.alignment)
                    }
                })
                .collect::<Vec<_>>()
        });
        let total = |i: usize| {
            if tiled[i] {
                SizeRequirements::tiled(&requests[i])
            } else {
                SizeRequirements::aligned(&requests[i])
            }
        };
        Self {
            x: total(0),
            y: total(1),
            children: requests,
            tiled,
            ltr,
        }
    }
    pub fn sizes(&self, insets: Insets) -> [Dimension; 3] {
        let add = |w: i32, h: i32| {
            Dimension::new(
                w.saturating_add(insets.left).saturating_add(insets.right),
                h.saturating_add(insets.top).saturating_add(insets.bottom),
            )
        };
        [
            add(self.x.minimum, self.y.minimum),
            add(self.x.preferred, self.y.preferred),
            add(self.x.maximum, self.y.maximum),
        ]
    }
    pub fn layout(&self, size: Dimension, insets: Insets) -> Vec<Rectangle> {
        let r = insets.interior(Rectangle::new(0, 0, size.width, size.height));
        let allocate = |i: usize, total: SizeRequirements, span, ltr| {
            if self.tiled[i] {
                SizeRequirements::tiled_positions(span, &self.children[i], ltr)
            } else {
                total.aligned_positions(span, &self.children[i], ltr)
            }
        };
        let x = allocate(0, self.x, r.width, self.ltr);
        let y = allocate(1, self.y, r.height, true);
        x.into_iter()
            .zip(y)
            .map(|(x, y)| {
                Rectangle::new(
                    r.x.saturating_add(x.offset),
                    r.y.saturating_add(y.offset),
                    x.span,
                    y.span,
                )
            })
            .collect()
    }
}
impl BoxLayout {
    pub fn requests(
        &self,
        children: &[LayoutChild],
        horizontal: bool,
        left_to_right: bool,
    ) -> LayoutRequests {
        let x = match self.axis {
            Axis::X => true,
            Axis::Y => false,
            Axis::Line => horizontal,
            Axis::Page => !horizontal,
        };
        LayoutRequests::new(
            children,
            [x, !x],
            left_to_right || matches!(self.axis, Axis::X | Axis::Y),
        )
    }
}
impl OverlayLayout {
    pub fn requests(&self, children: &[LayoutChild]) -> LayoutRequests {
        LayoutRequests::new(children, [false, false], true)
    }
}
pub struct SwingBox<T> {
    pub layout: BoxLayout,
    pub children: Vec<(T, LayoutChild)>,
}
impl<T> SwingBox<T> {
    pub fn new(axis: Axis) -> Self {
        Self {
            layout: BoxLayout { axis },
            children: Vec::new(),
        }
    }
    pub fn layout_container(
        &self,
        size: Dimension,
        insets: Insets,
        horizontal: bool,
        ltr: bool,
    ) -> Vec<Rectangle> {
        let children: Vec<_> = self.children.iter().map(|c| c.1).collect();
        self.layout
            .requests(&children, horizontal, ltr)
            .layout(size, insets)
    }
}

impl<T> SwingBox<T> {
    pub fn horizontal_box() -> Self {
        Self::new(Axis::X)
    }
    pub fn vertical_box() -> Self {
        Self::new(Axis::Y)
    }
}

impl crate::controls::JComponent {
    pub fn set_preferred_size(&mut self, size: Option<Dimension>) {
        let old = std::mem::replace(&mut self.preferred_size, size);
        if old != size {
            self.changed("preferredSize", old, size);
            self.revalidate()
        }
    }
    pub fn set_minimum_size(&mut self, size: Option<Dimension>) {
        let old = std::mem::replace(&mut self.minimum_size, size);
        if old != size {
            self.changed("minimumSize", old, size);
            self.revalidate()
        }
    }
    pub fn set_maximum_size(&mut self, size: Option<Dimension>) {
        let old = std::mem::replace(&mut self.maximum_size, size);
        if old != size {
            self.changed("maximumSize", old, size);
            self.revalidate()
        }
    }
    pub fn set_alignment_x(&mut self, alignment: f32) {
        let new = validate_alignment(alignment);
        let old = self.alignment_x.replace(new).unwrap_or(0.5);
        if old != new {
            self.changed("alignmentX", Some(old), Some(new))
        }
    }
    pub fn set_alignment_y(&mut self, alignment: f32) {
        let new = validate_alignment(alignment);
        let old = self.alignment_y.replace(new).unwrap_or(0.5);
        if old != new {
            self.changed("alignmentY", Some(old), Some(new))
        }
    }
    /// The host supplies the container's size and alignment requests for
    /// values that neither the application nor the installed UI specifies.
    pub fn layout_child<C: crate::plaf::Component>(
        &self,
        c: &C,
        ui: &dyn crate::plaf::ComponentUI<C>,
        fallback: LayoutChild,
    ) -> LayoutChild {
        let minimum = self
            .minimum_size
            .or_else(|| ui.minimum_size(c))
            .unwrap_or_else(|| Dimension::new(fallback.x.minimum, fallback.y.minimum));
        let preferred = self
            .preferred_size
            .or_else(|| ui.preferred_size(c))
            .unwrap_or_else(|| Dimension::new(fallback.x.preferred, fallback.y.preferred));
        let maximum = self
            .maximum_size
            .or_else(|| ui.maximum_size(c))
            .unwrap_or_else(|| Dimension::new(fallback.x.maximum, fallback.y.maximum));
        let mut child = LayoutChild::new(minimum, preferred, maximum);
        child.x.alignment = self.alignment_x.unwrap_or(fallback.x.alignment);
        child.y.alignment = self.alignment_y.unwrap_or(fallback.y.alignment);
        child.visible = fallback.visible;
        child
    }
}

/// AWT's container getter also returns any explicit application size.
/// Only consult the delegate if that property has not been set. Keep both
/// callbacks lazy because an application layout manager can re-enter Swing.
pub fn component_size<C, D, E>(
    context: &mut C,
    explicit: bool,
    measure: impl FnOnce(&mut C) -> Result<Option<D>, E>,
    container: impl FnOnce(&mut C) -> Result<Option<D>, E>,
) -> Result<Option<D>, E> {
    if !explicit && let Some(size) = measure(context)? {
        return Ok(Some(size));
    }
    container(context)
}

/// Swing accepts NaN and preserves signed zero.
pub fn validate_alignment(value: f32) -> f32 {
    value.clamp(0., 1.)
}

/// Collect the same child requests for a box or an overlay, observing
/// application overrides in minimum, preferred, maximum and alignment order.
pub fn layout_child<H, V: Copy, E>(
    host: &mut H,
    child: V,
    overlay: bool,
    visible: impl FnOnce(&mut H, V) -> Result<bool, E>,
    size: impl Fn(&mut H, V, usize) -> Result<Dimension, E>,
    alignment: impl Fn(&mut H, V, bool) -> Result<f32, E>,
) -> Result<LayoutChild, E> {
    let shown = overlay || visible(host, child)?;
    let mut sizes = [Dimension::default(); 3];
    if shown {
        for (i, d) in sizes.iter_mut().enumerate() {
            *d = size(host, child, i)?;
        }
    }
    let mut request = LayoutChild::new(sizes[0], sizes[1], sizes[2]);
    request.visible = shown;
    request.x.alignment = validate_alignment(alignment(host, child, false)?);
    request.y.alignment = validate_alignment(alignment(host, child, true)?);
    Ok(request)
}
