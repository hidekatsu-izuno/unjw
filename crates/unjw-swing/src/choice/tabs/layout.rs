//! Tab runs are ordered from the content edge outwards. Metal deliberately
//! leaves the selected run in place and does not stretch the outer run.
use crate::{Rectangle, border::Insets, choice::Placement, panes::Dimension};
mod measured;
pub use measured::Measurements;

#[derive(Clone, Copy, Debug, Default)]
pub struct TabMeasure {
    pub title_width: i32,
    pub icon: Option<Dimension>,
    pub header: Option<Dimension>,
    pub content: Dimension,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct TabLayout {
    pub metal: bool,
    pub nimbus: bool,
    pub placement: Placement,
    pub scroll: bool,
    pub rtl: bool,
    pub selected: i32,
    pub font_height: i32,
    pub size: Dimension,
    pub border: Insets,
}

#[derive(Debug, Default)]
pub struct TabBounds {
    pub runs: usize,
    pub tabs: Vec<Rectangle>,
    pub content: Rectangle,
    pub preferred: Dimension,
}

impl TabBounds {
    pub fn index_at(&self, x: i32, y: i32) -> i32 {
        self.tabs
            .iter()
            .position(|r| {
                x >= r.x
                    && y >= r.y
                    && x < r.x.saturating_add(r.width)
                    && y < r.y.saturating_add(r.height)
            })
            .map_or(-1, |i| i as i32)
    }
}

fn wrap(sizes: &[i32], limit: i32, scroll: bool) -> Vec<std::ops::Range<usize>> {
    let mut runs = Vec::new();
    let mut start = 0;
    let mut used = 0i32;
    for (i, &size) in sizes.iter().enumerate() {
        if !scroll && used != 0 && used.saturating_add(size) > limit {
            runs.push(start..i);
            start = i;
            used = 0;
        }
        used = used.saturating_add(size);
    }
    if start < sizes.len() {
        runs.push(start..sizes.len());
    }
    runs
}

impl TabLayout {
    pub fn calculate(&self, tabs: &[TabMeasure], minimum: bool) -> TabBounds {
        self.calculate_with_runs(tabs, minimum).0
    }
    /// Preserve the run order for UI subclasses that inspect tabRuns.
    pub fn calculate_with_runs(
        &self,
        tabs: &[TabMeasure],
        minimum: bool,
    ) -> (TabBounds, Vec<i32>, Dimension) {
        self.calculate_measured(tabs, minimum, None)
    }
    pub fn calculate_measured(
        &self,
        tabs: &[TabMeasure],
        minimum: bool,
        measurements: Option<&Measurements>,
    ) -> (TabBounds, Vec<i32>, Dimension) {
        let measured = measurements.filter(|m| m.spans.len() == tabs.len());
        use Placement::*;
        let horizontal = matches!(self.placement, Top | Bottom);
        let [t, l, b, r] = if self.metal {
            [2, 2, 0, 6]
        } else if self.nimbus {
            [3, 10, 4, 10]
        } else {
            [3, 2, 0, 2]
        };
        let [top, left, bottom, right] = match self.placement {
            Top => [t, l, b, r],
            Bottom => [b, l, t, r],
            Left => [l, t, r, b],
            Right => [l, b, r, t],
        };
        let [top, left, bottom, right] = measured.map_or([top, left, bottom, right], |m| {
            let i = m.area;
            [i.top, i.left, i.bottom, i.right]
        });
        let border = self.border;
        let [ct, cl, cb, cr] = if self.nimbus {
            [0; 4]
        } else if self.metal {
            [4, 2, 3, 3]
        } else {
            [2, 2, 3, 3]
        };
        let [ct, cl, cb, cr] = measured.map_or([ct, cl, cb, cr], |m| {
            let i = m.content;
            [i.top, i.left, i.bottom, i.right]
        });
        let mut max = Dimension::default();
        let mut content = Dimension::default();
        let mut spans = Vec::with_capacity(tabs.len());
        let mut tall = false;
        for (idx, tab) in tabs.iter().enumerate() {
            content.width = content.width.max(tab.content.width);
            content.height = content.height.max(tab.content.height);
            if let Some(m) = measured {
                let span = m.spans[idx];
                spans.push(span);
                if horizontal {
                    max.width = max.width.max(span);
                    max.height = m.cross;
                } else {
                    max.width = m.cross;
                    max.height = max.height.max(span);
                }
                continue;
            }
            let icon = tab.icon.unwrap_or_default();
            tall |= icon.height > self.font_height;
            let mut d = tab.header.unwrap_or_else(|| {
                Dimension::new(
                    tab.title_width
                        .saturating_add(icon.width)
                        .saturating_add(if tab.icon.is_some() { 4 } else { 0 }),
                    self.font_height.max(icon.height),
                )
            });
            d.width = d.width.saturating_add(if self.metal {
                21
            } else if self.nimbus {
                16
            } else {
                11
            });
            d.height = d.height.saturating_add(if self.nimbus { 7 } else { 3 });
            max.width = max.width.max(d.width);
            max.height = max.height.max(d.height);
            spans.push(if horizontal { d.width } else { d.height });
        }
        if tall && self.metal {
            max.height -= 1;
        }
        let axis = if horizontal { max.width } else { max.height };
        let cross = if horizontal { max.height } else { max.width };
        let overlap = if let Some(m) = measured {
            m.overlay
        } else if self.metal {
            if horizontal {
                0
            } else {
                max.height.min(max.width) / 2
            }
        } else if self.nimbus {
            0
        } else {
            2
        };
        let step = cross.wrapping_sub(overlap);
        let width = self
            .size
            .width
            .wrapping_sub(border.left)
            .wrapping_sub(border.right);
        let height = self
            .size
            .height
            .wrapping_sub(border.top)
            .wrapping_sub(border.bottom);
        let (total, pad) = if horizontal {
            (width, left.wrapping_add(right))
        } else {
            (height, top.wrapping_add(bottom))
        };
        let extent = |n: usize| {
            if n == 0 {
                0
            } else {
                (n as i32)
                    .saturating_mul(step)
                    .saturating_add(overlap)
                    .saturating_add(if horizontal {
                        top.wrapping_add(bottom)
                    } else {
                        left.wrapping_add(right)
                    })
            }
        };
        if horizontal {
            content.width = content.width.max(axis);
        } else {
            content.height = content.height.max(axis);
        }
        let preferred_axis = if !minimum && total > 0 {
            total
        } else if horizontal {
            content.width
        } else {
            content.height
        };
        let pref_runs = wrap(&spans, preferred_axis.saturating_sub(pad), self.scroll);
        let extra = extent(pref_runs.len());
        let preferred = Dimension::new(
            content
                .width
                .wrapping_add(border.left)
                .wrapping_add(border.right)
                .wrapping_add(cl.wrapping_add(cr))
                .wrapping_add(if horizontal { 0 } else { extra }),
            content
                .height
                .wrapping_add(border.top)
                .wrapping_add(border.bottom)
                .wrapping_add(ct.wrapping_add(cb))
                .wrapping_add(if horizontal { extra } else { 0 }),
        );
        let limit = total.saturating_sub(pad);
        let mut runs = wrap(&spans, limit, self.scroll);
        if runs.len() > 1 && (horizontal || !self.metal) {
            let mut weight = 1.25;
            let mut i = runs.len() - 1;
            loop {
                let used = spans[runs[i].clone()]
                    .iter()
                    .copied()
                    .fold(0i32, i32::saturating_add);
                let threshold = (axis as f64 * weight * if horizontal { 1.0 } else { 2.0 }) as i32;
                if runs[i - 1].len() > 1 && limit.saturating_sub(used) > threshold {
                    runs[i - 1].end -= 1;
                    runs[i].start -= 1;
                } else if i == runs.len() - 1 {
                    break;
                }
                if i > 1 {
                    i -= 1;
                } else {
                    i = runs.len() - 1;
                    weight += 0.25;
                }
            }
        }
        if !self.metal
            && let Some(i) = runs
                .iter()
                .position(|r| r.contains(&(self.selected as usize)))
        {
            runs.rotate_left(i);
        }
        let mut rects = vec![Rectangle::default(); tabs.len()];
        for (run, range) in runs.iter().enumerate() {
            let offset = ((runs.len() - 1 - run) as i32).saturating_mul(step);
            let used = spans[range.clone()]
                .iter()
                .copied()
                .fold(0i32, i32::saturating_add);
            let fill = runs.len() > 1 && (!self.metal || run + 1 < runs.len()) && used > 0;
            let factor = limit.saturating_sub(used) as f32 / used.max(1) as f32;
            let mut cursor = 0i32;
            for i in range.clone() {
                let mut span = spans[i];
                if fill {
                    span = if i + 1 == range.end {
                        limit.saturating_sub(cursor)
                    } else {
                        span.saturating_add((span as f32 * factor + 0.5).floor() as i32)
                    };
                }
                let x = border.left.wrapping_add(left);
                let y = border.top.wrapping_add(top);
                rects[i] = if horizontal {
                    let x = x.wrapping_add(cursor);
                    let x = if self.rtl {
                        self.size
                            .width
                            .wrapping_sub(border.right)
                            .wrapping_sub(right)
                            .wrapping_sub(x)
                            .wrapping_sub(span)
                    } else {
                        x
                    };
                    let y = if self.placement == Bottom {
                        self.size
                            .height
                            .wrapping_sub(border.bottom)
                            .wrapping_sub(bottom)
                            .wrapping_sub(cross)
                            .wrapping_sub(offset)
                    } else {
                        y.wrapping_add(offset)
                    };
                    Rectangle::new(x, y, span, cross)
                } else {
                    let x = if self.placement == Right {
                        self.size
                            .width
                            .wrapping_sub(border.right)
                            .wrapping_sub(right)
                            .wrapping_sub(cross)
                            .wrapping_sub(offset)
                    } else {
                        x.wrapping_add(offset)
                    };
                    Rectangle::new(x, y.wrapping_add(cursor), cross, span)
                };
                cursor = cursor.saturating_add(span);
            }
        }
        if let Some(m) = measured {
            m.pad(self, &mut rects);
            m.apply_overlap(self, &mut rects, &runs);
        }
        let area = extent(runs.len());
        let content = Rectangle::new(
            border
                .left
                .wrapping_add(cl)
                .wrapping_add(if self.placement == Left { area } else { 0 }),
            border
                .top
                .wrapping_add(ct)
                .wrapping_add(if self.placement == Top { area } else { 0 }),
            width
                .wrapping_sub(cl.wrapping_add(cr))
                .wrapping_sub(if horizontal { 0 } else { area }),
            height
                .wrapping_sub(ct.wrapping_add(cb))
                .wrapping_sub(if horizontal { area } else { 0 }),
        );
        (
            TabBounds {
                tabs: rects,
                content,
                runs: runs.len(),
                preferred,
            },
            runs.iter().map(|r| r.start as i32).collect(),
            max,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn metal_wrap_places_first_run_next_to_content_and_leaves_last_unpadded() {
        let layout = TabLayout {
            size: Dimension::new(106, 80),
            metal: true,
            font_height: 15,
            ..Default::default()
        };
        let tabs = [TabMeasure {
            title_width: 19,
            ..Default::default()
        }; 3];
        let r = layout.calculate(&tabs, false);
        assert_eq!(r.runs, 2);
        // The outer run has 58 pixels to spare, more than 1.25 tab widths.
        // Normalization moves the second tab there before padding the inner run.
        assert_eq!(r.tabs[0], Rectangle::new(2, 20, 98, 18));
        assert_eq!(r.tabs[1], Rectangle::new(2, 2, 40, 18));
        assert_eq!(r.tabs[2], Rectangle::new(42, 2, 40, 18));
        assert_eq!(r.content, Rectangle::new(2, 42, 101, 35));
        assert_eq!(r.index_at(3, 5), 1);
        assert_eq!(r.index_at(43, 6), 2);
        assert_eq!(r.index_at(83, 6), -1);
    }
    #[test]
    fn vertical_metal_overlap_is_limited_by_tab_width() {
        let layout = TabLayout {
            size: Dimension::new(130, 100),
            placement: Placement::Left,
            metal: true,
            ..Default::default()
        };
        let tabs = [TabMeasure {
            header: Some(Dimension::new(3, 68)),
            ..Default::default()
        }; 2];
        let r = layout.calculate(&tabs, false);
        assert_eq!(r.runs, 2);
        assert_eq!(r.tabs[0].x - r.tabs[1].x, 12);
        assert_eq!(r.content.x, 40);
    }
}
