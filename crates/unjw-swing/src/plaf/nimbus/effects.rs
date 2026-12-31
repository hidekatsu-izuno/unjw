//! Nimbus separable blur, colored alpha masks and pixel-budget image cache.
use std::{collections::VecDeque, rc::Rc};
pub struct EffectUtils;
impl EffectUtils {
    pub fn gaussian_kernel(radius: usize) -> Option<Vec<f32>> {
        if radius == 0 {
            return None;
        }
        let sigma = radius as f32 / 3.;
        let denom = 2. * sigma * sigma;
        let root = (denom as f64 * std::f64::consts::PI).sqrt() as f32;
        let mut kernel = Vec::new();
        kernel
            .try_reserve_exact(radius.checked_mul(2)?.checked_add(1)?)
            .ok()?;
        let mut sum = 0.;
        for i in 0..=2 * radius {
            let distance = i.abs_diff(radius) as f32;
            let v = (-(distance * distance) / denom).exp() / root;
            sum += v;
            kernel.push(v)
        }
        for v in &mut kernel {
            *v /= sum
        }
        Some(kernel)
    }
    fn pass(src: &[u8], dst: &mut [u8], width: usize, height: usize, kernel: &[f32]) {
        let radius = kernel.len() / 2;
        for y in 0..height {
            for x in 0..width {
                let mut value = 0.;
                for (i, &weight) in kernel.iter().enumerate() {
                    // The local EffectUtils samples the current pixel outside the row.
                    let col = (x + i)
                        .checked_sub(radius)
                        .filter(|&v| v < width)
                        .unwrap_or(x);
                    value += weight * f32::from(src[y * width + col])
                }
                dst[x * height + y] = (value + 0.5) as u8
            }
        }
    }
    pub fn gaussian_blur(
        src: &[u32],
        width: usize,
        height: usize,
        radius: usize,
    ) -> Option<Vec<u32>> {
        if width.checked_mul(height)? != src.len() {
            return None;
        }
        let kernel = Self::gaussian_kernel(radius)?;
        let mut pixels = vec![0u32; src.len()];
        let mut data = vec![0; src.len()];
        let mut temp = data.clone();
        for shift in [0, 8, 16, 24] {
            for (unit, &pixel) in data.iter_mut().zip(src) {
                *unit = (pixel >> shift) as u8
            }
            Self::pass(&data, &mut temp, width, height, &kernel);
            Self::pass(&temp, &mut data, height, width, &kernel);
            for (pixel, &unit) in pixels.iter_mut().zip(&data) {
                *pixel |= u32::from(unit) << shift
            }
        }
        Some(pixels)
    }
}
#[derive(Clone, Copy, Debug)]
pub struct ShadowEffect {
    pub color: u32,
    pub opacity: f32,
    pub angle: i32,
    pub distance: i32,
    pub spread: i32,
    pub size: usize,
}
impl Default for ShadowEffect {
    fn default() -> Self {
        Self {
            color: 0xff000000,
            opacity: 0.75,
            angle: 135,
            distance: 5,
            spread: 0,
            size: 5,
        }
    }
}
pub trait Effect {
    fn opacity(&self) -> f32;
    fn inner(&self) -> bool;
    fn apply_effect(&self, src: &[u32], width: usize, height: usize) -> Option<Vec<u32>>;
}
pub struct Shadow<const INNER: bool, const GLOW: bool>(pub ShadowEffect);
pub type DropShadowEffect = Shadow<false, false>;
pub type InnerShadowEffect = Shadow<true, false>;
pub type OuterGlowEffect = Shadow<false, true>;
pub type InnerGlowEffect = Shadow<true, true>;
impl<const INNER: bool, const GLOW: bool> Default for Shadow<INNER, GLOW> {
    fn default() -> Self {
        let mut effect = ShadowEffect::default();
        if GLOW {
            effect.distance = 0;
            effect.color = 0xffffffd3
        }
        Self(effect)
    }
}
impl<const INNER: bool, const GLOW: bool> Effect for Shadow<INNER, GLOW> {
    fn opacity(&self) -> f32 {
        self.0.opacity
    }
    fn inner(&self) -> bool {
        INNER
    }
    fn apply_effect(&self, src: &[u32], width: usize, height: usize) -> Option<Vec<u32>> {
        if width.checked_mul(height)? != src.len() {
            return None;
        }
        let s = self.0;
        let angle = (f64::from(s.angle) - 90.).to_radians();
        let dx = (angle.sin() * f64::from(s.distance)) as isize;
        let dy = (angle.cos() * f64::from(s.distance)) as isize;
        let radius = if INNER {
            s.size.checked_mul(2)?
        } else {
            s.size
        };
        let kernel = EffectUtils::gaussian_kernel(radius)?;
        let offset = s.size.checked_add_signed(dx)?;
        let w = width.checked_add(offset)?.checked_add(s.size)?;
        let h = height.checked_add(offset)?;
        let mut mask = vec![if INNER { 255 } else { 0 }; w.checked_mul(h)?];
        for y in 0..height {
            for x in 0..width {
                let alpha = (src[y * width + x] >> 24) as u8;
                mask[(y + offset) * w + x + offset] = if INNER { 255 - alpha } else { alpha };
            }
        }
        let mut temp = vec![0; mask.len()];
        EffectUtils::pass(&mask, &mut temp, w, h, &kernel);
        EffectUtils::pass(&temp, &mut mask, h, w, &kernel);
        let spread = (1. / (1. - 0.01 * s.spread as f32)).min(255.);
        let mut dst = Vec::with_capacity(src.len());
        for y in 0..height {
            for x in 0..width {
                let sample = (y + offset)
                    .checked_add_signed(-dy)
                    .filter(|&row| row < h)
                    .map_or(if INNER { 255 } else { 0 }, |row| {
                        mask[row * w + x + s.size]
                    });
                let mut a = (f32::from(sample) * spread) as u8;
                if INNER {
                    a = a.min((src[y * width + x] >> 24) as u8)
                }
                dst.push((u32::from(a) << 24) | (s.color & 0xffffff))
            }
        }
        Some(dst)
    }
}
struct Image<K> {
    key: K,
    width: usize,
    height: usize,
    pixels: Rc<[u32]>,
}
pub struct ImageCache<K> {
    max_pixels: usize,
    max_single: usize,
    total: usize,
    entries: VecDeque<Image<K>>,
}
impl<K: Eq> Default for ImageCache<K> {
    fn default() -> Self {
        Self::new(2 * 1024 * 1024, 300 * 300)
    }
}
impl<K: Eq> ImageCache<K> {
    pub fn new(max_pixels: usize, max_single: usize) -> Self {
        Self {
            max_pixels,
            max_single,
            total: 0,
            entries: VecDeque::new(),
        }
    }
    pub fn flush(&mut self) {
        self.entries.clear();
        self.total = 0
    }
    pub fn cachable(&self, w: usize, h: usize) -> bool {
        w.checked_mul(h)
            .is_some_and(|n| n < self.max_single && n <= self.max_pixels)
    }
    fn index(&self, key: &K, w: usize, h: usize) -> Option<usize> {
        self.entries
            .iter()
            .position(|e| e.width == w && e.height == h && &e.key == key)
    }
    pub fn get(&mut self, key: &K, w: usize, h: usize) -> Option<Rc<[u32]>> {
        let i = self.index(key, w, h)?;
        let e = self.entries.remove(i)?;
        let data = e.pixels.clone();
        self.entries.push_back(e);
        Some(data)
    }
    pub fn set(&mut self, key: K, width: usize, height: usize, pixels: Rc<[u32]>) -> bool {
        if !self.cachable(width, height) || pixels.len() != width * height {
            return false;
        }
        if let Some(i) = self.index(&key, width, height) {
            self.total -= self.entries.remove(i).unwrap().pixels.len()
        }
        while self.total > self.max_pixels - pixels.len() {
            self.total -= self.entries.pop_front().unwrap().pixels.len()
        }
        self.total += pixels.len();
        self.entries.push_back(Image {
            key,
            width,
            height,
            pixels,
        });
        true
    }
}
use crate::{Rectangle as Rect, border::Insets, panes::Dimension};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PaintType {
    Center,
    Tile,
    Paint9Stretch,
    Paint9Tile,
}
pub struct ImageScalingHelper;
impl ImageScalingHelper {
    pub const PAINT_ALL: u16 = 512;
    pub const PAINT_CENTER: u16 = 16;
    pub fn paint(
        image: Dimension,
        dest: Rect,
        source_insets: Insets,
        dest_insets: Insets,
        mode: PaintType,
        mut mask: u16,
        mut draw: impl FnMut(Rect, Rect),
    ) {
        let (iw, ih) = (image.width, image.height);
        let (w, h) = (dest.width, dest.height);
        if iw <= 0 || ih <= 0 {
            return;
        }
        if mode == PaintType::Center {
            draw(
                Rect::new(0, 0, iw, ih),
                Rect::new(dest.x + (w - iw) / 2, dest.y + (h - ih) / 2, iw, ih),
            );
            return;
        }
        if mode == PaintType::Tile {
            for y in (0..h).step_by(ih as usize) {
                for x in (0..w).step_by(iw as usize) {
                    let (a, b) = (iw.min(w - x), ih.min(h - y));
                    draw(
                        Rect::new(0, 0, a, b),
                        Rect::new(dest.x + x, dest.y + y, a, b),
                    )
                }
            }
            return;
        }
        let edges = |s: i32, d: i32, mut a: i32, mut b: i32, mut l: i32, mut r: i32| {
            if a.saturating_add(b) > s {
                a = s / 2;
                b = a;
                l = a;
                r = a
            }
            if l.saturating_add(r) > d {
                l = (d / 2 - 1).max(0);
                r = l
            }
            ([0, a, s - b, s], [0, l, d - r, d])
        };
        let s = source_insets;
        let d = dest_insets;
        let (sx, dx) = edges(iw, w, s.left, s.right, d.left, d.right);
        let (sy, dy) = edges(ih, h, s.top, s.bottom, d.top, d.bottom);
        if mask & 512 != 0 {
            mask = 511 & !mask
        }
        for (x, y, flag) in [
            (0, 1, 8),
            (0, 0, 1),
            (1, 0, 2),
            (2, 0, 4),
            (2, 1, 32),
            (2, 2, 64),
            (1, 2, 128),
            (0, 2, 256),
            (1, 1, 16),
        ] {
            if mask & flag == 0 {
                continue;
            }
            let src = Rect::new(sx[x], sy[y], sx[x + 1] - sx[x], sy[y + 1] - sy[y]);
            let target = Rect::new(
                dest.x + dx[x],
                dest.y + dy[y],
                dx[x + 1] - dx[x],
                dy[y + 1] - dy[y],
            );
            if [src.width, src.height, target.width, target.height]
                .iter()
                .any(|&n| n <= 0)
            {
                continue;
            }
            if mode == PaintType::Paint9Stretch || (x == 1) == (y == 1) {
                draw(src, target);
                continue;
            }
            let (mut x_offset, mut y_offset) = (0, 0);
            while x_offset < target.width && y_offset < target.height {
                let a = src.width.min(target.width - x_offset);
                let b = src.height.min(target.height - y_offset);
                draw(
                    Rect::new(src.x, src.y, a, b),
                    Rect::new(target.x + x_offset, target.y + y_offset, a, b),
                );
                if x == 1 { x_offset += a } else { y_offset += b }
            }
        }
    }
}
