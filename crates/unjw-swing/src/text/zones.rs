//! Deferred layout and lazily instantiated document sections.
use super::{
    BadLocation,
    view::{BoxView, ChildView, View},
};
use crate::{
    Rectangle, SizeRequirements,
    border::Graphics,
    panes::{Dimension, Point},
    plaf::Bias,
};
use std::{
    cell::{Cell, RefCell},
    collections::VecDeque,
    ops::Range,
    rc::Rc,
};

#[derive(Default)]
pub struct LayoutQueue<'a> {
    work: RefCell<VecDeque<Box<dyn FnOnce() + 'a>>>,
}
impl<'a> LayoutQueue<'a> {
    pub fn add_task(&self, task: impl FnOnce() + 'a) {
        self.work.borrow_mut().push_back(Box::new(task))
    }
    pub fn run_next(&self) -> bool {
        let task = self.work.borrow_mut().pop_front();
        if let Some(task) = task {
            task();
            true
        } else {
            false
        }
    }
    pub fn drain(&self) {
        while self.run_next() {}
    }
}
pub struct AsyncBoxView<'a> {
    pub layout: RefCell<BoxView<'a>>,
    pub estimated: Cell<Option<Dimension>>,
    generation: Cell<u64>,
}
impl<'a> AsyncBoxView<'a> {
    pub fn new(vertical: bool) -> Rc<Self> {
        Rc::new(Self {
            layout: RefCell::new(BoxView::new(vertical)),
            estimated: Cell::new(None),
            generation: Cell::new(0),
        })
    }
    pub fn replace(
        self: &Rc<Self>,
        range: Range<usize>,
        children: Vec<ChildView<'a>>,
        queue: &LayoutQueue<'a>,
    ) {
        self.layout.borrow_mut().composite.replace(range, children);
        self.schedule(queue)
    }
    pub fn schedule(self: &Rc<Self>, queue: &LayoutQueue<'a>) {
        let generation = self.generation.get().wrapping_add(1);
        self.generation.set(generation);
        for index in 0..self.layout.borrow().composite.children.len() {
            let weak = Rc::downgrade(self);
            queue.add_task(move || {
                let Some(view) = weak.upgrade() else { return };
                if generation != view.generation.get() {
                    return;
                }
                let mut layout = view.layout.borrow_mut();
                let Some(child) = layout.composite.children.get_mut(index) else {
                    return;
                };
                let size = child.view.preferred_size();
                let fixed = |v| SizeRequirements::new(v, v, v, 0.5);
                child.horizontal = fixed(size.width);
                child.vertical = fixed(size.height)
            })
        }
        let weak = Rc::downgrade(self);
        queue.add_task(move || {
            if let Some(view) = weak.upgrade() {
                if view.generation.get() == generation {
                    view.estimated.set(None)
                }
            }
        })
    }
}
impl View for AsyncBoxView<'_> {
    fn preferred_size(&self) -> Dimension {
        self.estimated
            .get()
            .unwrap_or_else(|| self.layout.borrow().preferred_size())
    }
    fn model_to_view(
        &self,
        pos: usize,
        r: Rectangle,
        bias: Bias,
    ) -> Result<Rectangle, BadLocation> {
        self.layout.borrow().model_to_view(pos, r, bias)
    }
    fn view_to_model(&self, p: Point, r: Rectangle) -> (usize, Bias) {
        self.layout.borrow().view_to_model(p, r)
    }
    fn paint(
        &self,
        g: &mut dyn Graphics,
        r: Rectangle,
        selection: Range<usize>,
        fg: u32,
        selected: u32,
    ) {
        self.layout.borrow().paint(g, r, selection, fg, selected)
    }
}

struct Zone<'a> {
    range: Range<usize>,
    size: Cell<Dimension>,
    view: RefCell<Option<Rc<dyn View + 'a>>>,
}
pub struct ZoneView<'a> {
    max_size: usize,
    max_loaded: usize,
    zones: Vec<Zone<'a>>,
    loaded: RefCell<VecDeque<usize>>,
    factory: Box<dyn Fn(Range<usize>) -> Rc<dyn View + 'a> + 'a>,
}
impl<'a> ZoneView<'a> {
    pub fn new(factory: impl Fn(Range<usize>) -> Rc<dyn View + 'a> + 'a) -> Self {
        Self {
            max_size: 8192,
            max_loaded: 3,
            zones: vec![],
            loaded: RefCell::default(),
            factory: Box::new(factory),
        }
    }
    pub fn set_maximum_zone_size(&mut self, size: usize) {
        self.max_size = size.max(1)
    }
    pub fn set_max_zones_loaded(&mut self, count: usize) -> bool {
        if count == 0 {
            return false;
        }
        self.max_loaded = count;
        self.unload_old_zones();
        true
    }
    fn unload_old_zones(&self) {
        let mut loaded = self.loaded.borrow_mut();
        while loaded.len() > self.max_loaded {
            let index = loaded.pop_front().unwrap();
            self.zones[index].view.borrow_mut().take();
        }
    }
    pub fn ranges(&self) -> impl Iterator<Item = Range<usize>> + '_ {
        self.zones.iter().map(|z| z.range.clone())
    }
    pub fn is_loaded(&self, index: usize) -> bool {
        self.zones
            .get(index)
            .is_some_and(|z| z.view.borrow().is_some())
    }
    pub fn partition(
        &mut self,
        paragraph_ends: &[usize],
        estimate: Dimension,
    ) -> Result<(), BadLocation> {
        let end = paragraph_ends.last().copied().unwrap_or(0);
        if let Some(pair) = paragraph_ends.windows(2).find(|w| w[1] <= w[0]) {
            return Err(BadLocation(pair[1]));
        }
        self.zones.clear();
        self.loaded.get_mut().clear();
        let mut index = 0;
        let mut start = 0usize;
        while index < paragraph_ends.len() {
            let target = start.saturating_add(self.max_size / 2);
            let mut last = if end <= self.max_size {
                paragraph_ends.len() - 1
            } else {
                paragraph_ends
                    .partition_point(|&e| e <= target)
                    .min(paragraph_ends.len() - 1)
            };
            if last > index && paragraph_ends[last] - start > self.max_size {
                last -= 1
            }
            let stop = paragraph_ends[last];
            let height = estimate
                .height
                .saturating_mul((last - index + 1).min(i32::MAX as usize) as i32);
            self.zones.push(Zone {
                range: start..stop,
                size: Cell::new(Dimension::new(estimate.width, height)),
                view: RefCell::default(),
            });
            start = stop;
            index = last + 1
        }
        Ok(())
    }
    fn load(&self, index: usize) -> Rc<dyn View + 'a> {
        let z = &self.zones[index];
        if let Some(v) = z.view.borrow().as_ref() {
            return v.clone();
        }
        let view = (self.factory)(z.range.clone());
        z.size.set(view.preferred_size());
        z.view.replace(Some(view.clone()));
        self.loaded.borrow_mut().push_back(index);
        self.unload_old_zones();
        view
    }
    fn allocation(&self, index: usize, mut r: Rectangle) -> Rectangle {
        for z in &self.zones[..index] {
            r.y = r.y.saturating_add(z.size.get().height)
        }
        r.height = self.zones[index].size.get().height;
        r
    }
}
impl View for ZoneView<'_> {
    fn preferred_size(&self) -> Dimension {
        self.zones.iter().fold(Dimension::default(), |s, z| {
            let d = z.size.get();
            Dimension::new(s.width.max(d.width), s.height.saturating_add(d.height))
        })
    }
    fn model_to_view(
        &self,
        pos: usize,
        r: Rectangle,
        bias: Bias,
    ) -> Result<Rectangle, BadLocation> {
        let at = if bias == Bias::Backward {
            pos.saturating_sub(1)
        } else {
            pos
        };
        let i = self.zones.partition_point(|z| z.range.end <= at);
        let z = self.zones.get(i).ok_or(BadLocation(pos))?;
        self.load(i)
            .model_to_view(pos - z.range.start, self.allocation(i, r), bias)
    }
    fn view_to_model(&self, p: Point, r: Rectangle) -> (usize, Bias) {
        let mut y = r.y;
        for (i, z) in self.zones.iter().enumerate() {
            y = y.saturating_add(z.size.get().height);
            if p.y < y || i + 1 == self.zones.len() {
                let (offset, bias) = self.load(i).view_to_model(p, self.allocation(i, r));
                return (z.range.start + offset.min(z.range.len()), bias);
            }
        }
        (0, Bias::Forward)
    }
    fn paint(
        &self,
        g: &mut dyn Graphics,
        r: Rectangle,
        selection: Range<usize>,
        fg: u32,
        selected: u32,
    ) {
        let mut y = r.y;
        for (i, z) in self.zones.iter().enumerate() {
            if y >= r.y.saturating_add(r.height) {
                break;
            }
            let v = self.load(i);
            let h = z.size.get().height;
            let local = |p: usize| p.saturating_sub(z.range.start).min(z.range.len());
            v.paint(
                g,
                Rectangle::new(r.x, y, r.width, h),
                local(selection.start)..local(selection.end),
                fg,
                selected,
            );
            y = y.saturating_add(h)
        }
    }
}
