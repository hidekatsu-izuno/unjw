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

/// Primitive host boundary. The guest owns the model and all listener references.
/// Returning the updated properties together lets listeners see one consistent state.
#[allow(clippy::too_many_arguments)]
pub fn update_range(
    op: i32,
    value: i32,
    extent: i32,
    min: i32,
    max: i32,
    adjusting: i32,
    a: i32,
    b: i32,
    c: i32,
    d: i32,
    e: i32,
) -> (i32, i32, i32, i32, i32, i32) {
    const INVALID: (i32, i32, i32, i32, i32, i32) = (0, 0, 0, 0, 0, -1);
    let previous = Range {
        value,
        extent,
        min,
        max,
        adjusting: adjusting != 0,
    };
    let mut model = DefaultBoundedRangeModel {
        state: previous,
        changes: Default::default(),
    };
    match op {
        0 => {
            let Some(initial) = DefaultBoundedRangeModel::new(a, b, c, d) else {
                return INVALID;
            };
            model = initial;
        }
        1 => model.set_value(a),
        2 => model.set_extent(a),
        3 => model.set_minimum(a),
        4 => model.set_maximum(a),
        5 => model.set_adjusting(a != 0),
        6 => model.set_range_properties(Range {
            value: a,
            extent: b,
            min: c,
            max: d,
            adjusting: e != 0,
        }),
        _ => return INVALID,
    }
    let r = model.state();
    (
        r.value,
        r.extent,
        r.min,
        r.max,
        i32::from(r.adjusting),
        i32::from(op != 0 && previous != r),
    )
}

pub trait BoundedRangeModel {
    fn state(&self) -> Range;
    fn set_range_properties(&mut self, state: Range);
    fn set_minimum(&mut self, min: i32);
    fn set_maximum(&mut self, max: i32);
    fn set_value(&mut self, value: i32);
    fn set_extent(&mut self, extent: i32);
    fn set_adjusting(&mut self, adjusting: bool);
    fn listeners(&self) -> &EventListenerList<Range>;
    fn minimum(&self) -> i32 {
        self.state().min
    }
    fn maximum(&self) -> i32 {
        self.state().max
    }
    fn value(&self) -> i32 {
        self.state().value
    }
    fn extent(&self) -> i32 {
        self.state().extent
    }
    fn adjusting(&self) -> bool {
        self.state().adjusting
    }
}
impl BoundedRangeModel for DefaultBoundedRangeModel {
    fn state(&self) -> Range {
        self.state
    }
    fn set_range_properties(&mut self, state: Range) {
        self.set_range_properties(state)
    }
    fn set_minimum(&mut self, min: i32) {
        self.set_minimum(min)
    }
    fn set_maximum(&mut self, max: i32) {
        self.set_maximum(max)
    }
    fn set_value(&mut self, value: i32) {
        self.set_value(value)
    }
    fn set_extent(&mut self, extent: i32) {
        self.set_extent(extent)
    }
    fn set_adjusting(&mut self, adjusting: bool) {
        self.set_adjusting(adjusting)
    }
    fn listeners(&self) -> &EventListenerList<Range> {
        &self.changes
    }
}
