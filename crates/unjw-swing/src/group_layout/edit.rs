//! Mutable group builders. Each component has a stable record shared by
//! the two axes and size links, including across Container.remove callbacks.
use super::sizes::{SizeError, SpringSizes, check_padding};

#[repr(i32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Edit {
    Group,
    Component,
    Gap,
    Preferred,
    Auto,
    Container,
    Visibility,
    Replace,
    Remove,
    Link,
}
impl Edit {
    pub const ALL: [Self; 10] = [
        Self::Group,
        Self::Component,
        Self::Gap,
        Self::Preferred,
        Self::Auto,
        Self::Container,
        Self::Visibility,
        Self::Replace,
        Self::Remove,
        Self::Link,
    ];
}
#[repr(i32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArgumentError {
    Size = 1,
    NegativePreferred,
    Order,
    Padding,
    ContainerPadding,
    MissingComponent,
    MissingComponents,
    UnknownComponent,
    Axis,
    MissingGroup,
    InvalidAlignment,
    MissingPlacement,
    InvalidPlacement,
}
impl ArgumentError {
    pub const ALL: [Self; 13] = [
        Self::Size,
        Self::NegativePreferred,
        Self::Order,
        Self::Padding,
        Self::ContainerPadding,
        Self::MissingComponent,
        Self::MissingComponents,
        Self::UnknownComponent,
        Self::Axis,
        Self::MissingGroup,
        Self::InvalidAlignment,
        Self::MissingPlacement,
        Self::InvalidPlacement,
    ];
    pub fn message(self) -> &'static str {
        match self {
            Self::Size => SizeError::Invalid.message(),
            Self::NegativePreferred => SizeError::NegativePreferred.message(),
            Self::Order => SizeError::OutOfOrder.message(),
            Self::Padding => SizeError::InvalidPreferredGap.message(),
            Self::ContainerPadding => SizeError::InvalidContainerGap.message(),
            Self::MissingComponent => "Component must be non-null",
            Self::MissingComponents => "Components must be non-null",
            Self::UnknownComponent => "Component must already exist",
            Self::Axis => {
                "Axis must be one of SwingConstants.HORIZONTAL or SwingConstants.VERTICAL"
            }
            Self::MissingGroup => "Group must be non-null",
            Self::InvalidAlignment => "Alignment must be one of:LEADING, TRAILING or CENTER",
            Self::MissingPlacement => "Type must be non-null",
            Self::InvalidPlacement => {
                "Type must be one of LayoutStyle.ComponentPlacement.RELATED or LayoutStyle.ComponentPlacement.UNRELATED"
            }
        }
    }
}
impl From<SizeError> for ArgumentError {
    fn from(e: SizeError) -> Self {
        match e {
            SizeError::Invalid => Self::Size,
            SizeError::NegativePreferred => Self::NegativePreferred,
            SizeError::OutOfOrder => Self::Order,
            SizeError::InvalidPreferredGap => Self::Padding,
            SizeError::InvalidContainerGap => Self::ContainerPadding,
        }
    }
}
pub struct Addition {
    pub kind: Edit,
    pub alignment: i32,
    pub sizes: [i32; 3],
    pub placement: i32,
}
impl Addition {
    pub fn check(
        &self,
        baseline_group: bool,
        source: bool,
        target: bool,
    ) -> Result<(), ArgumentError> {
        use ArgumentError::*;
        if self.alignment == 3 && !baseline_group {
            return Err(InvalidAlignment);
        }
        match self.kind {
            Edit::Group if !source => return Err(MissingGroup),
            Edit::Visibility | Edit::Component if !source => return Err(MissingComponent),
            Edit::Component | Edit::Gap => {
                SpringSizes::new(self.sizes, self.kind == Edit::Component)?;
            }
            Edit::Preferred | Edit::Auto | Edit::Container => {
                if self.kind == Edit::Auto && !matches!(self.placement, 0 | 1) {
                    return Err(InvalidPlacement);
                }
                if self.kind == Edit::Preferred {
                    if self.placement < 0 {
                        return Err(MissingPlacement);
                    }
                    if !source || !target {
                        return Err(MissingComponents);
                    }
                }
                check_padding(self.sizes[1], self.sizes[2], self.kind == Edit::Container)?;
            }
            Edit::Replace if !source || !target => return Err(MissingComponents),
            Edit::Link if !source => return Err(MissingComponents),
            _ => (),
        }
        Ok(())
    }
}

use super::{Alignment, Edges, Group, GroupLayout};
use std::collections::BTreeMap;
/// Component-aware preferred and container gaps must be resolved after both
/// axes are registered. A gap separates siblings that overlap on the other axis.
pub trait Padding {
    type Error;
    type Placement: Copy;
    fn between(
        &mut self,
        a: usize,
        b: usize,
        kind: Option<Self::Placement>,
        direction: i32,
    ) -> Result<i32, Self::Error>;
    fn edge(&mut self, a: usize, direction: i32) -> Result<i32, Self::Error>;
}
use super::GapOrigin;
pub fn padded_span(minimum: i32, pref: i32, max: i32, explicit: bool) -> Group {
    let limit = minimum.max(max);
    let preferred = if explicit {
        pref.clamp(minimum, limit)
    } else {
        pref.max(minimum)
    };
    Group::ResolvedGap(
        [minimum, preferred, limit.max(preferred)],
        GapOrigin::Preferred,
    )
}
pub struct GapSpec<T> {
    pub placement: Option<T>,
    pub pref: i32,
    pub max: i32,
}
impl GroupLayout {
    pub fn resolve_padding<P: Padding>(
        &mut self,
        style: &mut P,
        specs: &[GapSpec<P::Placement>],
        ltr: bool,
    ) -> Result<(), P::Error> {
        self.resolve_padding_for(style, specs, ltr, None)
    }
    pub fn resolve_padding_for<P: Padding>(
        &mut self,
        style: &mut P,
        specs: &[GapSpec<P::Placement>],
        ltr: bool,
        available: Option<[i32; 2]>,
    ) -> Result<(), P::Error> {
        for vertical in [false, true] {
            // Measure without automatic springs first. Unused space beyond
            // a component's maximum already contributes to an edge gap.
            let mut positions = BTreeMap::new();
            let length = available.map(|a| a[vertical as usize]);
            if let Some(span) = length {
                let gaps = std::mem::take(&mut self.auto_create_gaps);
                let container = std::mem::take(&mut self.auto_create_container_gaps);
                if let Ok(axis) = self.axis(vertical) {
                    let size = span.max(axis.sizes[0]).min(axis.sizes[2]);
                    if axis.allocate(0, size, &mut positions).is_err() {
                        positions.clear();
                    }
                }
                self.auto_create_gaps = gaps;
                self.auto_create_container_gaps = container;
            }
            let (root, opposite) = if vertical {
                (&self.vertical, &self.horizontal)
            } else {
                (&self.horizontal, &self.vertical)
            };
            let mut siblings = BTreeMap::new();
            opposite.parallel_groups(&mut siblings);
            let mut root = root.clone();
            let mut visitor = Spacing {
                layout: self,
                style,
                specs,
                siblings,
                positions,
                length,
                near: if vertical {
                    5
                } else if ltr {
                    7
                } else {
                    3
                },
                far: if vertical {
                    5
                } else if ltr {
                    3
                } else {
                    7
                },
            };
            let edges = visitor.resolve(&mut root)?;
            if self.auto_create_container_gaps {
                let mut seq = vec![];
                if !edges.start.is_empty() {
                    seq.push(Group::ResolvedGap(
                        [visitor.edge(&edges.start, true)?; 3],
                        GapOrigin::Container {
                            wrapper: true,
                            leading: true,
                            components: edges.start,
                        },
                    ));
                }
                seq.push(root);
                if !edges.end.is_empty() {
                    seq.push(Group::ResolvedGap(
                        [visitor.edge(&edges.end, false)?; 3],
                        GapOrigin::Container {
                            wrapper: true,
                            leading: false,
                            components: edges.end,
                        },
                    ));
                }
                root = Group::Sequential(seq);
            }
            if vertical {
                self.vertical = root;
            } else {
                self.horizontal = root;
            }
        }
        self.auto_create_gaps = false;
        self.auto_create_container_gaps = false;
        Ok(())
    }
}
struct Spacing<'a, P: Padding> {
    layout: &'a GroupLayout,
    style: &'a mut P,
    specs: &'a [GapSpec<P::Placement>],
    siblings: BTreeMap<usize, usize>,
    positions: BTreeMap<usize, (i32, i32)>,
    length: Option<i32>,
    near: i32,
    far: i32,
}
impl<P: Padding> Spacing<'_, P> {
    fn edge(&mut self, components: &[usize], start: bool) -> Result<i32, P::Error> {
        let mut value = 0;
        for &id in components {
            let existing = match (self.length, self.positions.get(&id)) {
                (Some(span), Some(&(origin, size))) => {
                    if start {
                        origin
                    } else {
                        span.saturating_sub(origin).saturating_sub(size).max(0)
                    }
                }
                _ => 0,
            };
            let gap = self
                .style
                .edge(id, if start { self.near } else { self.far })?;
            value = value.max(gap.saturating_sub(existing));
        }
        Ok(value)
    }
    fn pair(
        &mut self,
        left: &[usize],
        right: &[usize],
        placement: Option<P::Placement>,
    ) -> Result<i32, P::Error> {
        let mut gap = 0;
        for &a in left {
            if let Some(k) = self.siblings.get(&a) {
                for &b in right {
                    if self.siblings.get(&b) == Some(k) {
                        gap = gap.max(self.style.between(a, b, placement, self.far)?);
                    }
                }
            }
        }
        Ok(gap)
    }
    fn origin(&self, left: &[usize], right: &[usize], user: bool) -> GapOrigin {
        let mut pairs = vec![];
        for &a in left {
            if let Some(k) = self.siblings.get(&a) {
                pairs.extend(
                    right
                        .iter()
                        .filter(|b| self.siblings.get(b) == Some(k))
                        .map(|&b| (a, b)),
                );
            }
        }
        GapOrigin::Automatic { user, pairs }
    }
    fn resolve(&mut self, g: &mut Group) -> Result<Edges, P::Error> {
        let mut e = Edges::default();
        match g {
            Group::Component(id) => {
                if self.layout.visible(*id) {
                    e.start.push(*id);
                    e.end.push(*id);
                    e.occupied = true;
                }
            }
            Group::Gap(_) | Group::ResolvedGap(..) | Group::Padding(_) => e.occupied = true,
            Group::Aligned(_, g) | Group::Anchored { group: g, .. } => return self.resolve(g),
            Group::Parallel { children, .. } => {
                for child in children {
                    let v = self.resolve(child)?;
                    e.start.extend(v.start);
                    e.end.extend(v.end);
                    e.occupied |= v.occupied;
                }
            }
            Group::Sequential(children) => {
                let mut pending = None;
                for mut child in std::mem::take(children) {
                    if let Group::Padding(i) = child {
                        pending = self.specs.get(i);
                        continue;
                    }
                    let v = self.resolve(&mut child)?;
                    if v.occupied {
                        if let Some(spec) = pending.take() {
                            let gap = if spec.placement.is_some() {
                                self.pair(&e.end, &v.start, spec.placement)?
                            } else if !e.occupied {
                                self.edge(&v.start, true)?
                            } else {
                                self.edge(&e.end, false)?
                            };
                            let mut padding = padded_span(gap, spec.pref, spec.max, false);
                            if let Group::ResolvedGap(_, origin) = &mut padding {
                                *origin = if spec.placement.is_some() {
                                    self.origin(&e.end, &v.start, true)
                                } else {
                                    GapOrigin::Container {
                                        wrapper: false,
                                        leading: !e.occupied,
                                        components: if e.occupied {
                                            e.end.clone()
                                        } else {
                                            v.start.clone()
                                        },
                                    }
                                };
                            }
                            children.push(padding);
                            e.occupied = true;
                        } else if !e.occupied {
                            e.start = v.start;
                        } else if self.layout.auto_create_gaps {
                            let gap = self.pair(&e.end, &v.start, None)?;
                            if gap > 0 {
                                children.push(Group::ResolvedGap(
                                    [gap; 3],
                                    self.origin(&e.end, &v.start, false),
                                ));
                            }
                        }
                        e.end = v.end;
                        e.occupied = true;
                    }
                    children.push(child);
                }
                if let Some(spec) = pending {
                    let gap = if spec.placement.is_none() {
                        self.edge(&e.end, false)?
                    } else {
                        0
                    };
                    let mut padding = padded_span(gap, spec.pref, spec.max, false);
                    if let Group::ResolvedGap(_, origin) = &mut padding {
                        *origin = if spec.placement.is_some() {
                            self.origin(&e.end, &[], true)
                        } else {
                            GapOrigin::Container {
                                wrapper: false,
                                leading: false,
                                components: e.end.clone(),
                            }
                        };
                    }
                    children.push(padding);
                    e.end.clear();
                }
            }
        }
        Ok(e)
    }
}
pub fn alignment(i: i32) -> Alignment {
    match i {
        1 => Alignment::Trailing,
        2 => Alignment::Center,
        3 => Alignment::Baseline,
        _ => Alignment::Leading,
    }
}
impl Group {
    pub fn needs_baseline(&self) -> bool {
        match self {
            Self::Parallel {
                alignment: Alignment::Baseline,
                ..
            }
            | Self::Aligned(Alignment::Baseline, _) => true,
            Self::Parallel { children, .. } | Self::Sequential(children) => {
                children.iter().any(Self::needs_baseline)
            }
            Self::Aligned(_, child) | Self::Anchored { group: child, .. } => child.needs_baseline(),
            _ => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{LayoutChild, border::Insets, group_layout::BaselineResize, panes::Dimension};
    struct Style(Vec<i32>);
    impl Padding for Style {
        type Error = ();
        type Placement = i32;
        fn between(
            &mut self,
            a: usize,
            b: usize,
            placement: Option<i32>,
            direction: i32,
        ) -> Result<i32, ()> {
            assert_eq!((a, b), (0, 1));
            self.0.push(direction);
            Ok(placement.unwrap_or(5))
        }
        fn edge(&mut self, _: usize, direction: i32) -> Result<i32, ()> {
            self.0.push(direction);
            Ok(7)
        }
    }
    fn model() -> GroupLayout {
        let mut m = GroupLayout::new(
            Group::Sequential(vec![Group::Component(0), Group::Component(1)]),
            Group::parallel(
                Alignment::Baseline,
                vec![Group::Component(0), Group::Component(1)],
            ),
        );
        for id in 0..2 {
            m.children.insert(
                id,
                LayoutChild::new(
                    Dimension::new(8, 7),
                    Dimension::new(10, 10),
                    Dimension::new(12, 20),
                ),
            );
            m.baselines.insert(id, 5 + id as i32 * 2);
        }
        m
    }
    #[test]
    fn gaps_follow_direction_and_use_opposite_axis() {
        let mut m = model();
        m.auto_create_container_gaps = true;
        m.auto_create_gaps = true;
        let mut style = Style(vec![]);
        m.resolve_padding(&mut style, &[], false).unwrap();
        assert_eq!(style.0, [7, 3, 7, 5, 5, 5, 5]);
        assert_eq!(
            m.sizes(Insets::default()).unwrap()[1],
            Dimension::new(39, 26)
        );
    }
    #[test]
    fn bottom_anchor_tracks_descent() {
        let mut m = model();
        m.resize_behavior.insert(0, BaselineResize::Descent);
        let r = m
            .layout(Dimension::new(20, 15), Insets::default(), true)
            .unwrap();
        // Mixed resize policies infer a top anchor. An explicit bottom
        // anchor moves the baseline instead, preserving the lower edge.
        assert_eq!((r[&0].y, r[&0].height), (0, 12));
        assert_eq!((r[&1].y, r[&1].height), (0, 10));
        m.vertical = Group::Anchored {
            top: false,
            group: Box::new(m.vertical),
        };
        let r = m
            .layout(Dimension::new(20, 15), Insets::default(), true)
            .unwrap();
        assert_eq!((r[&0].y, r[&0].height), (0, 15));
        assert_eq!((r[&1].y, r[&1].height), (3, 10));
    }
}
