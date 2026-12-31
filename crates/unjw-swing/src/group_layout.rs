//! GroupLayout resolves independent horizontal and vertical spring trees.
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
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Alignment {
    Leading,
    Trailing,
    Center,
    Baseline,
}
#[derive(Clone)]
pub enum Group {
    Component(usize),
    Gap([i32; 3]),
    Sequential(Vec<Group>),
    Parallel {
        alignment: Alignment,
        resizable: bool,
        children: Vec<Group>,
    },
    Aligned(Alignment, Box<Group>),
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
    pub honors_visibility: bool,
    links: [Vec<Vec<usize>>; 2],
}
impl GroupLayout {
    pub fn new(horizontal: Group, vertical: Group) -> Self {
        Self {
            horizontal,
            vertical,
            children: Default::default(),
            baselines: Default::default(),
            honors_visibility: true,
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
    fn axis(&self, vertical: bool) -> Result<Measured, LayoutError> {
        let mut spans = BTreeMap::new();
        for (&id, c) in &self.children {
            let SizeRequirements {
                minimum,
                preferred,
                maximum,
                ..
            } = if vertical { c.y } else { c.x };
            let sizes = if !c.visible && self.honors_visibility {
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
                    if *s != [0; 3] {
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
        Measured::measure(group, vertical, &spans, &self.baselines)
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
        self.axis(false)?.allocate(0, r.width, &mut x)?;
        self.axis(true)?.allocate(0, r.height, &mut y)?;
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
struct Measured {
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
        baselines: &BTreeMap<usize, i32>,
    ) -> Result<Self, LayoutError> {
        use LayoutError::*;
        let mut m = Self {
            sizes: [0; 3],
            id: None,
            alignment: None,
            baseline: None,
            parallel: None,
            children: vec![],
        };
        match group {
            Group::Component(id) => {
                m.id = Some(*id);
                m.sizes = *spans.get(id).ok_or(MissingComponent(*id))?;
                if vertical && m.sizes[1] > 0 {
                    m.baseline = baselines.get(id).copied().filter(|b| *b >= 0)
                }
            }
            Group::Gap(sizes) => {
                if sizes[0] < 0 || sizes[0] > sizes[1] || sizes[1] > sizes[2] {
                    return Err(InvalidGap);
                }
                m.sizes = *sizes
            }
            Group::Aligned(a, child) => {
                if !vertical && *a == Alignment::Baseline {
                    return Err(HorizontalBaseline);
                }
                m = Self::measure(child, vertical, spans, baselines)?;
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
                let mut descent = 0;
                for g in children {
                    let child = Self::measure(g, vertical, spans, baselines)?;
                    for i in 0..3 {
                        m.sizes[i] = if m.parallel.is_some() {
                            m.sizes[i].max(child.sizes[i])
                        } else {
                            m.sizes[i].saturating_add(child.sizes[i]).min(i32::MAX >> 1)
                        }
                    }
                    if m.parallel == Some(Alignment::Baseline)
                        && child.alignment.unwrap_or(Alignment::Baseline) == Alignment::Baseline
                    {
                        if let Some(b) = child.baseline {
                            m.baseline = Some(m.baseline.unwrap_or(0).max(b));
                            descent = descent.max(child.sizes[1] - b);
                        }
                    }
                    m.children.push(child)
                }
                if let Some(b) = m.baseline {
                    m.sizes[1] = m.sizes[1].max(b + descent);
                    m.sizes[2] = m.sizes[2].max(m.sizes[1]);
                }
                if !resizable {
                    m.sizes = [m.sizes[1]; 3]
                }
            }
        }
        Ok(m)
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
