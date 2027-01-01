//! GroupLayout resolves independent horizontal and vertical spring trees.
mod description;
pub mod edit;
pub mod sizes;
use crate::{LayoutChild, Rectangle, SizeRequirements, border::Insets, panes::Dimension};
use std::collections::BTreeMap;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ComponentPlacement {
    Related,
    Unrelated,
    Indent,
}
pub trait LayoutStyle {
    fn preferred_gap(&self, placement: ComponentPlacement, horizontal: bool, indent: i32) -> i32;
    fn container_gap(&self, horizontal: bool) -> i32;
}
pub struct DefaultLayoutStyle;
impl LayoutStyle for DefaultLayoutStyle {
    fn preferred_gap(&self, placement: ComponentPlacement, horizontal: bool, indent: i32) -> i32 {
        match placement {
            ComponentPlacement::Indent if horizontal && indent > 0 => indent,
            ComponentPlacement::Unrelated => 12,
            _ => 6,
        }
    }
    fn container_gap(&self, _: bool) -> i32 {
        6
    }
}
/// Information used to align the visible content of adjacent controls.
#[derive(Default, Clone, Copy, PartialEq, Eq, Debug)]
pub enum GapKind {
    #[default]
    Other,
    Label,
    Toggle,
    Check,
    Radio,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct GapComponent {
    pub kind: GapKind,
    pub insets: Insets,
    pub border_hidden: bool,
    pub icon_width: i32,
    pub icon_gap: i32,
    pub alignment: i32,
    pub rtl: bool,
}
impl GapComponent {
    fn edge(self, position: i32) -> i32 {
        match position {
            1 => self.insets.top,
            3 => self.insets.right,
            5 => self.insets.bottom,
            7 => self.insets.left,
            _ => 0,
        }
    }
    fn button_gap(self, position: i32) -> i32 {
        if self.border_hidden && matches!(self.kind, GapKind::Check | GapKind::Radio) {
            self.edge(position)
        } else {
            0
        }
    }
    fn indent(self, position: i32) -> i32 {
        let aligned = matches!(
            (position, self.rtl, self.alignment),
            (7, false, 2 | 10) | (7, true, 11) | (3, false, 4 | 11) | (3, true, 10)
        );
        if aligned && matches!(self.kind, GapKind::Check | GapKind::Radio) {
            self.edge(position)
                .wrapping_add(self.icon_width)
                .wrapping_add(self.icon_gap)
        } else {
            0
        }
    }
}
pub fn component_gap(
    metal: bool,
    source: GapComponent,
    target: Option<GapComponent>,
    placement: ComponentPlacement,
    position: i32,
    same_group: bool,
) -> Option<i32> {
    use ComponentPlacement::*;
    if !matches!(position, 1 | 3 | 5 | 7) {
        return None;
    }
    let horizontal = matches!(position, 3 | 7);
    let Some(target) = target else {
        return Some(if metal {
            (12i32.wrapping_sub(source.button_gap(position))).max(0)
        } else {
            DefaultLayoutStyle.container_gap(horizontal)
        });
    };
    let indent = if horizontal && placement == Indent {
        source.indent(position)
    } else {
        0
    };
    if !metal {
        return Some(DefaultLayoutStyle.preferred_gap(placement, horizontal, indent));
    }
    if horizontal && placement == Indent {
        return Some(if indent > 0 { indent } else { 12 });
    }
    if placement != Unrelated && source.kind == GapKind::Toggle && target.kind == GapKind::Toggle {
        return Some(if same_group { 2 } else { 6 });
    }
    let mut gap: i32 = if placement == Unrelated { 12 } else { 6 };
    if horizontal && ((source.kind == GapKind::Label) ^ (target.kind == GapKind::Label)) {
        gap += 6;
    }
    gap = gap.wrapping_sub(source.button_gap(position));
    if gap > 0 {
        gap = gap.wrapping_sub(target.button_gap((position + 3) % 8 + 1));
    }
    Some(gap.max(0))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Alignment {
    Leading,
    Trailing,
    Center,
    Baseline,
}
#[derive(Debug, Clone)]
pub enum GapOrigin {
    Preferred,
    Automatic {
        user: bool,
        pairs: Vec<(usize, usize)>,
    },
    Container {
        wrapper: bool,
        leading: bool,
        components: Vec<usize>,
    },
}
#[derive(Clone)]
pub enum Group {
    Component(usize),
    Gap([i32; 3]),
    ResolvedGap([i32; 3], GapOrigin),
    /// Index of a gap to resolve using GroupLayout::resolve_padding.
    Padding(usize),
    Sequential(Vec<Group>),
    Parallel {
        alignment: Alignment,
        resizable: bool,
        children: Vec<Group>,
    },
    Aligned(Alignment, Box<Group>),
    Anchored {
        top: bool,
        group: Box<Group>,
    },
}
impl Group {
    pub fn fixed_gap(size: i32) -> Self {
        Self::Gap([size; 3])
    }
    pub fn parallel(alignment: Alignment, children: Vec<Self>) -> Self {
        Self::Parallel {
            alignment,
            resizable: true,
            children,
        }
    }
    pub fn aligned(self, alignment: Alignment) -> Self {
        Self::Aligned(alignment, Box::new(self))
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LayoutError {
    MissingComponent(usize),
    DuplicateComponent(usize),
    MissingAxis(usize),
    InvalidGap,
    HorizontalBaseline,
}
pub struct GroupLayout {
    pub horizontal: Group,
    pub vertical: Group,
    pub children: BTreeMap<usize, LayoutChild>,
    pub baselines: BTreeMap<usize, i32>,
    pub resize_behavior: BTreeMap<usize, BaselineResize>,
    pub honors_visibility: bool,
    pub component_visibility: BTreeMap<usize, bool>,
    pub auto_create_gaps: bool,
    pub auto_create_container_gaps: bool,
    pub style: Box<dyn LayoutStyle>,
    links: [Vec<Vec<usize>>; 2],
}
impl GroupLayout {
    pub fn new(horizontal: Group, vertical: Group) -> Self {
        Self {
            horizontal,
            vertical,
            children: Default::default(),
            baselines: Default::default(),
            resize_behavior: Default::default(),
            honors_visibility: true,
            component_visibility: Default::default(),
            auto_create_gaps: false,
            auto_create_container_gaps: false,
            style: Box::new(DefaultLayoutStyle),
            links: Default::default(),
        }
    }
    pub fn link_size(&mut self, horizontal: bool, ids: &[usize]) {
        let links = &mut self.links[usize::from(!horizontal)];
        let mut combined = ids.to_vec();
        links.retain(|group| {
            if group.iter().any(|c| ids.contains(c)) {
                combined.extend(group);
                false
            } else {
                true
            }
        });
        combined.sort_unstable();
        combined.dedup();
        links.push(combined)
    }
    pub fn visible(&self, id: usize) -> bool {
        !self
            .component_visibility
            .get(&id)
            .copied()
            .unwrap_or(self.honors_visibility)
            || self.children.get(&id).is_some_and(|c| c.visible)
    }
    fn axis(&self, vertical: bool) -> Result<Measured, LayoutError> {
        let mut spans = BTreeMap::new();
        for (&id, c) in &self.children {
            let SizeRequirements {
                minimum,
                preferred,
                maximum,
                ..
            } = if vertical { c.y } else { c.x };
            let sizes = if !self.visible(id) {
                [0; 3]
            } else {
                [minimum, preferred, maximum]
            };
            spans.insert(id, sizes);
        }
        for group in &self.links[vertical as usize] {
            let width = group
                .iter()
                .filter_map(|id| spans.get(id))
                .map(|s| s[1])
                .max()
                .unwrap_or(0);
            for id in group {
                if let Some(s) = spans.get_mut(id) {
                    if self.visible(*id) {
                        *s = [width; 3]
                    }
                }
            }
        }
        let group = if vertical {
            &self.vertical
        } else {
            &self.horizontal
        };
        let mut seen = BTreeMap::new();
        group.visit(&mut |id| *seen.entry(id).or_insert(0usize) += 1);
        for id in self.children.keys() {
            match seen.get(id) {
                None => return Err(LayoutError::MissingAxis(*id)),
                Some(1) => (),
                _ => return Err(LayoutError::DuplicateComponent(*id)),
            }
        }
        if !self.auto_create_gaps && !self.auto_create_container_gaps {
            return Measured::measure(group, vertical, &spans, self);
        }
        let mut siblings = BTreeMap::new();
        if self.auto_create_gaps {
            let opposite = if vertical {
                &self.horizontal
            } else {
                &self.vertical
            };
            opposite.parallel_groups(&mut siblings);
        }
        let mut root = group.clone();
        let edges = root.insert_gaps(self, &siblings, !vertical);
        if self.auto_create_container_gaps {
            let gap = Group::fixed_gap(self.style.container_gap(!vertical));
            let mut seq = vec![];
            if !edges.start.is_empty() {
                seq.push(gap.clone())
            }
            seq.push(root);
            if !edges.end.is_empty() {
                seq.push(gap)
            }
            root = Group::Sequential(seq)
        }
        Measured::measure(&root, vertical, &spans, self)
    }
    pub fn sizes(&self, insets: Insets) -> Result<[Dimension; 3], LayoutError> {
        let x = self.axis(false)?.sizes;
        let y = self.axis(true)?.sizes;
        Ok(std::array::from_fn(|i| {
            Dimension::new(
                x[i].saturating_add(insets.left)
                    .saturating_add(insets.right),
                y[i].saturating_add(insets.top)
                    .saturating_add(insets.bottom),
            )
        }))
    }
    pub fn layout(
        &self,
        size: Dimension,
        insets: Insets,
        ltr: bool,
    ) -> Result<BTreeMap<usize, Rectangle>, LayoutError> {
        let r = insets.interior(Rectangle::new(0, 0, size.width, size.height));
        let mut x = BTreeMap::new();
        let mut y = BTreeMap::new();
        // The application group is a child of an implicit sequential group.
        for (vertical, available, out) in [(false, r.width, &mut x), (true, r.height, &mut y)] {
            let axis = self.axis(vertical)?;
            let size = available.max(axis.sizes[0]).min(axis.sizes[2]);
            axis.allocate(0, size, out)?;
        }
        let mut result = BTreeMap::new();
        for &id in self.children.keys() {
            let &(left, w) = x.get(&id).ok_or(LayoutError::MissingAxis(id))?;
            let &(top, h) = y.get(&id).ok_or(LayoutError::MissingAxis(id))?;
            result.insert(
                id,
                Rectangle::new(
                    r.x + if ltr { left } else { r.width - left - w },
                    r.y + top,
                    w,
                    h,
                ),
            );
        }
        Ok(result)
    }
}
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub enum BaselineResize {
    Ascent,
    Descent,
    #[default]
    Other,
}
struct Measured {
    gap: bool,
    gap_origin: Option<GapOrigin>,
    resize: BaselineResize,
    descent: i32,
    top: bool,
    sizes: [i32; 3],
    id: Option<usize>,
    alignment: Option<Alignment>,
    baseline: Option<i32>,
    parallel: Option<Alignment>,
    children: Vec<Self>,
}
impl Measured {
    fn measure(
        group: &Group,
        vertical: bool,
        spans: &BTreeMap<usize, [i32; 3]>,
        layout: &GroupLayout,
    ) -> Result<Self, LayoutError> {
        use LayoutError::*;
        let mut m = Self {
            gap: matches!(group, Group::Gap(_) | Group::ResolvedGap(..)),
            gap_origin: if let Group::ResolvedGap(_, origin) = group {
                Some(origin.clone())
            } else {
                None
            },
            sizes: [0; 3],
            id: None,
            alignment: None,
            baseline: None,
            resize: BaselineResize::Other,
            descent: 0,
            top: true,
            parallel: None,
            children: vec![],
        };
        match group {
            Group::Component(id) => {
                m.id = Some(*id);
                m.sizes = *spans.get(id).ok_or(MissingComponent(*id))?;
                if vertical && m.sizes[1] > 0 {
                    m.resize = layout.resize_behavior.get(id).copied().unwrap_or_default();
                    m.baseline = layout.baselines.get(id).copied().filter(|b| *b >= 0)
                }
            }
            Group::Anchored { top, group } => {
                m = Self::measure(group, vertical, spans, layout)?;
                if let Group::Parallel { resizable, .. } = group.as_ref() {
                    m.measure_baseline(Some(*top), *resizable);
                }
            }
            Group::Padding(_) => return Err(InvalidGap),
            Group::Gap(sizes) | Group::ResolvedGap(sizes, _) => {
                if sizes[0] < 0 || sizes[0] > sizes[1] || sizes[1] > sizes[2] {
                    return Err(InvalidGap);
                }
                m.sizes = *sizes
            }
            Group::Aligned(a, child) => {
                if !vertical && *a == Alignment::Baseline {
                    return Err(HorizontalBaseline);
                }
                m = Self::measure(child, vertical, spans, layout)?;
                m.alignment = Some(*a)
            }
            Group::Sequential(children) | Group::Parallel { children, .. } => {
                let mut resizable = true;
                if let Group::Parallel {
                    alignment,
                    resizable: r,
                    ..
                } = group
                {
                    if !vertical && *alignment == Alignment::Baseline {
                        return Err(HorizontalBaseline);
                    }
                    m.parallel = Some(*alignment);
                    resizable = *r;
                }
                let mut offset = 0i32;
                for g in children {
                    let child = Self::measure(g, vertical, spans, layout)?;
                    for i in 0..3 {
                        m.sizes[i] = if m.parallel.is_some() {
                            m.sizes[i].max(child.sizes[i])
                        } else {
                            m.sizes[i].saturating_add(child.sizes[i]).min(i32::MAX >> 1)
                        }
                    }
                    if m.parallel.is_none() && child.alignment == Some(Alignment::Baseline) {
                        m.baseline = child.baseline.map(|b| offset.saturating_add(b));
                        m.resize = child.resize;
                    }
                    offset = offset.saturating_add(child.sizes[1]);
                    m.children.push(child)
                }
                if m.parallel == Some(Alignment::Baseline) {
                    m.measure_baseline(None, resizable);
                } else if !resizable {
                    m.sizes = [m.sizes[1]; 3]
                }
            }
        }
        Ok(m)
    }
    fn aligned_baseline(&self) -> Option<i32> {
        if self.alignment.is_none() || self.alignment == Some(Alignment::Baseline) {
            self.baseline
        } else {
            None
        }
    }
    fn measure_baseline(&mut self, anchor: Option<bool>, resizable: bool) {
        use BaselineResize::*;
        let (mut ascent, mut descent) = (0, 0);
        let mut other = [0; 3];
        let mut behavior = None;
        for c in &self.children {
            if let Some(b) = c.aligned_baseline() {
                ascent = ascent.max(b);
                descent = descent.max(c.sizes[1] - b);
                if c.sizes[0] != c.sizes[2] {
                    behavior = Some(if behavior.is_some_and(|r| r != c.resize) {
                        Ascent
                    } else {
                        c.resize
                    });
                }
            } else {
                for (limit, n) in other.iter_mut().zip(c.sizes) {
                    *limit = (*limit).max(n);
                }
            }
        }
        self.top = anchor.unwrap_or(behavior != Some(Descent));
        self.resize = if self.children.len() == 1 {
            self.children[0].resize
        } else if self.top {
            Ascent
        } else {
            Descent
        };
        self.baseline = Some(ascent);
        self.descent = descent;
        let (mut a, mut d) = if self.top { (ascent, 0) } else { (0, descent) };
        let (mut max_a, mut max_d) = (ascent, descent);
        for c in &self.children {
            let Some(b) = c.aligned_baseline() else {
                continue;
            };
            let [min, pref, max] = c.sizes;
            match (c.resize, self.top) {
                (Ascent, true) => {
                    d = d.max(min - b);
                    max_d = max_d.max(max - b);
                }
                (Descent, false) => {
                    a = a.max(b - (pref - min));
                    max_a = max_a.max((max - pref).saturating_add(b));
                }
                _ => {
                    a = a.max(b);
                    d = d.max(pref - b);
                }
            }
        }
        let pref = other[1].max(ascent.saturating_add(descent));
        self.sizes = if resizable {
            [
                other[0].max(a.saturating_add(d)),
                pref,
                other[2].max(max_a.saturating_add(max_d)),
            ]
        } else {
            [pref; 3]
        };
    }
    fn distribute(&self, size: i32) -> Vec<i32> {
        let mut result: Vec<_> = self.children.iter().map(|c| c.sizes[1]).collect();
        let shrink = size < self.sizes[1];
        let mut remaining = size.abs_diff(self.sizes[1]);
        let mut capacities: Vec<_> = self
            .children
            .iter()
            .enumerate()
            .filter_map(|(i, c)| {
                let cap = c.sizes[1].abs_diff(c.sizes[if shrink { 0 } else { 2 }]);
                (cap > 0).then_some((cap, i))
            })
            .collect();
        capacities.sort_by_key(|p| p.0);
        let mut count = capacities.len() as u32;
        if count == 0 {
            return result;
        }
        let mut share = remaining / count;
        for (cap, i) in capacities {
            if count == 1 {
                share = remaining
            }
            let delta = share.min(cap);
            remaining -= delta;
            count -= 1;
            if delta < share && count > 0 {
                share = remaining / count
            }
            if shrink {
                result[i] -= delta as i32
            } else {
                result[i] += delta as i32
            }
        }
        result
    }
    fn allocate(
        &self,
        origin: i32,
        size: i32,
        out: &mut BTreeMap<usize, (i32, i32)>,
    ) -> Result<(), LayoutError> {
        if let Some(id) = self.id {
            if out.insert(id, (origin, size)).is_some() {
                return Err(LayoutError::DuplicateComponent(id));
            }
        } else if let Some(default) = self.parallel {
            for c in &self.children {
                if default == Alignment::Baseline
                    && let Some(b) = c.aligned_baseline()
                {
                    let ascent = if self.top {
                        self.baseline.unwrap_or(0)
                    } else {
                        size - self.descent
                    };
                    let descent = c.sizes[1] - b;
                    let (offset, height) = match c.resize {
                        BaselineResize::Ascent => (
                            ascent - b,
                            (size - ascent).saturating_add(b).min(c.sizes[2]),
                        ),
                        BaselineResize::Descent => {
                            let end = ascent.saturating_add(descent);
                            let h = end.min(c.sizes[2]);
                            (end - h, h)
                        }
                        _ => (ascent - b, c.sizes[1]),
                    };
                    c.allocate(origin.saturating_add(offset), height, out)?;
                    continue;
                }
                let span = size.max(c.sizes[0]).min(c.sizes[2]);
                let offset = match c.alignment.unwrap_or(default) {
                    Alignment::Leading => 0,
                    Alignment::Trailing => size - span,
                    Alignment::Center => (size - span) / 2,
                    Alignment::Baseline => self.baseline.zip(c.baseline).map_or(0, |(a, b)| a - b),
                };
                c.allocate(origin.saturating_add(offset), span, out)?
            }
        } else {
            let mut next = origin;
            for (c, span) in self.children.iter().zip(self.distribute(size)) {
                c.allocate(next, span, out)?;
                next = next.saturating_add(span)
            }
        }
        Ok(())
    }
}

/// A hidden component is transparent to automatic padding. An explicit gap
/// has no neighboring component at either edge and stops the search.
#[derive(Default)]
struct Edges {
    start: Vec<usize>,
    end: Vec<usize>,
    occupied: bool,
}
impl Group {
    fn visit(&self, f: &mut impl FnMut(usize)) {
        match self {
            Self::Component(id) => f(*id),
            Self::Aligned(_, child) | Self::Anchored { group: child, .. } => child.visit(f),
            Self::Gap(_) | Self::ResolvedGap(..) | Self::Padding(_) => (),
            Self::Sequential(children) | Self::Parallel { children, .. } => {
                for child in children {
                    child.visit(f)
                }
            }
        }
    }
    fn parallel_groups(&self, groups: &mut BTreeMap<usize, usize>) {
        match self {
            Self::Parallel { .. } => {
                // All descendants share this parallel ancestor on the other axis.
                let key = groups.len();
                self.visit(&mut |id| {
                    groups.insert(id, key);
                });
            }
            Self::Sequential(children) => {
                for g in children {
                    g.parallel_groups(groups)
                }
            }
            Self::Aligned(_, child) | Self::Anchored { group: child, .. } => {
                child.parallel_groups(groups)
            }
            _ => (),
        }
    }
    fn insert_gaps(
        &mut self,
        layout: &GroupLayout,
        siblings: &BTreeMap<usize, usize>,
        horizontal: bool,
    ) -> Edges {
        let mut edges = Edges::default();
        match self {
            Self::Component(id) => {
                if layout.visible(*id) {
                    edges.start.push(*id);
                    edges.end.push(*id);
                    edges.occupied = true;
                }
            }
            Self::Gap(_) | Self::ResolvedGap(..) | Self::Padding(_) => edges.occupied = true,
            Self::Aligned(_, child) | Self::Anchored { group: child, .. } => {
                return child.insert_gaps(layout, siblings, horizontal);
            }
            Self::Parallel { children, .. } => {
                for g in children {
                    let e = g.insert_gaps(layout, siblings, horizontal);
                    edges.start.extend(e.start);
                    edges.end.extend(e.end);
                    edges.occupied |= e.occupied;
                }
            }
            Self::Sequential(children) => {
                for mut child in std::mem::take(children) {
                    let e = child.insert_gaps(layout, siblings, horizontal);
                    if e.occupied {
                        if !edges.occupied {
                            edges.start = e.start;
                        } else if layout.auto_create_gaps
                            && edges.end.iter().any(|a| {
                                siblings.get(a).is_some_and(|group| {
                                    e.start.iter().any(|b| siblings.get(b) == Some(group))
                                })
                            })
                        {
                            children.push(Self::fixed_gap(layout.style.preferred_gap(
                                ComponentPlacement::Related,
                                horizontal,
                                0,
                            )))
                        }
                        edges.end = e.end;
                        edges.occupied = true;
                    }
                    children.push(child);
                }
            }
        }
        edges
    }
}

#[cfg(test)]
mod gaps {
    use super::*;
    #[test]
    fn metal_aligns_labels_buttons_and_groups() {
        let other = GapComponent::default();
        let label = GapComponent {
            kind: GapKind::Label,
            ..other
        };
        let toggle = GapComponent {
            kind: GapKind::Toggle,
            ..other
        };
        let check = GapComponent {
            kind: GapKind::Check,
            insets: Insets::uniform(2),
            border_hidden: true,
            icon_width: 13,
            icon_gap: 4,
            alignment: 10,
            ..other
        };
        use ComponentPlacement::*;
        assert_eq!(
            component_gap(true, label, Some(other), Related, 3, false),
            Some(12)
        );
        assert_eq!(
            component_gap(true, label, Some(check), Unrelated, 3, false),
            Some(16)
        );
        assert_eq!(
            component_gap(true, toggle, Some(toggle), Related, 5, true),
            Some(2)
        );
        assert_eq!(
            component_gap(false, check, Some(other), Indent, 7, false),
            Some(19)
        );
        assert_eq!(
            component_gap(true, check, None, Related, 5, false),
            Some(10)
        );
        assert_eq!(component_gap(true, other, None, Related, 2, false), None);
    }
}
