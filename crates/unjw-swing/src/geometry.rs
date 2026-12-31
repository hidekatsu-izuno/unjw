//! Rectangle operations used by SwingUtilities and borders. Keep Java's
//! signed 32-bit arithmetic even for bounds near the edges of the screen.
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rectangle {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}
impl Rectangle {
    pub fn new(x: i32, y: i32, width: i32, height: i32) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }
    fn right(self) -> i32 {
        self.x.wrapping_add(self.width)
    }
    fn bottom(self) -> i32 {
        self.y.wrapping_add(self.height)
    }
    fn edges(x: i32, y: i32, right: i32, bottom: i32) -> Self {
        Self::new(x, y, right.wrapping_sub(x), bottom.wrapping_sub(y))
    }
    pub fn contains(self, b: Self) -> bool {
        self.x <= b.x && self.y <= b.y && self.right() >= b.right() && self.bottom() >= b.bottom()
    }
    pub fn intersection(self, b: Self) -> Self {
        let r = Self::edges(
            self.x.max(b.x),
            self.y.max(b.y),
            self.right().min(b.right()),
            self.bottom().min(b.bottom()),
        );
        if r.width < 0 || r.height < 0 {
            Self::default()
        } else {
            r
        }
    }
    /// Component bounds in child-to-parent order, stopping before a Window
    /// or Applet. The root's position does not affect its own local clip.
    pub fn visible_in_hierarchy(path: &[Self]) -> Option<Self> {
        let (root, children) = path.split_last()?;
        let mut clip = Self::new(0, 0, root.width, root.height);
        for child in children.iter().rev() {
            clip.x = clip.x.wrapping_sub(child.x);
            clip.y = clip.y.wrapping_sub(child.y);
            clip = clip.intersection(Self::new(0, 0, child.width, child.height));
        }
        Some(clip)
    }
    pub fn union(self, b: Self) -> Self {
        Self::edges(
            self.x.min(b.x),
            self.y.min(b.y),
            self.right().max(b.right()),
            self.bottom().max(b.bottom()),
        )
    }
    pub fn inset(self, top: i32, left: i32, bottom: i32, right: i32) -> Self {
        Self::edges(
            self.x.wrapping_add(left),
            self.y.wrapping_add(top),
            self.right().wrapping_sub(right),
            self.bottom().wrapping_sub(bottom),
        )
    }
    pub fn difference(self, b: Self) -> Vec<Self> {
        let clip = self.intersection(b);
        let mut parts = Vec::new();
        if clip.width <= 0 || clip.height <= 0 || clip == self {
            return parts;
        }
        let mut push = |x, y, r, d| {
            let rect = Self::edges(x, y, r, d);
            if rect.width > 0 && rect.height > 0 {
                parts.push(rect);
            }
        };
        let (x, y, r, d) = (self.x, self.y, self.right(), self.bottom());
        let (left, top, right, bottom) = (clip.x, clip.y, clip.right(), clip.bottom());
        // When a subtraction crosses a vertical edge, keep the full-width
        // horizontal strips. Otherwise emit the left and right strips first/last.
        if self.contains(b) || (b.x > x && b.right() <= r) {
            push(x, y, left, d);
            push(left, y, right, top);
            push(left, bottom, right, d);
            push(right, y, r, d);
        } else {
            push(x, y, r, top);
            push(x, top, left, bottom);
            push(right, top, r, bottom);
            push(x, bottom, r, d);
        }
        parts
    }
}

/// Return one rectangle and the count of results. Difference has at most
/// four pieces. The caller allocates the Java objects in its own heap.
pub fn rectangle_operation(
    op: i32,
    index: i32,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    bx: i32,
    by: i32,
    bw: i32,
    bh: i32,
) -> (i32, i32, i32, i32, i32) {
    let a = Rectangle::new(x, y, w, h);
    let b = Rectangle::new(bx, by, bw, bh);
    let (r, count) = match op {
        0 => (a, i32::from(a.contains(b))),
        1 => (a.intersection(b), 1),
        2 => (a.union(b), 1),
        3 => {
            let parts = a.difference(b);
            (
                parts.get(index as usize).copied().unwrap_or_default(),
                parts.len() as i32,
            )
        }
        4 => (a.inset(bx, by, bw, bh), 1),
        _ => (Rectangle::default(), 0),
    };
    (r.x, r.y, r.width, r.height, count)
}
