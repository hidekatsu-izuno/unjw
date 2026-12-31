//! SwingUtilities layout and text measurement through public font metrics.
use crate::{
    Rectangle as Rect,
    controls::{Alignment, JLabel},
    panes::Dimension,
};
pub(crate) mod html;
pub use html::LabelStyle;
pub trait FontMetrics {
    /// Resolve an inline HTML image from the host's available images.
    fn html_image(&self, _base: Option<&str>, _source: &str) -> Option<(usize, Dimension)> {
        None
    }
    fn styled_width(&self, text: &str, _style: LabelStyle) -> i32 {
        self.width(text)
    }
    fn width(&self, text: &str) -> i32;
    fn height(&self) -> i32;
    fn ascent(&self) -> i32;
    fn left_side_bearing(&self, _: &str) -> i32 {
        0
    }
    fn icon_size(&self, icon: usize) -> Dimension;
}
pub fn clip_string(metrics: &dyn FontMetrics, text: &str, available: i32) -> String {
    if text.is_empty() || metrics.width(text) <= available {
        return text.into();
    }
    let limit = available - metrics.width("...");
    let mut end = 0;
    if limit > 0 {
        for (i, c) in text.char_indices() {
            let next = i + c.len_utf8();
            if metrics.width(&text[..next]) > limit {
                break;
            }
            end = next;
        }
    }
    format!("{}...", &text[..end])
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompoundLabel {
    runs: Vec<html::Run>,
    pub text: String,
    pub icon_bounds: Rect,
    pub text_bounds: Rect,
    pub bounds: Rect,
}
impl CompoundLabel {
    pub fn baseline(&self, metrics: &dyn FontMetrics) -> Option<i32> {
        if self.text.is_empty() {
            return None;
        }
        let offset = self.runs.first().map_or(metrics.ascent(), |first| {
            if first.image.is_some() {
                first.bounds.y + first.bounds.height
            } else {
                first.bounds.y + metrics.ascent()
            }
        });
        Some(self.text_bounds.y + offset)
    }
    pub(crate) fn paint_text(
        &self,
        g: &mut dyn crate::border::Graphics,
        m: &dyn FontMetrics,
        index: Option<usize>,
        color: u32,
        r: Rect,
    ) {
        if self.runs.is_empty() {
            crate::plaf::basic::BasicGraphicsUtils::draw_string_underline_char_at(
                g, m, &self.text, index, color, r,
            );
            return;
        }
        for run in &self.runs {
            let mut b = run.bounds;
            b.x += r.x;
            b.y += r.y;
            let ink = run.style.foreground.unwrap_or(color);
            if let Some(image) = &run.image {
                use crate::text::view::View;
                image.paint(g, b, 0..0, ink, ink);
                continue;
            }
            if let Some(bg) = run.style.background {
                g.fill(bg, b)
            }
            g.styled_label(&run.text, ink, b, run.style);
            if run.style.underline {
                g.fill(ink, Rect::new(b.x, b.y + m.ascent() + 1, b.width, 1))
            }
            if run.style.strike {
                g.fill(ink, Rect::new(b.x, b.y + m.ascent() / 2, b.width, 1))
            }
        }
    }
}
pub fn layout_compound_label(
    label: &JLabel,
    metrics: &dyn FontMetrics,
    view: Rect,
    icon: Option<usize>,
) -> CompoundLabel {
    layout_with_icon_size(label, metrics, view, icon.map(|id| metrics.icon_size(id)))
}
pub(crate) fn layout_with_icon_size(
    label: &JLabel,
    metrics: &dyn FontMetrics,
    view: Rect,
    icon: Option<Dimension>,
) -> CompoundLabel {
    use Alignment::*;
    let resolve = |a| match (a, label.component.right_to_left) {
        (Leading, false) | (Trailing, true) => Left,
        (Trailing, false) | (Leading, true) => Right,
        _ => a,
    };
    let h = resolve(label.horizontal_text_position);
    let size = icon.unwrap_or_default();
    let mut image = Rect::new(0, 0, size.width, size.height);
    let raw = label.text.as_deref().unwrap_or_default();
    let gap = if !raw.is_empty() && icon.is_some() {
        label.icon_text_gap
    } else {
        0
    };
    let available = if h == Center {
        view.width
    } else {
        view.width - size.width - gap
    };
    let doc = label
        .component
        .client_property::<crate::text::html::HTMLDocument>("html")
        .filter(|_| label.component.client_property::<bool>("html.disable") != Some(&true));
    let bearing = if raw.is_empty() || doc.is_some() {
        0
    } else {
        metrics.left_side_bearing(raw).min(0)
    };
    let mut text = raw.to_owned();
    let mut t = Rect::default();
    let mut runs = Vec::new();
    if let Some(doc) = doc {
        (text, t, runs) = html::layout(doc, metrics, available);
    } else if !raw.is_empty() {
        t.width = metrics.width(raw) - bearing;
        if t.width > available {
            text = clip_string(metrics, raw, available);
            t.width = metrics.width(&text)
        }
        t.height = metrics.height();
    }
    let placement = LabelPlacement {
        horizontal: resolve(label.horizontal_alignment),
        vertical: label.vertical_alignment,
        horizontal_text: h,
        vertical_text: label.vertical_text_position,
        gap,
    };
    let bounds = placement.position(view, &mut image, &mut t, bearing);
    CompoundLabel {
        runs,
        text,
        icon_bounds: image,
        text_bounds: t,
        bounds,
    }
}
pub fn convert_rectangle(mut r: Rect, source_to_root: &[Rect], target_to_root: &[Rect]) -> Rect {
    for p in source_to_root {
        r.x = r.x.wrapping_add(p.x);
        r.y = r.y.wrapping_add(p.y)
    }
    for p in target_to_root {
        r.x = r.x.wrapping_sub(p.x);
        r.y = r.y.wrapping_sub(p.y)
    }
    r
}
pub fn compute_interior_area(c: &crate::controls::JComponent) -> Rect {
    c.insets()
        .interior(Rect::new(0, 0, c.bounds.width, c.bounds.height))
}

use crate::panes::Point;
use std::collections::{BTreeMap, BTreeSet};
pub struct SwingConstants;
impl SwingConstants {
    pub const CENTER: i32 = 0;
    pub const TOP: i32 = 1;
    pub const LEFT: i32 = 2;
    pub const BOTTOM: i32 = 3;
    pub const RIGHT: i32 = 4;
    pub const NORTH: i32 = 1;
    pub const NORTH_EAST: i32 = 2;
    pub const EAST: i32 = 3;
    pub const SOUTH_EAST: i32 = 4;
    pub const SOUTH: i32 = 5;
    pub const SOUTH_WEST: i32 = 6;
    pub const WEST: i32 = 7;
    pub const NORTH_WEST: i32 = 8;
    pub const HORIZONTAL: i32 = 0;
    pub const VERTICAL: i32 = 1;
    pub const LEADING: i32 = 10;
    pub const TRAILING: i32 = 11;
    pub const NEXT: i32 = 12;
    pub const PREVIOUS: i32 = 13;
}
pub trait InputVerifier<C> {
    fn verify(&self, source: &C) -> bool;
    fn verify_target(&self, _target: &C) -> bool {
        true
    }
    fn should_yield_source(&self, source: &C) -> bool {
        self.verify(source)
    }
    fn should_yield_focus(&self, source: &C, target: &C) -> bool {
        self.should_yield_source(source) && self.verify_target(target)
    }
}
impl<C, F: Fn(&C) -> bool> InputVerifier<C> for F {
    fn verify(&self, source: &C) -> bool {
        self(source)
    }
}
pub trait Renderer<T> {
    type Component;
    fn set_value(&mut self, value: T, selected: bool);
    fn component(&self) -> &Self::Component;
}
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum ContainerKind {
    #[default]
    Component,
    Window,
    Applet,
    Layer,
    Viewport,
    RootPane,
    RootPaneContainer(usize),
    InternalFrame,
    CellRendererPane,
}
#[derive(Default)]
pub struct ComponentNode {
    pub parent: Option<usize>,
    pub children: Vec<usize>,
    pub bounds: Rect,
    pub hidden: bool,
    pub name: Option<String>,
    pub kind: ContainerKind,
    pub view: Option<usize>,
}
#[derive(Default)]
pub struct SwingUtilities {
    pub nodes: BTreeMap<usize, ComponentNode>,
}
impl SwingUtilities {
    pub fn ancestors(&self, id: usize) -> impl Iterator<Item = usize> + '_ {
        let mut seen = BTreeSet::new();
        std::iter::successors(Some(id), |i| self.nodes.get(i)?.parent)
            .take_while(move |i| seen.insert(*i) && self.nodes.contains_key(i))
    }
    /// AWT containers between Swing components do not interrupt inheritance.
    pub fn component_popup_menu<'a>(
        &self,
        id: usize,
        mut lookup: impl FnMut(usize) -> Option<&'a crate::controls::JComponent>,
    ) -> Option<std::rc::Rc<crate::menu::JPopupMenu>> {
        for current in self.ancestors(id) {
            if let Some(c) = lookup(current) {
                if c.popup_menu.is_some() || !c.inherits_popup_menu {
                    return c.popup_menu.clone();
                }
            } else if matches!(
                self.nodes[&current].kind,
                ContainerKind::Window | ContainerKind::Applet | ContainerKind::RootPaneContainer(_)
            ) {
                break;
            }
        }
        None
    }
    pub fn get_ancestor_named(&self, id: usize, name: &str) -> Option<usize> {
        self.ancestors(id)
            .skip(1)
            .find(|i| self.nodes[i].name.as_deref() == Some(name))
    }
    pub fn get_window_ancestor(&self, id: usize) -> Option<usize> {
        self.ancestors(id)
            .skip(1)
            .find(|i| self.nodes[i].kind == ContainerKind::Window)
    }
    pub fn is_descending_from(&self, child: usize, parent: usize) -> bool {
        self.ancestors(child).any(|i| i == parent)
    }
    pub fn root(&self, id: usize) -> Option<usize> {
        let mut applet = None;
        for i in self.ancestors(id) {
            match self.nodes[&i].kind {
                ContainerKind::Window => return Some(i),
                ContainerKind::Applet => applet = Some(i),
                _ => {}
            }
        }
        applet
    }
    pub fn root_pane(&self, id: usize) -> Option<usize> {
        match self.nodes.get(&id)?.kind {
            ContainerKind::RootPaneContainer(p) => Some(p),
            _ => self
                .ancestors(id)
                .find(|i| self.nodes[i].kind == ContainerKind::RootPane),
        }
    }
    pub fn unwrapped_parent(&self, id: usize) -> Option<usize> {
        self.ancestors(id)
            .skip(1)
            .find(|i| self.nodes[i].kind != ContainerKind::Layer)
    }
    pub fn unwrapped_view(&self, viewport: usize) -> Option<usize> {
        let mut seen = BTreeSet::new();
        let mut view = self.nodes.get(&viewport)?.view?;
        while seen.insert(view) {
            let c = self.nodes.get(&view)?;
            if c.kind != ContainerKind::Layer {
                return Some(view);
            }
            view = c.view?;
        }
        None
    }
    pub fn local_bounds(&self, id: usize) -> Option<Rect> {
        let b = self.nodes.get(&id)?.bounds;
        Some(Rect::new(0, 0, b.width, b.height))
    }
    pub fn deepest_component_at(&self, id: usize, mut p: Point) -> Option<usize> {
        let mut current = id;
        let mut seen = BTreeSet::new();
        while seen.insert(current) {
            let c = self.nodes.get(&current)?;
            if p.x < 0 || p.y < 0 || p.x >= c.bounds.width || p.y >= c.bounds.height {
                return None;
            }
            let child = c.children.iter().find_map(|i| {
                let child = self.nodes.get(i)?;
                let b = child.bounds;
                let q = Point {
                    x: p.x.wrapping_sub(b.x),
                    y: p.y.wrapping_sub(b.y),
                };
                (!child.hidden && q.x >= 0 && q.y >= 0 && q.x < b.width && q.y < b.height)
                    .then_some((*i, q))
            });
            let Some((next, at)) = child else {
                return Some(current);
            };
            current = next;
            p = at
        }
        None
    }
    pub fn convert_point(
        &self,
        source: Option<usize>,
        p: Point,
        destination: Option<usize>,
    ) -> Option<Point> {
        if source.is_none() && destination.is_none() {
            return Some(p);
        }
        let source = source.or_else(|| self.get_window_ancestor(destination?))?;
        let target = destination.or_else(|| self.get_window_ancestor(source))?;
        let from = self.screen_origin(source)?;
        let to = self.screen_origin(target)?;
        Some(Point {
            x: p.x.wrapping_add(from.x).wrapping_sub(to.x),
            y: p.y.wrapping_add(from.y).wrapping_sub(to.y),
        })
    }
    pub fn screen_origin(&self, id: usize) -> Option<Point> {
        self.nodes.get(&id)?;
        let mut p = Point::default();
        for i in self.ancestors(id) {
            let c = &self.nodes[&i];
            p.x = p.x.wrapping_add(c.bounds.x);
            p.y = p.y.wrapping_add(c.bounds.y);
            if matches!(c.kind, ContainerKind::Window | ContainerKind::Applet) {
                break;
            }
        }
        Some(p)
    }
    pub fn update_component_tree_ui(&self, root: usize, mut update: impl FnMut(usize)) {
        let mut stack = vec![root];
        let mut seen = BTreeSet::new();
        while let Some(id) = stack.pop() {
            if seen.insert(id) {
                if let Some(c) = self.nodes.get(&id) {
                    update(id);
                    stack.extend(c.children.iter().rev().copied())
                }
            }
        }
    }
    pub fn mouse_button(id: i32, button: i32, modifiers_ex: i32, requested: i32) -> bool {
        if !(1..=3).contains(&requested) {
            return false;
        }
        let down = modifiers_ex & (1 << (9 + requested)) != 0;
        match id {
            500..=502 => button == requested,
            504..=506 => down,
            _ => down || button == requested,
        }
    }
    pub fn notify_action<E>(action: &dyn crate::action::Action<E>, event: &E) -> bool {
        if !action.accept(event) {
            return false;
        }
        action.action_performed(event);
        true
    }
}

impl SwingUtilities {
    pub fn compute_visible_rect(&self, id: usize) -> Option<Rect> {
        let mut path = vec![];
        for i in self.ancestors(id) {
            let c = &self.nodes[&i];
            if i != id && matches!(c.kind, ContainerKind::Window | ContainerKind::Applet) {
                break;
            }
            path.push(c.bounds)
        }
        Rect::visible_in_hierarchy(&path)
    }
    pub fn scroll_rect_to_visible(
        &self,
        id: usize,
        mut area: Rect,
        mut scroll: impl FnMut(usize, Rect) -> bool,
    ) -> bool {
        for i in self.ancestors(id) {
            let c = &self.nodes[&i];
            if matches!(
                c.kind,
                ContainerKind::CellRendererPane | ContainerKind::Window | ContainerKind::Applet
            ) {
                break;
            }
            if c.kind == ContainerKind::Viewport && scroll(i, area) {
                return true;
            }
            area.x = area.x.wrapping_add(c.bounds.x);
            area.y = area.y.wrapping_add(c.bounds.y);
        }
        false
    }

    /// Visit components back to front. The host creates a graphics context
    /// translated from the root by origin, clipped in component coordinates.
    pub fn paint_tree(
        &self,
        root: usize,
        clip: Rect,
        mut opaque: impl FnMut(usize) -> bool,
        mut paint: impl FnMut(usize, Point, Rect),
    ) {
        let mut stack = vec![(root, Point::default(), clip)];
        let mut seen = BTreeSet::new();
        while let Some((id, origin, clip)) = stack.pop() {
            let Some(c) = self.nodes.get(&id) else {
                continue;
            };
            if c.hidden || !seen.insert(id) {
                continue;
            }
            let clip = clip.intersection(Rect::new(0, 0, c.bounds.width, c.bounds.height));
            if clip.width <= 0 || clip.height <= 0 {
                continue;
            }
            let mut covered = false;
            for child in &c.children {
                let Some(node) = self.nodes.get(child) else {
                    continue;
                };
                if node.hidden {
                    continue;
                }
                let b = node.bounds;
                let mut local = clip.intersection(b);
                if local.width <= 0 || local.height <= 0 {
                    continue;
                }
                local.x = local.x.wrapping_sub(b.x);
                local.y = local.y.wrapping_sub(b.y);
                stack.push((
                    *child,
                    Point {
                        x: origin.x.wrapping_add(b.x),
                        y: origin.y.wrapping_add(b.y),
                    },
                    local,
                ));
                if b.contains(clip) && opaque(*child) {
                    covered = true;
                    break;
                }
            }
            if !covered {
                paint(id, origin, clip)
            }
        }
    }
}

impl SwingUtilities {
    /// Resolve the paint root before obtaining graphics. Overlapping siblings
    /// above a component have to be composited again, unless one hides it all.
    pub fn paint_immediately(
        &self,
        id: usize,
        area: Rect,
        mut opaque: impl FnMut(usize) -> bool,
        mut painting_origin: impl FnMut(usize) -> bool,
        mut paint: impl FnMut(usize, Point, Rect),
    ) -> bool {
        let Some(window) = self.root(id) else {
            return false;
        };
        let mut root = id;
        let mut ascend = !opaque(id);
        let mut region = area;
        let mut offset = Point::default();
        let mut child = None;
        for current in self.ancestors(id) {
            let node = &self.nodes[&current];
            if node.hidden {
                return false;
            }
            region = region.intersection(Rect::new(0, 0, node.bounds.width, node.bounds.height));
            if region.width <= 0 || region.height <= 0 {
                return false;
            }
            if let Some(child) = child {
                for sibling in node.children.iter().take_while(|&&s| s != child) {
                    let Some(other) = self.nodes.get(sibling) else {
                        continue;
                    };
                    if other.hidden {
                        continue;
                    }
                    let clip = region.intersection(other.bounds);
                    if clip.width <= 0 || clip.height <= 0 {
                        continue;
                    }
                    if other.bounds.contains(region) && opaque(*sibling) {
                        return false;
                    }
                    ascend = true;
                }
                if ascend || painting_origin(current) || node.kind == ContainerKind::Layer {
                    root = current;
                    offset = Point::default();
                    ascend = !opaque(root);
                }
            }
            if current == window {
                break;
            }
            offset.x = offset.x.wrapping_add(node.bounds.x);
            offset.y = offset.y.wrapping_add(node.bounds.y);
            region.x = region.x.wrapping_add(node.bounds.x);
            region.y = region.y.wrapping_add(node.bounds.y);
            child = Some(current);
        }
        region.x = region.x.wrapping_sub(offset.x);
        region.y = region.y.wrapping_sub(offset.y);
        self.paint_tree(root, region, opaque, |component, mut origin, clip| {
            origin.x = origin.x.wrapping_add(offset.x);
            origin.y = origin.y.wrapping_add(offset.y);
            paint(component, origin, clip)
        });
        true
    }
}

impl SwingUtilities {
    /// Key codes are uppercase. Java returns positions in UTF-16 code units.
    pub fn displayed_mnemonic_index(text: Option<&str>, key: i32) -> Option<usize> {
        Self::mnemonic_in_units(text?.encode_utf16(), key)
    }
    pub fn mnemonic_in_units(text: impl IntoIterator<Item = u16>, key: i32) -> Option<usize> {
        if key == 0 || (97..=122).contains(&key) {
            return None;
        }
        let unit = key as u16;
        let mut upper = unit;
        let mut lower = unit;
        if let Some(ch) = char::from_u32(u32::from(unit)) {
            let mut up = ch.to_uppercase();
            if let Some(c) = up.next()
                && up.next().is_none()
                && c.len_utf16() == 1
            {
                upper = c as u16
            }
            let mut down = ch.to_lowercase();
            if let Some(c) = down.next()
                && c.len_utf16() == 1
            {
                lower = c as u16
            }
        }
        text.into_iter().position(|c| c == upper || c == lower)
    }
}

/// Offset through ordinary AWT containers up to the first Swing parent.
/// Renderer panes are a boundary because their children are temporary.
pub fn scroll_target<N: Copy, E>(
    mut node: Option<N>,
    mut x: i32,
    mut y: i32,
    mut step: impl FnMut(N) -> Result<ScrollStep<N>, E>,
) -> Result<Option<(N, i32, i32)>, E> {
    while let Some(current) = node {
        match step(current)? {
            ScrollStep::Renderer => return Ok(None),
            ScrollStep::Swing => return Ok(Some((current, x, y))),
            ScrollStep::Container(parent, dx, dy) => {
                node = parent;
                x = x.wrapping_add(dx);
                y = y.wrapping_add(dy);
            }
        }
    }
    Ok(None)
}
pub enum ScrollStep<N> {
    Renderer,
    Swing,
    Container(Option<N>, i32, i32),
}

/// A live hierarchy may be provided by an AWT application. The host supplies
/// identity and class tests because neither is determined by a Rust address.
pub trait ComponentHierarchy {
    type Node: Copy;
    type Error;
    fn parent(&mut self, node: Self::Node) -> Result<Option<Self::Node>, Self::Error>;
    fn window(&mut self, node: Self::Node) -> Result<bool, Self::Error>;
    fn applet(&mut self, node: Self::Node) -> Result<bool, Self::Error>;
    fn location(&mut self, node: Self::Node, top_level: bool) -> Result<Point, Self::Error>;
    fn matches(&mut self, node: Self::Node) -> Result<bool, Self::Error>;
    fn ancestor(
        &mut self,
        node: Self::Node,
        include_self: bool,
    ) -> Result<Option<Self::Node>, Self::Error> {
        let mut current = if include_self {
            Some(node)
        } else {
            self.parent(node)?
        };
        while let Some(c) = current {
            if self.matches(c)? {
                return Ok(Some(c));
            }
            current = self.parent(c)?;
        }
        Ok(None)
    }
    fn root_component(
        &mut self,
        mut node: Option<Self::Node>,
    ) -> Result<Option<Self::Node>, Self::Error> {
        let mut applet = None;
        while let Some(c) = node {
            if self.window(c)? {
                return Ok(Some(c));
            }
            if self.applet(c)? {
                applet = Some(c);
            }
            node = self.parent(c)?;
        }
        Ok(applet)
    }
    fn origin(&mut self, mut node: Option<Self::Node>) -> Result<Point, Self::Error> {
        let mut result = Point::default();
        while let Some(c) = node {
            let top = self.window(c)? || self.applet(c)?;
            let p = self.location(c, top)?;
            result.x = result.x.wrapping_add(p.x);
            result.y = result.y.wrapping_add(p.y);
            if top {
                break;
            }
            node = self.parent(c)?;
        }
        Ok(result)
    }
}

/// Callbacks read the current AWT component hierarchy. Query children after
/// updateUI because the UI delegate can change the hierarchy.
pub trait ComponentTree {
    type Node: Copy;
    type Error;
    fn children(&mut self, c: Self::Node) -> Result<Option<Vec<Self::Node>>, Self::Error>;
    fn visible(&mut self, c: Self::Node) -> Result<bool, Self::Error>;
    fn contains(&mut self, c: Self::Node, p: Point) -> Result<bool, Self::Error>;
    fn location(&mut self, c: Self::Node) -> Result<Point, Self::Error>;
    fn component_at(&mut self, c: Self::Node, p: Point) -> Result<Option<Self::Node>, Self::Error>;
    fn update(&mut self, c: Self::Node) -> Result<Option<Self::Node>, Self::Error>;
    fn refresh(&mut self, c: Self::Node) -> Result<(), Self::Error>;
    fn deepest(&mut self, c: Self::Node, p: Point) -> Result<Option<Self::Node>, Self::Error> {
        if !self.contains(c, p)? {
            return Ok(None);
        }
        let Some(children) = self.children(c)? else {
            return Ok(Some(c));
        };
        for child in children {
            if !self.visible(child)? {
                continue;
            }
            let offset = self.location(child)?;
            let q = Point {
                x: p.x.wrapping_sub(offset.x),
                y: p.y.wrapping_sub(offset.y),
            };
            if let Some(hit) = self.component_at(child, q)?
                && self.visible(hit)?
            {
                return Ok(Some(hit));
            }
        }
        Ok(Some(c))
    }
    fn update_tree(&mut self, c: Self::Node, refresh: bool) -> Result<(), Self::Error> {
        if let Some(popup) = self.update(c)? {
            self.update_tree(popup, true)?;
        }
        if let Some(children) = self.children(c)? {
            for child in children {
                self.update_tree(child, false)?;
            }
        }
        if refresh {
            self.refresh(c)?;
        }
        Ok(())
    }
}

pub struct LabelPlacement {
    pub horizontal: Alignment,
    pub vertical: Alignment,
    pub horizontal_text: Alignment,
    pub vertical_text: Alignment,
    pub gap: i32,
}
impl LabelPlacement {
    /// Only the component-aware overload resolves LEADING and TRAILING.
    pub fn from_constants(va: i32, ha: i32, vt: i32, ht: i32, gap: i32, ltr: Option<bool>) -> Self {
        use Alignment::*;
        let horizontal = |value, default| match (value, ltr) {
            (0, _) => Center,
            (2, _) | (10, Some(true)) | (11, Some(false)) => Left,
            (4, _) | (11, Some(true)) | (10, Some(false)) => Right,
            _ => default,
        };
        let vertical = |value| match value {
            1 => Top,
            0 => Center,
            _ => Bottom,
        };
        Self {
            horizontal: horizontal(ha, Center),
            vertical: vertical(va),
            horizontal_text: horizontal(ht, Right),
            vertical_text: vertical(vt),
            gap,
        }
    }
    pub fn available(&self, width: i32, icon: i32) -> i32 {
        if self.horizontal_text == Alignment::Center {
            width
        } else {
            width.wrapping_sub(icon).wrapping_sub(self.gap)
        }
    }
    pub fn position(&self, view: Rect, image: &mut Rect, t: &mut Rect, bearing: i32) -> Rect {
        use Alignment::*;
        use std::num::Wrapping as W;
        let gap = W(self.gap);
        let iw = W(image.width);
        let ih = W(image.height);
        let tw = W(t.width);
        let th = W(t.height);
        let y = match (self.vertical_text, self.horizontal_text) {
            (Top, Center) => -th - gap,
            (Top, _) => W(0),
            (Bottom, Center) => ih + gap,
            (Bottom, _) => ih - th,
            _ => ih / W(2) - th / W(2),
        };
        let x = match self.horizontal_text {
            Left => -tw - gap,
            Center => iw / W(2) - tw / W(2),
            _ => iw + gap,
        };
        let min_x = x.min(W(image.x));
        let min_y = y.min(W(image.y));
        let width = (x + tw).max(W(image.x) + iw) - min_x;
        let height = (y + th).max(W(image.y) + ih) - min_y;
        let left = W(view.x)
            + match self.horizontal {
                Left => W(0),
                Right => W(view.width) - width,
                _ => W(view.width / 2) - width / W(2),
            };
        let top = W(view.y)
            + match self.vertical {
                Top => W(0),
                Bottom => W(view.height) - height,
                _ => W(view.height / 2) - height / W(2),
            };
        let dx = left - min_x;
        let dy = top - min_y;
        image.x = (W(image.x) + dx).0;
        image.y = (W(image.y) + dy).0;
        t.x = (x + dx - W(bearing)).0;
        t.y = (y + dy).0;
        t.width = (tw + W(bearing)).0;
        Rect::new(left.0, top.0, width.0, height.0)
    }
    /// Number of UTF-16 units preceding the ellipsis for simple text.
    pub fn clip_units<E>(
        &self,
        text: &[u16],
        available: i32,
        dots: i32,
        mut width: impl FnMut(u16) -> Result<i32, E>,
    ) -> Result<usize, E> {
        let limit = available.wrapping_sub(dots);
        if limit <= 0 {
            return Ok(0);
        }
        let mut used = 0i32;
        for (i, &unit) in text.iter().enumerate() {
            used = used.wrapping_add(width(unit)?);
            if used > limit {
                return Ok(i);
            }
        }
        Ok(text.len())
    }
}
