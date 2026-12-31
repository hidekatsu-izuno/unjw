//! Keyboard dispatch, focus ordering and validation/painting queues.
use crate::{Rectangle, action::KeyStroke, panes::Dimension};
use std::{
    cmp::Ordering,
    collections::{BTreeMap, HashMap},
};
#[derive(Default)]
pub struct KeyboardManager {
    bindings: HashMap<(usize, KeyStroke), Vec<usize>>,
    menus: HashMap<usize, Vec<usize>>,
}
impl KeyboardManager {
    pub fn register(&mut self, window: usize, key: KeyStroke, component: usize) {
        let list = self.bindings.entry((window, key)).or_default();
        if !list.contains(&component) {
            list.push(component)
        }
    }
    pub fn unregister(&mut self, window: usize, key: &KeyStroke, component: usize) {
        let entry = (window, key.clone());
        if let Some(list) = self.bindings.get_mut(&entry) {
            list.retain(|&id| id != component);
            if list.is_empty() {
                self.bindings.remove(&entry);
            }
        }
    }
    pub fn register_menu_bar(&mut self, window: usize, component: usize) {
        let list = self.menus.entry(window).or_default();
        if !list.contains(&component) {
            list.push(component)
        }
    }
    pub fn unregister_menu_bar(&mut self, window: usize, component: usize) {
        if let Some(list) = self.menus.get_mut(&window) {
            list.retain(|&c| c != component)
        }
    }
    pub fn fire_keyboard_action(
        &self,
        window: usize,
        key: &KeyStroke,
        extended: Option<&KeyStroke>,
        mut active: impl FnMut(usize) -> bool,
        mut dispatch: impl FnMut(usize, &KeyStroke) -> bool,
    ) -> bool {
        let current = extended
            .filter(|k| self.bindings.contains_key(&(window, (*k).clone())))
            .unwrap_or(key);
        if let Some(list) = self.bindings.get(&(window, current.clone())) {
            for &id in list.iter().rev() {
                if active(id) && dispatch(id, current) {
                    return true;
                }
            }
        }
        if let Some(list) = self.menus.get(&window) {
            for &id in list {
                if !active(id) {
                    continue;
                }
                if extended.is_some_and(|k| k != key && dispatch(id, k)) || dispatch(id, key) {
                    return true;
                }
            }
        }
        false
    }
}
#[derive(Debug, Clone, Copy)]
pub struct LayoutComparator {
    pub horizontal: bool,
    pub left_to_right: bool,
}
impl Default for LayoutComparator {
    fn default() -> Self {
        Self {
            horizontal: true,
            left_to_right: true,
        }
    }
}
#[derive(Clone, Debug)]
pub struct FocusCandidate {
    pub id: usize,
    pub path: Vec<(usize, Rectangle, i32)>,
    pub enabled: bool,
    pub visible: bool,
    pub focusable: bool,
}
impl LayoutComparator {
    pub fn compare(&self, a: &FocusCandidate, b: &FocusCandidate) -> Ordering {
        if a.id == b.id {
            return Ordering::Equal;
        }
        for ((id1, r1, z1), (id2, r2, z2)) in a.path.iter().zip(&b.path) {
            if id1 == id2 {
                continue;
            }
            let x = if self.left_to_right {
                r1.x.cmp(&r2.x)
            } else {
                r2.x.cmp(&r1.x)
            };
            let y = r1.y.cmp(&r2.y);
            return if self.horizontal {
                if r1.y.abs_diff(r2.y) < 10 {
                    x.then(z1.cmp(z2))
                } else {
                    y
                }
            } else if r1.x.abs_diff(r2.x) < 10 {
                y.then(z1.cmp(z2))
            } else {
                x
            };
        }
        a.path.len().cmp(&b.path.len())
    }
}
pub struct SortingFocusTraversalPolicy {
    pub cycle_root: bool,
}
impl SortingFocusTraversalPolicy {
    pub fn cycle(
        &self,
        mut nodes: Vec<FocusCandidate>,
        compare: impl Fn(&FocusCandidate, &FocusCandidate) -> Ordering,
    ) -> Vec<FocusCandidate> {
        nodes.retain(|n| n.visible);
        // Tolerance-based comparisons can be non-transitive.
        for i in 1..nodes.len() {
            let mut j = i;
            while j > 0 && compare(&nodes[j], &nodes[j - 1]) == Ordering::Less {
                nodes.swap(j, j - 1);
                j -= 1
            }
        }
        nodes
    }
    pub fn traverse(
        &self,
        cycle: &[FocusCandidate],
        from: Option<usize>,
        backwards: bool,
    ) -> Option<usize> {
        let position = from.and_then(|id| cycle.iter().position(|n| n.id == id));
        let n = cycle.len();
        for step in 0..n {
            let index = match (position, backwards) {
                (Some(i), false) => {
                    let next = i + step + 1;
                    if next >= n && !self.cycle_root {
                        break;
                    }
                    next % n
                }
                (Some(i), true) => {
                    if step >= i && !self.cycle_root {
                        break;
                    }
                    (i + n - step - 1) % n
                }
                (None, true) => n - step - 1,
                (None, false) => step,
            };
            let item = &cycle[index];
            if item.visible && item.enabled && item.focusable {
                return Some(item.id);
            }
        }
        None
    }
}
#[derive(Default)]
pub struct LayoutFocusTraversalPolicy {
    pub comparator: LayoutComparator,
}
impl LayoutFocusTraversalPolicy {
    pub fn traverse(
        &self,
        nodes: Vec<FocusCandidate>,
        from: Option<usize>,
        backwards: bool,
        cycle_root: bool,
    ) -> Option<usize> {
        let policy = SortingFocusTraversalPolicy { cycle_root };
        let cycle = policy.cycle(nodes, |a, b| self.comparator.compare(a, b));
        policy.traverse(&cycle, from, backwards)
    }
}
#[derive(Clone, Copy)]
pub struct PaintNode {
    pub parent: Option<usize>,
    pub bounds: Rectangle,
    pub visible: bool,
    pub validate_root: bool,
}
pub struct RepaintManager {
    invalid: Vec<usize>,
    dirty: BTreeMap<usize, Rectangle>,
    pub double_buffering_enabled: bool,
    pub double_buffer_maximum_size: Dimension,
    buffer: Option<Dimension>,
}
impl Default for RepaintManager {
    fn default() -> Self {
        Self {
            invalid: vec![],
            dirty: BTreeMap::new(),
            double_buffering_enabled: true,
            double_buffer_maximum_size: Dimension::new(i32::MAX, i32::MAX),
            buffer: None,
        }
    }
}
impl RepaintManager {
    pub fn add_invalid_component(&mut self, mut id: usize, nodes: &HashMap<usize, PaintNode>) {
        for _ in 0..nodes.len() {
            let Some(n) = nodes.get(&id) else { return };
            if !n.visible {
                return;
            }
            if n.validate_root {
                if !self.invalid.contains(&id) {
                    self.invalid.push(id)
                }
                return;
            }
            let Some(parent) = n.parent else { return };
            id = parent;
        }
    }
    pub fn remove_invalid_component(&mut self, id: usize) {
        self.invalid.retain(|&c| c != id)
    }
    pub fn validate_invalid_components(&mut self, mut validate: impl FnMut(usize)) {
        for id in std::mem::take(&mut self.invalid) {
            validate(id)
        }
    }
    pub fn add_dirty_region(&mut self, id: usize, r: Rectangle) {
        if r.width <= 0 || r.height <= 0 {
            return;
        }
        self.dirty
            .entry(id)
            .and_modify(|old| *old = old.union(r))
            .or_insert(r);
    }
    pub fn dirty_region(&self, id: usize) -> Rectangle {
        self.dirty.get(&id).copied().unwrap_or_default()
    }
    pub fn mark_completely_clean(&mut self, id: usize) {
        self.dirty.remove(&id);
    }
    pub fn mark_completely_dirty(&mut self, id: usize) {
        self.dirty
            .insert(id, Rectangle::new(0, 0, i32::MAX, i32::MAX));
    }
    pub fn is_completely_dirty(&self, id: usize) -> bool {
        let r = self.dirty_region(id);
        r.width == i32::MAX && r.height == i32::MAX
    }
    pub fn paint_dirty_regions(
        &mut self,
        nodes: &HashMap<usize, PaintNode>,
        mut paint: impl FnMut(usize, Rectangle),
    ) {
        let dirty = std::mem::take(&mut self.dirty);
        let mut roots = BTreeMap::<usize, Rectangle>::new();
        'regions: for (&id, &rect) in &dirty {
            let mut current = id;
            let mut root = id;
            let mut region = rect;
            let (mut dx, mut dy) = (0i32, 0i32);
            for _ in 0..=nodes.len() {
                let Some(node) = nodes.get(&current) else {
                    continue 'regions;
                };
                if !node.visible {
                    continue 'regions;
                }
                let b = node.bounds;
                region = region.intersection(Rectangle::new(0, 0, b.width, b.height));
                if region.width <= 0 || region.height <= 0 {
                    continue 'regions;
                }
                if dirty.contains_key(&current) {
                    root = current;
                    dx = 0;
                    dy = 0
                }
                let Some(parent) = node.parent else {
                    region.x = region.x.wrapping_sub(dx);
                    region.y = region.y.wrapping_sub(dy);
                    roots
                        .entry(root)
                        .and_modify(|old| *old = old.union(region))
                        .or_insert(region);
                    break;
                };
                dx = dx.wrapping_add(b.x);
                dy = dy.wrapping_add(b.y);
                region.x = region.x.wrapping_add(b.x);
                region.y = region.y.wrapping_add(b.y);
                current = parent;
            }
        }
        for (id, r) in roots {
            paint(id, r)
        }
    }
    pub fn offscreen_buffer_size(&mut self, proposed: Dimension) -> Dimension {
        let old = self.buffer.unwrap_or_default();
        let max = self.double_buffer_maximum_size;
        let next = Dimension::new(
            old.width.max(proposed.width).min(max.width).max(1),
            old.height.max(proposed.height).min(max.height).max(1),
        );
        self.buffer = Some(next);
        next
    }
}

use crate::panes::Point;
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToolTip {
    pub owner: usize,
    pub text: String,
    pub pointer: Point,
    pub preferred_location: Option<Point>,
}
impl ToolTip {
    pub fn bounds(
        &self,
        origin: Point,
        size: Dimension,
        screen: Rectangle,
        ltr: bool,
    ) -> Rectangle {
        let point = self.preferred_location.unwrap_or(Point {
            x: self.pointer.x,
            y: self.pointer.y + 20,
        });
        let mut x = origin.x + point.x;
        let y = origin.y + point.y;
        if !ltr && (self.preferred_location.is_some() || x >= size.width) {
            x -= size.width
        }
        Rectangle::new(
            x.min(screen.x + screen.width - size.width).max(screen.x),
            y.min(screen.y + screen.height - size.height).max(screen.y),
            size.width,
            size.height,
        )
    }
}
pub struct ToolTipManager {
    pub initial_delay: u64,
    pub reshow_delay: u64,
    pub dismiss_delay: u64,
    pub lightweight_popup_enabled: bool,
    enabled: bool,
    pending: Option<(u64, ToolTip)>,
    shown: Option<(u64, ToolTip)>,
    reshow_until: Option<u64>,
}
impl Default for ToolTipManager {
    fn default() -> Self {
        Self {
            initial_delay: 750,
            reshow_delay: 500,
            dismiss_delay: 4000,
            lightweight_popup_enabled: true,
            enabled: true,
            pending: None,
            shown: None,
            reshow_until: None,
        }
    }
}
impl ToolTipManager {
    pub fn set_enabled(&mut self, value: bool) {
        self.enabled = value;
        if !value {
            self.hide()
        }
    }
    pub fn visible(&self) -> Option<&ToolTip> {
        self.shown.as_ref().map(|(_, tip)| tip)
    }
    pub fn hide(&mut self) {
        self.pending = None;
        self.shown = None;
        self.reshow_until = None
    }
    pub fn mouse_exited(&mut self, now: u64) {
        self.pending = None;
        if self.shown.take().is_some() {
            self.reshow_until = Some(now.saturating_add(self.reshow_delay))
        }
    }
    pub fn mouse_moved(&mut self, now: u64, tip: Option<ToolTip>) {
        if !self.enabled {
            return;
        }
        self.advance(now);
        let Some(tip) = tip else {
            self.mouse_exited(now);
            return;
        };
        if let Some((deadline, old)) = &mut self.shown {
            if old.owner == tip.owner
                && old.text == tip.text
                && old.preferred_location == tip.preferred_location
            {
                *deadline = now.saturating_add(self.dismiss_delay);
                return;
            }
        }
        if self.shown.is_some() || self.reshow_until.is_some() || self.initial_delay == 0 {
            self.pending = None;
            self.shown = Some((now.saturating_add(self.dismiss_delay), tip));
            self.reshow_until = None;
        } else {
            self.pending = Some((now.saturating_add(self.initial_delay), tip))
        }
    }
    pub fn advance(&mut self, now: u64) {
        if self.reshow_until.is_some_and(|t| now >= t) {
            self.reshow_until = None
        }
        if self.shown.as_ref().is_some_and(|(t, _)| now >= *t) {
            self.shown = None
        }
        if self.pending.as_ref().is_some_and(|(t, _)| now >= *t) {
            let (_, tip) = self.pending.take().unwrap();
            self.shown = Some((now.saturating_add(self.dismiss_delay), tip))
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum PopupType {
    #[default]
    Lightweight,
    MediumWeight,
    Heavyweight,
}
pub struct Popup {
    pub id: usize,
    pub owner: Option<usize>,
    pub contents: usize,
    pub bounds: Rectangle,
    pub kind: PopupType,
    pub visible: bool,
}
impl Popup {
    pub fn show(&mut self) {
        self.visible = true
    }
    pub fn hide(mut self, factory: &mut PopupFactory) {
        self.visible = false;
        let cache = factory
            .cache
            .entry((self.kind as usize, self.owner))
            .or_default();
        if cache.len() < 5 {
            cache.push(self.id)
        }
    }
}
#[derive(Default)]
pub struct PopupFactory {
    pub kind: PopupType,
    next: usize,
    cache: HashMap<(usize, Option<usize>), Vec<usize>>,
}
impl PopupFactory {
    pub fn popup(
        &mut self,
        owner: Option<usize>,
        contents: usize,
        bounds: Rectangle,
        available: Rectangle,
        menu_or_tip: bool,
        force_heavy: bool,
    ) -> Popup {
        let kind = if force_heavy || owner.is_none() || !available.contains(bounds) {
            PopupType::Heavyweight
        } else if self.kind == PopupType::Lightweight && !menu_or_tip {
            PopupType::MediumWeight
        } else {
            self.kind
        };
        let id = self
            .cache
            .get_mut(&(kind as usize, owner))
            .and_then(Vec::pop)
            .unwrap_or_else(|| {
                self.next += 1;
                self.next
            });
        Popup {
            id,
            owner,
            contents,
            bounds,
            kind,
            visible: false,
        }
    }
    pub fn dispose_owner(&mut self, owner: usize) {
        self.cache.retain(|(_, id), _| *id != Some(owner))
    }
}
