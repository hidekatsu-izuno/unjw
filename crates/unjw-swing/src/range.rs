use super::EventListenerList;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Range {
    pub value: i32,
    pub extent: i32,
    pub min: i32,
    pub max: i32,
    pub adjusting: bool,
}

pub struct DefaultBoundedRangeModel {
    state: Range,
    pub changes: EventListenerList<Range>,
}
impl Default for DefaultBoundedRangeModel {
    fn default() -> Self {
        Self::new(0, 0, 0, 100).unwrap()
    }
}
impl DefaultBoundedRangeModel {
    pub fn new(value: i32, extent: i32, min: i32, max: i32) -> Option<Self> {
        if extent < 0 || value < min || value.checked_add(extent)? > max {
            return None;
        }
        Some(Self {
            state: Range {
                value,
                extent,
                min,
                max,
                adjusting: false,
            },
            changes: Default::default(),
        })
    }
    pub fn state(&self) -> Range {
        self.state
    }
    pub fn set_range_properties(&mut self, mut next: Range) {
        next.min = next.min.min(next.max).min(next.value);
        next.max = next.max.max(next.value);
        next.extent = next.extent.clamp(0, next.max.saturating_sub(next.value));
        if self.state != next {
            self.state = next;
            self.changes.fire(next);
        }
    }
    pub fn set_value(&mut self, value: i32) {
        let r = self.state;
        self.set_range_properties(Range {
            value: value.clamp(r.min, r.max - r.extent),
            ..r
        });
    }
    pub fn set_extent(&mut self, extent: i32) {
        self.set_range_properties(Range {
            extent,
            ..self.state
        });
    }
    pub fn set_minimum(&mut self, min: i32) {
        let r = self.state;
        self.set_range_properties(Range {
            min,
            value: r.value.max(min),
            max: r.max.max(min),
            ..r
        });
    }
    pub fn set_maximum(&mut self, max: i32) {
        let r = self.state;
        let min = max.min(r.min);
        // The local Java implementation uses signed int arithmetic here.
        let extent = max.wrapping_sub(min).min(r.extent);
        let value = max.wrapping_sub(extent).min(r.value);
        self.set_range_properties(Range {
            min,
            max,
            value,
            extent,
            ..r
        });
    }
    pub fn set_adjusting(&mut self, adjusting: bool) {
        self.set_range_properties(Range {
            adjusting,
            ..self.state
        });
    }
}
