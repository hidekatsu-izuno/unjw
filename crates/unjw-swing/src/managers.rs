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
    pub(crate) fn unregister_component(&mut self, window: usize, id: usize) {
        self.bindings.retain(|(root, _), items| {
            if *root == window {
                items.retain(|v| *v != id)
            }
            !items.is_empty()
        });
    }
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
        let maximum = self.double_buffer_maximum_size;
        let old = self
            .buffer
            .filter(|d| d.width <= maximum.width && d.height <= maximum.height);
        let (next, _) = offscreen_dimensions(maximum, proposed, old, false, false);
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
    registered: std::collections::BTreeSet<usize>,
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
            registered: Default::default(),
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

use crate::{
    EventListenerList,
    event::{AncestorEvent, AncestorKind},
    utilities::{ContainerKind, SwingUtilities},
};
#[derive(Default)]
pub struct LegacyGlueFocusTraversalPolicy {
    forward: HashMap<usize, usize>,
    backward: HashMap<usize, usize>,
}
impl LegacyGlueFocusTraversalPolicy {
    pub fn set_next_focusable_component(&mut self, source: usize, target: usize) {
        if let Some(previous) = self.forward.insert(source, target) {
            if self.backward.get(&previous) == Some(&source) {
                self.backward.remove(&previous);
            }
        }
        self.backward.insert(target, source);
    }
    pub fn unset_next_focusable_component(&mut self, source: usize, target: usize) {
        if self.forward.get(&source) == Some(&target) {
            self.forward.remove(&source);
        }
        if self.backward.get(&target) == Some(&source) {
            self.backward.remove(&target);
        }
    }
    pub fn traverse(
        &self,
        from: usize,
        reverse: bool,
        accept: impl Fn(usize) -> bool,
        fallback: impl FnOnce(usize) -> Option<usize>,
    ) -> Option<usize> {
        let links = if reverse {
            &self.backward
        } else {
            &self.forward
        };
        let mut current = from;
        let mut seen = std::collections::HashSet::new();
        while let Some(&next) = links.get(&current) {
            if !seen.insert(next) {
                return None;
            }
            if accept(next) {
                return Some(next);
            }
            current = next;
        }
        fallback(current)
    }
}
pub trait InternalFrameFocusTraversalPolicy {
    fn default_component(&self, nodes: &[FocusCandidate]) -> Option<usize>;
    fn initial_component(&self, nodes: &[FocusCandidate]) -> Option<usize> {
        self.default_component(nodes)
    }
}
impl InternalFrameFocusTraversalPolicy for LayoutFocusTraversalPolicy {
    fn default_component(&self, nodes: &[FocusCandidate]) -> Option<usize> {
        self.traverse(nodes.to_vec(), None, false, true)
    }
}
pub trait FocusManager {
    fn component_after(
        &self,
        nodes: &[FocusCandidate],
        from: usize,
        backwards: bool,
    ) -> Option<usize>;
    fn first_component(&self, nodes: &[FocusCandidate], backwards: bool) -> Option<usize>;
}
#[derive(Default)]
pub struct DefaultFocusManager {
    pub explicit: LegacyGlueFocusTraversalPolicy,
    pub comparator: LayoutComparator,
}
impl FocusManager for DefaultFocusManager {
    fn component_after(
        &self,
        nodes: &[FocusCandidate],
        from: usize,
        backwards: bool,
    ) -> Option<usize> {
        let p = LayoutFocusTraversalPolicy {
            comparator: self.comparator,
        };
        self.explicit.traverse(
            from,
            backwards,
            |id| {
                nodes
                    .iter()
                    .any(|n| n.id == id && n.visible && n.enabled && n.focusable)
            },
            |id| p.traverse(nodes.to_vec(), Some(id), backwards, true),
        )
    }
    fn first_component(&self, nodes: &[FocusCandidate], backwards: bool) -> Option<usize> {
        LayoutFocusTraversalPolicy {
            comparator: self.comparator,
        }
        .traverse(nodes.to_vec(), None, backwards, true)
    }
}
pub struct DelegatingDefaultFocusManager<'a> {
    pub delegate: &'a dyn FocusManager,
}
impl FocusManager for DelegatingDefaultFocusManager<'_> {
    fn component_after(
        &self,
        nodes: &[FocusCandidate],
        from: usize,
        backwards: bool,
    ) -> Option<usize> {
        self.delegate.component_after(nodes, from, backwards)
    }
    fn first_component(&self, nodes: &[FocusCandidate], backwards: bool) -> Option<usize> {
        self.delegate.first_component(nodes, backwards)
    }
}
#[derive(Clone, Copy, Debug)]
pub struct DragEvent {
    pub source: usize,
    pub when: u64,
    pub modifiers: i32,
    pub point: Point,
    pub screen: Point,
    pub click_count: i32,
    pub popup_trigger: bool,
}
#[derive(Default)]
pub struct Autoscroller {
    drag: Option<DragEvent>,
    next: u64,
}
impl Autoscroller {
    pub fn is_running(&self, id: usize) -> bool {
        self.drag.is_some_and(|d| d.source == id)
    }
    pub fn stop(&mut self, id: usize) {
        if self.is_running(id) {
            self.drag = None
        }
    }
    pub fn process_mouse_dragged(
        &mut self,
        now: u64,
        mut event: DragEvent,
        visible: Rectangle,
        origin: Option<Point>,
    ) {
        let Some(origin) = origin else {
            self.stop(event.source);
            return;
        };
        if visible.contains(Rectangle::new(event.point.x, event.point.y, 1, 1)) {
            self.stop(event.source);
            return;
        }
        if !self.is_running(event.source) {
            self.next = now.saturating_add(100)
        }
        event.point.x += origin.x;
        event.point.y += origin.y;
        self.drag = Some(event)
    }
    pub fn tick(&mut self, now: u64, origin: Option<Point>) -> Option<DragEvent> {
        let mut event = self.drag?;
        if now < self.next {
            return None;
        }
        let Some(origin) = origin else {
            self.drag = None;
            return None;
        };
        self.next = now.saturating_add(100);
        event.point.x -= origin.x;
        event.point.y -= origin.y;
        Some(event)
    }
}
pub struct AncestorNotifier {
    pub component: usize,
    pub changes: EventListenerList<AncestorEvent<usize, usize>>,
    chain: Vec<usize>,
    showing: bool,
}
impl AncestorNotifier {
    pub fn new(component: usize, tree: &SwingUtilities) -> Self {
        let mut n = Self {
            component,
            changes: Default::default(),
            chain: vec![],
            showing: false,
        };
        n.rebuild(tree);
        n
    }
    fn rebuild(&mut self, tree: &SwingUtilities) {
        self.chain.clear();
        self.showing = false;
        for id in tree.ancestors(self.component) {
            let node = &tree.nodes[&id];
            self.chain.push(id);
            if node.hidden {
                break;
            }
            if matches!(node.kind, ContainerKind::Window | ContainerKind::Applet) {
                self.showing = true;
                break;
            }
        }
    }
    pub fn hierarchy_changed(
        &mut self,
        tree: &SwingUtilities,
        ancestor: usize,
        old_parent: Option<usize>,
    ) {
        let was_showing = self.showing;
        self.rebuild(tree);
        if self.showing != was_showing {
            self.changes.fire(AncestorEvent {
                component: self.component,
                kind: if self.showing {
                    AncestorKind::Added
                } else {
                    AncestorKind::Removed
                },
                ancestor,
                ancestor_parent: if self.showing {
                    tree.nodes.get(&ancestor).and_then(|c| c.parent)
                } else {
                    old_parent
                },
            })
        }
    }
    pub fn moved(&self, tree: &SwingUtilities, ancestor: usize) {
        if self.chain.contains(&ancestor) {
            self.changes.fire(AncestorEvent {
                component: self.component,
                kind: AncestorKind::Moved,
                ancestor,
                ancestor_parent: tree.nodes.get(&ancestor).and_then(|c| c.parent),
            })
        }
    }
}

use crate::controls::{ComponentRequest, JComponent};
/// Collect component requests independently of the active paint callback.
/// Requests issued during validation or painting belong to the next pass.
#[derive(Default)]
pub struct ComponentQueue {
    pending: std::rc::Rc<std::cell::RefCell<Vec<(usize, ComponentRequest)>>>,
}
impl ComponentQueue {
    pub fn attach(&self, id: usize, c: &JComponent) -> crate::ListenerId {
        let weak = std::rc::Rc::downgrade(&self.pending);
        c.requests.add(move |request| {
            if let Some(queue) = weak.upgrade() {
                queue.borrow_mut().push((id, *request))
            }
        })
    }
    pub fn drain(
        &self,
        nodes: &HashMap<usize, PaintNode>,
        paint: &mut RepaintManager,
        tips: &mut ToolTipManager,
    ) {
        for (id, request) in self.pending.take() {
            match request {
                ComponentRequest::Revalidate => paint.add_invalid_component(id, nodes),
                ComponentRequest::Repaint(area) => paint.add_dirty_region(id, area),
                ComponentRequest::RegisterToolTip(true) => tips.register_component(id),
                ComponentRequest::RegisterToolTip(false) => tips.unregister_component(id),
            }
        }
    }
}
impl ToolTipManager {
    pub fn register_component(&mut self, id: usize) {
        self.registered.insert(id);
    }
    pub fn unregister_component(&mut self, id: usize) {
        self.registered.remove(&id);
        if self
            .pending
            .as_ref()
            .is_some_and(|(_, tip)| tip.owner == id)
        {
            self.pending = None
        }
        if self.visible().is_some_and(|tip| tip.owner == id) {
            self.shown = None
        }
    }
    pub fn pointer_moved(&mut self, now: u64, id: usize, c: &JComponent, pointer: Point) {
        let tip = c
            .tooltip
            .as_ref()
            .filter(|_| self.registered.contains(&id))
            .map(|text| ToolTip {
                owner: id,
                text: text.clone(),
                pointer,
                preferred_location: None,
            });
        self.mouse_moved(now, tip)
    }
}

/// Keep parent links, stacking order, damage and ancestor notifications in
/// sync while the AWT host adds, hides, moves or removes components.
#[derive(Default)]
pub struct ComponentHierarchy {
    pub tree: SwingUtilities,
    pub repaint: RepaintManager,
    observers: BTreeMap<usize, AncestorNotifier>,
}
impl ComponentHierarchy {
    pub fn ancestor_listeners(
        &mut self,
        id: usize,
    ) -> Option<&EventListenerList<AncestorEvent<usize, usize>>> {
        self.tree.nodes.get(&id)?;
        Some(
            &self
                .observers
                .entry(id)
                .or_insert_with(|| AncestorNotifier::new(id, &self.tree))
                .changes,
        )
    }
    fn changed(&mut self, id: usize, parent: Option<usize>) {
        for observer in self.observers.values_mut() {
            if observer.chain.contains(&id) {
                observer.hierarchy_changed(&self.tree, id, parent)
            }
        }
    }
    fn damage(&mut self, id: usize) {
        let node = &self.tree.nodes[&id];
        if !node.hidden {
            if let Some(parent) = node.parent {
                self.repaint.add_dirty_region(parent, node.bounds)
            }
        }
    }
    pub fn set_visible(&mut self, id: usize, visible: bool) -> bool {
        let Some(node) = self.tree.nodes.get(&id) else {
            return false;
        };
        if node.hidden != visible {
            return false;
        }
        let parent = node.parent;
        self.damage(id);
        self.tree.nodes.get_mut(&id).unwrap().hidden = !visible;
        self.damage(id);
        self.changed(id, parent);
        true
    }
    pub fn set_bounds(&mut self, id: usize, bounds: Rectangle) -> bool {
        let Some(node) = self.tree.nodes.get(&id) else {
            return false;
        };
        let old = node.bounds;
        if old == bounds {
            return false;
        }
        self.damage(id);
        self.tree.nodes.get_mut(&id).unwrap().bounds = bounds;
        self.damage(id);
        if (old.x, old.y) != (bounds.x, bounds.y) {
            for observer in self.observers.values() {
                observer.moved(&self.tree, id)
            }
        }
        true
    }
    pub fn detach(&mut self, id: usize) -> bool {
        let Some(parent) = self.tree.nodes.get(&id).and_then(|n| n.parent) else {
            return false;
        };
        self.damage(id);
        if let Some(p) = self.tree.nodes.get_mut(&parent) {
            p.children.retain(|&c| c != id);
            if p.view == Some(id) {
                p.view = None
            }
        }
        self.tree.nodes.get_mut(&id).unwrap().parent = None;
        self.changed(id, Some(parent));
        true
    }
    /// The index refers to the final order. Index zero is the topmost child.
    pub fn attach(&mut self, id: usize, parent: usize, index: usize) -> bool {
        let Some(node) = self.tree.nodes.get(&id) else {
            return false;
        };
        let Some(p) = self.tree.nodes.get(&parent) else {
            return false;
        };
        if node.kind == ContainerKind::Window
            || self.tree.is_descending_from(parent, id)
            || index > p.children.iter().filter(|&&i| i != id).count()
        {
            return false;
        }
        if node.parent == Some(parent) {
            let p = self.tree.nodes.get_mut(&parent).unwrap();
            p.children.retain(|&i| i != id);
            p.children.insert(index, id);
            self.damage(id);
            return true;
        }
        self.detach(id);
        self.tree
            .nodes
            .get_mut(&parent)
            .unwrap()
            .children
            .insert(index, id);
        self.tree.nodes.get_mut(&id).unwrap().parent = Some(parent);
        self.damage(id);
        self.changed(id, None);
        true
    }
}

/// Public Component and ComponentListener operations used by AncestorNotifier.
pub trait AncestorHost {
    type Node: Copy;
    type Error;
    fn same(&mut self, a: Self::Node, b: Self::Node) -> Result<bool, Self::Error>;
    fn parent(&mut self, node: Self::Node) -> Result<Option<Self::Node>, Self::Error>;
    fn visible(&mut self, node: Self::Node) -> Result<bool, Self::Error>;
    fn window(&mut self, node: Self::Node) -> Result<bool, Self::Error>;
    fn listen(&mut self, node: Self::Node, enable: bool) -> Result<(), Self::Error>;
    fn attach(
        &mut self,
        first: Self::Node,
        mut include: bool,
    ) -> Result<Option<Self::Node>, Self::Error> {
        let mut node = first;
        loop {
            if include {
                self.listen(node, true)?;
            }
            if !self.visible(node)? {
                return Ok(Some(node));
            }
            if self.window(node)? {
                return Ok(None);
            }
            let Some(parent) = self.parent(node)? else {
                return Ok(Some(node));
            };
            node = parent;
            include = true;
        }
    }
    fn detach(
        &mut self,
        mut node: Option<Self::Node>,
        last: Option<Self::Node>,
    ) -> Result<(), Self::Error> {
        while let Some(c) = node {
            self.listen(c, false)?;
            if self.window(c)?
                || (if let Some(last) = last {
                    self.same(c, last)?
                } else {
                    false
                })
            {
                break;
            }
            node = self.parent(c)?;
        }
        Ok(())
    }
}
#[derive(Clone, Copy)]
pub enum AncestorChange {
    Install,
    Uninstall,
    Show,
    Hide,
    Move,
    Unparent,
}
impl AncestorNotifier {
    /// Return the new visibility boundary and the notification to send after
    /// storing it. A detached hierarchy is invisible even if all nodes are visible.
    pub fn observe<H: AncestorHost>(
        host: &mut H,
        change: AncestorChange,
        node: H::Node,
        old_parent: Option<H::Node>,
        boundary: Option<H::Node>,
    ) -> Result<(Option<H::Node>, Option<AncestorKind>), H::Error> {
        use AncestorChange::*;
        Ok(match change {
            Install => (host.attach(node, true)?, None),
            Uninstall => {
                host.detach(Some(node), boundary)?;
                (None, None)
            }
            Move => (boundary, Some(AncestorKind::Moved)),
            Show => {
                if let Some(last) = boundary
                    && host.same(node, last)?
                {
                    let stop = host.attach(node, false)?;
                    (stop, stop.is_none().then_some(AncestorKind::Added))
                } else {
                    (boundary, None)
                }
            }
            Hide | Unparent => {
                if matches!(change, Unparent) || !host.window(node)? {
                    host.detach(old_parent, boundary)?;
                }
                (
                    Some(node),
                    boundary.is_none().then_some(AncestorKind::Removed),
                )
            }
        })
    }
}

/// AWT queries used to decide which components may enter the deferred
/// validation and painting queues.
pub trait RepaintHierarchy {
    type Node: Copy;
    type Error;
    fn parent(&mut self, node: Self::Node) -> Result<Option<Self::Node>, Self::Error>;
    fn displayable(&mut self, node: Self::Node) -> Result<bool, Self::Error>;
    fn visible(&mut self, node: Self::Node) -> Result<bool, Self::Error>;
    fn top_level(&mut self, node: Self::Node) -> Result<bool, Self::Error>;
    fn iconified(&mut self, node: Self::Node) -> Result<bool, Self::Error>;
    fn renderer_pane(&mut self, node: Self::Node) -> Result<bool, Self::Error>;
    fn validate_root(&mut self, node: Self::Node) -> Result<bool, Self::Error>;

    fn validation_target(
        &mut self,
        mut node: Self::Node,
    ) -> Result<Option<Self::Node>, Self::Error> {
        loop {
            if !self.displayable(node)? || self.renderer_pane(node)? {
                return Ok(None);
            }
            if self.validate_root(node)? {
                break;
            }
            let Some(parent) = self.parent(node)? else {
                return Ok(None);
            };
            node = parent;
        }
        let root = node;
        loop {
            if !self.displayable(node)? || !self.visible(node)? {
                return Ok(None);
            }
            if self.top_level(node)? {
                return Ok(Some(root));
            }
            let Some(parent) = self.parent(node)? else {
                return Ok(None);
            };
            node = parent;
        }
    }

    fn can_paint(&mut self, mut node: Self::Node) -> Result<bool, Self::Error> {
        loop {
            if !self.visible(node)? || !self.displayable(node)? {
                return Ok(false);
            }
            if self.top_level(node)? {
                return Ok(!self.iconified(node)?);
            }
            let Some(parent) = self.parent(node)? else {
                return Ok(false);
            };
            node = parent;
        }
    }
}

#[cfg(test)]
mod repaint_hierarchy_tests {
    use super::RepaintHierarchy;
    struct Path {
        hidden: Option<usize>,
        renderer: Option<usize>,
        minimized: bool,
        detached: bool,
    }
    impl RepaintHierarchy for Path {
        type Node = usize;
        type Error = ();
        fn parent(&mut self, n: usize) -> Result<Option<usize>, ()> {
            Ok((n < 3).then_some(n + 1))
        }
        fn displayable(&mut self, n: usize) -> Result<bool, ()> {
            Ok(!self.detached || n < 3)
        }
        fn visible(&mut self, n: usize) -> Result<bool, ()> {
            Ok(self.hidden != Some(n))
        }
        fn top_level(&mut self, n: usize) -> Result<bool, ()> {
            Ok(n == 3)
        }
        fn iconified(&mut self, _: usize) -> Result<bool, ()> {
            Ok(self.minimized)
        }
        fn renderer_pane(&mut self, n: usize) -> Result<bool, ()> {
            Ok(self.renderer == Some(n))
        }
        fn validate_root(&mut self, n: usize) -> Result<bool, ()> {
            Ok(n == 1 || n == 3)
        }
    }
    #[test]
    fn validation_checks_visibility_from_the_nearest_root() {
        let mut path = Path {
            hidden: Some(0),
            renderer: None,
            minimized: false,
            detached: false,
        };
        assert_eq!(path.validation_target(0), Ok(Some(1)));
        assert_eq!(path.can_paint(0), Ok(false));
        path.hidden = Some(2);
        assert_eq!(path.validation_target(0), Ok(None));
        path.hidden = None;
        path.renderer = Some(1);
        assert_eq!(path.validation_target(0), Ok(None));
        assert_eq!(path.can_paint(0), Ok(true));
        path.renderer = None;
        path.minimized = true;
        assert_eq!(path.can_paint(0), Ok(false));
        assert_eq!(path.validation_target(0), Ok(Some(1)));
        path.detached = true;
        path.minimized = false;
        assert_eq!(path.can_paint(0), Ok(false));
        assert_eq!(path.validation_target(0), Ok(None));
    }
}

/// Route immediate painting through the nearest painting origin, or fall
/// back to the first opaque component or heavyweight parent.
pub trait ImmediatePaint {
    type Node: Copy;
    type Error;
    fn parent(&mut self, n: Self::Node) -> Result<Option<Self::Node>, Self::Error>;
    fn is_swing(&mut self, n: Self::Node) -> Result<bool, Self::Error>;
    fn painting_origin(&mut self, n: Self::Node) -> Result<bool, Self::Error>;
    fn opaque(&mut self, n: Self::Node) -> Result<bool, Self::Error>;
    fn offset(&mut self, n: Self::Node) -> Result<(i32, i32), Self::Error>;
    fn delegate(&mut self, n: Self::Node, r: Rectangle) -> Result<(), Self::Error>;
    fn schedule(&mut self, n: Self::Node, r: Rectangle) -> Result<(), Self::Error>;
    fn draw(&mut self, n: Self::Node, r: Rectangle) -> Result<(), Self::Error>;

    fn immediate(&mut self, node: Self::Node, mut region: Rectangle) -> Result<(), Self::Error> {
        let mut current = node;
        let mut path = vec![];
        while let Some(parent) = self.parent(current)? {
            if !self.is_swing(parent)? {
                break;
            }
            path.push(current);
            if self.painting_origin(parent)? {
                for child in path {
                    let (dx, dy) = self.offset(child)?;
                    region.x = region.x.wrapping_add(dx);
                    region.y = region.y.wrapping_add(dy);
                }
                return self.delegate(parent, region);
            }
            current = parent;
        }
        current = node;
        while !self.opaque(current)? {
            let Some(parent) = self.parent(current)? else {
                break;
            };
            let (dx, dy) = self.offset(current)?;
            region.x = region.x.wrapping_add(dx);
            region.y = region.y.wrapping_add(dy);
            if !self.is_swing(parent)? {
                return self.schedule(parent, region);
            }
            current = parent;
        }
        self.draw(current, region)
    }
}

#[cfg(test)]
mod immediate_tests {
    use super::{ImmediatePaint, Rectangle};
    struct Path {
        origin: Option<usize>,
        opaque: Option<usize>,
        result: Option<(&'static str, usize, Rectangle)>,
    }
    impl ImmediatePaint for Path {
        type Node = usize;
        type Error = ();
        fn parent(&mut self, n: usize) -> Result<Option<usize>, ()> {
            Ok((n < 3).then_some(n + 1))
        }
        fn is_swing(&mut self, n: usize) -> Result<bool, ()> {
            Ok(n < 3)
        }
        fn painting_origin(&mut self, n: usize) -> Result<bool, ()> {
            Ok(Some(n) == self.origin)
        }
        fn opaque(&mut self, n: usize) -> Result<bool, ()> {
            Ok(Some(n) == self.opaque)
        }
        fn offset(&mut self, n: usize) -> Result<(i32, i32), ()> {
            Ok((n as i32 + 1, 2))
        }
        fn delegate(&mut self, n: usize, r: Rectangle) -> Result<(), ()> {
            self.result = Some(("delegate", n, r));
            Ok(())
        }
        fn schedule(&mut self, n: usize, r: Rectangle) -> Result<(), ()> {
            self.result = Some(("schedule", n, r));
            Ok(())
        }
        fn draw(&mut self, n: usize, r: Rectangle) -> Result<(), ()> {
            self.result = Some(("draw", n, r));
            Ok(())
        }
    }
    #[test]
    fn origin_takes_priority_over_opacity_and_fallback_uses_parent_coordinates() {
        let mut path = Path {
            origin: Some(2),
            opaque: Some(1),
            result: None,
        };
        let input = Rectangle::new(5, 6, 7, 8);
        path.immediate(0, input).unwrap();
        assert_eq!(
            path.result,
            Some(("delegate", 2, Rectangle::new(8, 10, 7, 8)))
        );
        path.origin = None;
        path.immediate(0, input).unwrap();
        assert_eq!(path.result, Some(("draw", 1, Rectangle::new(6, 8, 7, 8))));
        path.opaque = None;
        path.immediate(0, input).unwrap();
        assert_eq!(
            path.result,
            Some(("schedule", 3, Rectangle::new(11, 12, 7, 8)))
        );
    }
}

/// The ordinary buffer grows on either axis. Volatile buffers use the new
/// requested dimensions whenever the current device image has to be replaced.
pub fn offscreen_dimensions(
    maximum: Dimension,
    proposed: Dimension,
    current: Option<Dimension>,
    reset: bool,
    volatile: bool,
) -> (Dimension, bool) {
    let limit = |request: i32, maximum: i32| if request < 1 { 1 } else { request.min(maximum) };
    let mut requested = Dimension::new(
        limit(proposed.width, maximum.width),
        limit(proposed.height, maximum.height),
    );
    if let Some(old) = current {
        if !reset && requested.width <= old.width && requested.height <= old.height {
            return (old, false);
        }
        if !volatile {
            requested.width = requested.width.max(old.width);
            requested.height = requested.height.max(old.height);
        }
    }
    (requested, true)
}

#[cfg(test)]
mod buffer_tests {
    use super::{Dimension, offscreen_dimensions};
    #[test]
    fn buffer_growth_depends_on_surface_type() {
        let d = Dimension::new;
        let max = d(80, 60);
        let old = Some(d(45, 25));
        assert_eq!(
            offscreen_dimensions(max, d(1, 1), old, false, false),
            (old.unwrap(), false)
        );
        assert_eq!(
            offscreen_dimensions(max, d(0, 72), old, false, false),
            (d(45, 60), true)
        );
        assert_eq!(
            offscreen_dimensions(max, d(0, 72), old, false, true),
            (d(1, 60), true)
        );
        assert_eq!(
            offscreen_dimensions(max, d(1, 1), old, true, false),
            (old.unwrap(), true)
        );
    }
}

/// One request against a component image or a device-specific volatile
/// image. Drop the old image before allocating so failed allocations can
/// be retried on the next request.
pub trait OffscreenImages {
    type Image: Copy;
    type Error;
    fn cached(&mut self) -> Result<Option<Self::Image>, Self::Error>;
    fn dimensions(&mut self, image: Self::Image) -> Result<Dimension, Self::Error>;
    fn flush(&mut self, image: Self::Image) -> Result<(), Self::Error>;
    fn create(&mut self, size: Dimension) -> Result<Option<Self::Image>, Self::Error>;
    fn store(&mut self, image: Option<Self::Image>, size: Dimension) -> Result<(), Self::Error>;
    fn request(
        &mut self,
        maximum: Dimension,
        proposed: Dimension,
        reset: bool,
        volatile: bool,
    ) -> Result<Option<Self::Image>, Self::Error> {
        let previous = self.cached()?;
        let old = previous.map(|image| self.dimensions(image)).transpose()?;
        let (size, replace) = offscreen_dimensions(maximum, proposed, old, reset, volatile);
        if !replace {
            return Ok(previous);
        }
        if let Some(image) = previous {
            self.flush(image)?;
            self.store(None, size)?;
        }
        let image = self.create(size)?;
        self.store(image, size)?;
        Ok(image)
    }
}
