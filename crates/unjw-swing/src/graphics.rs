//! Icon and debug drawing through the same AWT graphics interface as the UIs.
use crate::{Rectangle, border::Graphics, panes::Dimension};
use std::collections::HashMap;

pub trait Painter<C> {
    fn paint(&self, g: &mut dyn Graphics, object: &C, width: i32, height: i32);
}
impl<C, F: Fn(&mut dyn Graphics, &C, i32, i32)> Painter<C> for F {
    fn paint(&self, g: &mut dyn Graphics, object: &C, width: i32, height: i32) {
        self(g, object, width, height)
    }
}
pub trait Icon {
    fn icon_width(&self) -> i32;
    fn icon_height(&self) -> i32;
    fn paint_icon(&self, component: Option<usize>, g: &mut dyn Graphics, x: i32, y: i32);
}
pub struct ImageIcon {
    pub description: Option<String>,
    pub image_observer: Option<usize>,
    image: Option<usize>,
    size: Dimension,
    load_status: i32,
}
impl Default for ImageIcon {
    fn default() -> Self {
        Self {
            description: None,
            image_observer: None,
            image: None,
            size: Dimension::new(-1, -1),
            load_status: 0,
        }
    }
}
pub enum ImageSource<'a> {
    File(&'a str),
    Url(&'a str),
    Bytes(&'a [u8]),
    Image(usize),
}
pub struct LoadedImage {
    pub image: usize,
    pub size: Dimension,
    pub status: i32,
    pub comment: Option<String>,
}
/// The host owns the AWT image, observer and MediaTracker for a load.
pub trait ImageTracker {
    type Error;
    fn add(&mut self) -> Result<(), Self::Error>;
    fn wait(&mut self) -> Result<(), Self::Error>;
    fn status(&mut self) -> Result<i32, Self::Error>;
    fn remove(&mut self) -> Result<(), Self::Error>;
    fn size(&mut self) -> Result<Dimension, Self::Error>;
}
impl ImageIcon {
    pub fn track<T: ImageTracker>(host: &mut T) -> Result<(i32, Dimension), T::Error> {
        host.add()?;
        let status = host.wait().and_then(|_| host.status());
        let removed = host.remove();
        let status = status?;
        removed?;
        Ok((status, host.size()?))
    }
    pub fn load(
        source: ImageSource<'_>,
        description: Option<String>,
        loader: impl FnOnce(&ImageSource<'_>) -> LoadedImage,
    ) -> Self {
        let image = loader(&source);
        let description = description.or_else(|| match source {
            ImageSource::File(s) | ImageSource::Url(s) => Some(s.to_owned()),
            _ => image.comment.clone(),
        });
        let mut result = Self {
            description,
            ..Default::default()
        };
        result.set_image(image);
        result
    }
    pub fn set_image(&mut self, image: LoadedImage) {
        self.image = Some(image.image);
        self.size = image.size;
        self.load_status = image.status
    }
    pub fn image(&self) -> Option<usize> {
        self.image
    }
    pub fn image_load_status(&self) -> i32 {
        self.load_status
    }
}
impl Icon for ImageIcon {
    fn icon_height(&self) -> i32 {
        self.size.height
    }
    fn icon_width(&self) -> i32 {
        self.size.width
    }
    fn paint_icon(&self, component: Option<usize>, g: &mut dyn Graphics, x: i32, y: i32) {
        if let Some(image) = self.image {
            g.image(
                image,
                Rectangle::new(x, y, self.size.width, self.size.height),
                self.image_observer.or(component),
            )
        }
    }
}
pub trait GraphicsWrapper {
    fn is_drawing_buffer(&self) -> bool;
    fn sub_graphics(&mut self) -> &mut dyn Graphics;
}
pub struct DebugGraphicsFilter(pub u32);
impl DebugGraphicsFilter {
    pub fn filter_rgb(&self, rgb: u32) -> u32 {
        self.0 | (rgb & 0xff000000)
    }
}
#[derive(Default)]
pub struct DebugGraphicsObserver {
    last_info: i32,
}
impl DebugGraphicsObserver {
    pub fn all_bits_present(&self) -> bool {
        self.last_info & 32 != 0
    }
    pub fn image_has_problem(&self) -> bool {
        self.last_info & (64 | 128) != 0
    }
    pub fn image_update(&mut self, flags: i32) -> bool {
        self.last_info = flags;
        true
    }
}
pub struct DebugGraphicsInfo {
    pub flash_color: u32,
    pub flash_time: u64,
    pub flash_count: usize,
    components: HashMap<usize, i32>,
}
impl Default for DebugGraphicsInfo {
    fn default() -> Self {
        Self {
            flash_color: 0xffff0000,
            flash_time: 100,
            flash_count: 2,
            components: HashMap::new(),
        }
    }
}
impl DebugGraphicsInfo {
    pub fn set_debug_options(&mut self, id: usize, options: i32) {
        if options > 0 {
            self.components.insert(id, options);
        } else if options < 0 {
            self.components.remove(&id);
        }
    }
    pub fn debug_options(&self, id: usize) -> i32 {
        self.components.get(&id).copied().unwrap_or(0)
    }
    pub fn should_component_debug(&self, path: &[usize]) -> i32 {
        path.iter().fold(0, |v, &id| v | self.debug_options(id))
    }
    pub fn debug_component_count(&self) -> usize {
        self.components.len()
    }
}
pub struct DebugGraphics<'a> {
    pub graphics: &'a mut dyn Graphics,
    pub info: &'a DebugGraphicsInfo,
    pub buffer: Option<&'a mut dyn Graphics>,
    pub log: Vec<String>,
    options: i32,
    pub flash_wait: Option<&'a dyn Fn(u64)>,
    pub filter_image: Option<&'a dyn Fn(usize, u32) -> usize>,
}
impl<'a> DebugGraphics<'a> {
    pub const LOG_OPTION: i32 = 1;
    pub const FLASH_OPTION: i32 = 2;
    pub const BUFFERED_OPTION: i32 = 4;
    pub const NONE_OPTION: i32 = -1;
    pub fn new(
        graphics: &'a mut dyn Graphics,
        info: &'a DebugGraphicsInfo,
        path: &[usize],
    ) -> Self {
        Self {
            graphics,
            info,
            options: info.should_component_debug(path),
            buffer: None,
            log: vec![],
            flash_wait: None,
            filter_image: None,
        }
    }
    pub fn set_debug_options(&mut self, v: i32) {
        if v == Self::NONE_OPTION {
            self.options = 0
        } else {
            self.options |= v
        }
    }
    pub fn debug_options(&self) -> i32 {
        self.options
    }
    fn draw(
        &mut self,
        description: impl FnOnce() -> String,
        render: impl Fn(&mut dyn Graphics, Option<u32>),
    ) {
        if self.options & Self::LOG_OPTION != 0 {
            self.log.push(description())
        }
        if let Some(debug) = self.buffer.as_deref_mut() {
            if self.options & Self::BUFFERED_OPTION != 0 {
                render(debug, None)
            }
        } else if self.options & Self::FLASH_OPTION != 0 {
            for i in 0..self.info.flash_count.saturating_mul(2).saturating_sub(1) {
                render(self.graphics, (i % 2 == 0).then_some(self.info.flash_color));
                if let Some(wait) = self.flash_wait {
                    wait(self.info.flash_time)
                }
            }
        }
        render(self.graphics, None)
    }
}
impl GraphicsWrapper for DebugGraphics<'_> {
    fn is_drawing_buffer(&self) -> bool {
        self.buffer.is_some()
    }
    fn sub_graphics(&mut self) -> &mut dyn Graphics {
        self.graphics
    }
}
impl Graphics for DebugGraphics<'_> {
    fn line(&mut self, color: u32, x: i32, y: i32, u: i32, v: i32) {
        self.draw(
            || format!("line ({x},{y}) ({u},{v})"),
            |g, c| g.line(c.unwrap_or(color), x, y, u, v),
        )
    }
    fn fill(&mut self, color: u32, r: Rectangle) {
        self.draw(
            || format!("fill {r:?}"),
            |g, c| g.fill(c.unwrap_or(color), r),
        )
    }
    fn stroke(&mut self, color: u32, r: Rectangle, width: f32, radius: i32) {
        self.draw(
            || format!("stroke {r:?}"),
            |g, c| g.stroke(c.unwrap_or(color), r, width, radius),
        )
    }
    fn label(&mut self, text: &str, color: u32, r: Rectangle) {
        self.draw(
            || format!("text {text:?} {r:?}"),
            |g, c| g.label(text, c.unwrap_or(color), r),
        )
    }
    fn tile(&mut self, icon: usize, r: Rectangle, origin: (i32, i32)) {
        let filter = self.filter_image;
        self.draw(
            || format!("tile {icon} {r:?}"),
            |g, c| g.tile(c.zip(filter).map_or(icon, |(v, f)| f(icon, v)), r, origin),
        )
    }
    fn image(&mut self, image: usize, r: Rectangle, observer: Option<usize>) {
        let filter = self.filter_image;
        self.draw(
            || format!("image {image} {r:?}"),
            |g, c| {
                g.image(
                    c.zip(filter).map_or(image, |(v, f)| f(image, v)),
                    r,
                    observer,
                )
            },
        )
    }
    fn exclude(&mut self, r: Rectangle) {
        if let Some(debug) = self.buffer.as_deref_mut() {
            debug.exclude(r)
        }
        self.graphics.exclude(r)
    }
    fn restore_clip(&mut self) {
        if let Some(debug) = self.buffer.as_deref_mut() {
            debug.restore_clip()
        }
        self.graphics.restore_clip()
    }
}

/// Public Graphics and component operations used by JComponent.paint.
/// Each stage can be overridden by the application, including when printing.
pub trait ComponentPaint {
    type Surface: Copy;
    type Error;
    fn component_graphics(&mut self, source: Self::Surface) -> Result<Self::Surface, Self::Error>;
    fn create(&mut self, source: Self::Surface) -> Result<Self::Surface, Self::Error>;
    fn has_clip(&mut self, surface: Self::Surface) -> Result<bool, Self::Error>;
    fn set_clip(&mut self, surface: Self::Surface, rect: Rectangle) -> Result<(), Self::Error>;
    fn paint_component(&mut self, surface: Self::Surface) -> Result<(), Self::Error>;
    fn paint_border(&mut self, surface: Self::Surface) -> Result<(), Self::Error>;
    fn paint_children(&mut self, surface: Self::Surface) -> Result<(), Self::Error>;
    fn dispose(&mut self, surface: Self::Surface) -> Result<(), Self::Error>;
}

pub fn paint_component_tree<P: ComponentPaint>(
    host: &mut P,
    source: P::Surface,
    size: Dimension,
) -> Result<(), P::Error> {
    if size.width <= 0 || size.height <= 0 {
        return Ok(());
    }
    let graphics = host.component_graphics(source)?;
    let copy = host.create(graphics)?;
    let result = (|| {
        if !host.has_clip(copy)? {
            host.set_clip(copy, Rectangle::new(0, 0, size.width, size.height))?;
        }
        host.paint_component(copy)?;
        host.paint_border(copy)?;
        host.paint_children(copy)
    })();
    host.dispose(copy)?;
    result
}

/// Public AWT properties and Swing notifications. A font change uses
/// reference identity, while a color change uses Color.equals.
pub trait VisualProperty {
    type Value: Copy;
    type Error;
    fn get(&mut self) -> Result<Option<Self::Value>, Self::Error>;
    fn assign(&mut self, value: Option<Self::Value>) -> Result<(), Self::Error>;
    fn equal(
        &mut self,
        first: Self::Value,
        other: Option<Self::Value>,
    ) -> Result<bool, Self::Error>;
    fn visible_data(&mut self, old: Option<Self::Value>) -> Result<(), Self::Error>;
    fn revalidate(&mut self) -> Result<(), Self::Error>;
    fn repaint(&mut self) -> Result<(), Self::Error>;

    fn change(&mut self, value: Option<Self::Value>, font: bool) -> Result<(), Self::Error> {
        let previous = self.get()?;
        self.assign(value)?;
        let same = match (previous, value) {
            (None, None) => true,
            (Some(old), _) => self.equal(old, value)?,
            (None, Some(new)) => !font && self.equal(new, None)?,
        };
        if !same {
            if font {
                self.revalidate()?;
            } else {
                self.visible_data(previous)?;
            }
            self.repaint()?;
        }
        Ok(())
    }
}

/// Swing repaints the exposed part of the parent on hide only if the
/// component was showing. AWT setVisible(false) dispatches to hide().
pub trait Visibility {
    type Error;
    fn visible(&mut self) -> Result<bool, Self::Error>;
    fn showing(&mut self) -> Result<bool, Self::Error>;
    fn awt_visible(&mut self, show: bool) -> Result<(), Self::Error>;
    fn awt_hide(&mut self) -> Result<(), Self::Error>;
    fn repaint_parent(&mut self) -> Result<(), Self::Error>;
    fn revalidate(&mut self) -> Result<(), Self::Error>;
    fn validate_root(&mut self) -> Result<bool, Self::Error>;
    fn revalidate_parent(&mut self) -> Result<(), Self::Error>;

    fn set_visible(&mut self, show: bool) -> Result<(), Self::Error> {
        if show != self.visible()? {
            self.awt_visible(show)?;
            if show {
                self.repaint_parent()?;
                self.revalidate()?;
            }
            if self.validate_root()? {
                self.revalidate_parent()?;
            }
        }
        Ok(())
    }

    fn hide(&mut self) -> Result<(), Self::Error> {
        let showing = self.showing()?;
        self.awt_hide()?;
        if showing {
            self.repaint_parent()?;
            self.revalidate()?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod visual_tests {
    use super::{Visibility, VisualProperty};
    #[derive(Default)]
    struct View {
        calls: Vec<&'static str>,
        visible: bool,
        value: Option<u32>,
        font: bool,
    }
    impl VisualProperty for View {
        type Value = u32;
        type Error = ();
        fn get(&mut self) -> Result<Option<u32>, ()> {
            Ok(self.value)
        }
        fn assign(&mut self, v: Option<u32>) -> Result<(), ()> {
            self.calls.push("assign");
            self.value = v;
            Ok(())
        }
        fn equal(&mut self, a: u32, b: Option<u32>) -> Result<bool, ()> {
            Ok(b.is_some_and(|b| if self.font { a == b } else { a % 10 == b % 10 }))
        }
        fn visible_data(&mut self, _: Option<u32>) -> Result<(), ()> {
            self.calls.push("data");
            Ok(())
        }
        fn revalidate(&mut self) -> Result<(), ()> {
            self.calls.push("layout");
            Ok(())
        }
        fn repaint(&mut self) -> Result<(), ()> {
            self.calls.push("paint");
            Ok(())
        }
    }
    impl Visibility for View {
        type Error = ();
        fn visible(&mut self) -> Result<bool, ()> {
            Ok(self.visible)
        }
        fn showing(&mut self) -> Result<bool, ()> {
            Ok(self.visible)
        }
        fn awt_visible(&mut self, show: bool) -> Result<(), ()> {
            if show {
                self.visible = true;
                Ok(())
            } else {
                self.hide()
            }
        }
        fn awt_hide(&mut self) -> Result<(), ()> {
            self.visible = false;
            Ok(())
        }
        fn repaint_parent(&mut self) -> Result<(), ()> {
            self.calls.push("expose");
            Ok(())
        }
        fn revalidate(&mut self) -> Result<(), ()> {
            self.calls.push("layout");
            Ok(())
        }
        fn validate_root(&mut self) -> Result<bool, ()> {
            Ok(true)
        }
        fn revalidate_parent(&mut self) -> Result<(), ()> {
            self.calls.push("parent");
            Ok(())
        }
    }
    #[test]
    fn colors_compare_by_value_and_fonts_by_identity() {
        let mut v = View::default();
        v.change(Some(1), false).unwrap();
        v.change(Some(11), false).unwrap();
        assert_eq!(v.calls, ["assign", "data", "paint", "assign"]);
        v.calls.clear();
        v.font = true;
        v.change(Some(11), true).unwrap();
        v.change(Some(1), true).unwrap();
        assert_eq!(v.calls, ["assign", "assign", "layout", "paint"]);
    }
    #[test]
    fn validate_root_revalidates_its_parent_once_per_transition() {
        let mut v = View::default();
        for show in [true, false] {
            v.set_visible(show).unwrap();
            v.set_visible(show).unwrap();
            assert_eq!(v.calls, ["expose", "layout", "parent"]);
            v.calls.clear();
        }
    }
}
