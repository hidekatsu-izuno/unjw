//! Sizes supplied by the application to Group.addComponent and Group.addGap.
use crate::SizeRequirements;

pub const DEFAULT_SIZE: i32 = -1;
pub const PREFERRED_SIZE: i32 = -2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SizeError {
    Invalid,
    NegativePreferred,
    OutOfOrder,
    InvalidPreferredGap,
    InvalidContainerGap,
}
impl SizeError {
    pub fn message(self) -> &'static str {
        match self {
            Self::Invalid => "Invalid size",
            Self::NegativePreferred => "Pref must be >= 0",
            Self::OutOfOrder => "Following is not met: min<=pref<=max",
            Self::InvalidPreferredGap => {
                "Pref and max must be either DEFAULT_SIZE, PREFERRED_SIZE, or >= 0 and pref <= max"
            }
            Self::InvalidContainerGap => {
                "Pref and max must be either DEFAULT_VALUE or >= 0 and pref <= max"
            }
        }
    }
}
fn reversed(a: i32, b: i32) -> bool {
    b >= 0 && a > b
}

#[derive(Clone, Copy, Debug)]
pub struct SpringSizes([i32; 3]);
impl SpringSizes {
    pub fn new(values: [i32; 3], component: bool) -> Result<Self, SizeError> {
        let [min, pref, max] = values;
        let check = |v| {
            if v >= 0 || v == PREFERRED_SIZE || (component && v == DEFAULT_SIZE) {
                Ok(())
            } else {
                Err(SizeError::Invalid)
            }
        };
        check(min)?;
        if !component && pref < 0 {
            return Err(SizeError::NegativePreferred);
        }
        check(pref)?;
        check(max)?;
        if reversed(min, pref) || reversed(pref, max) {
            return Err(SizeError::OutOfOrder);
        }
        Ok(Self(values))
    }
    pub fn resolve(self, natural: [i32; 3]) -> [i32; 3] {
        let [min, pref, max] = self.0;
        let preferred = if pref < 0 { natural[1] } else { pref };
        let limit = |n, default| match n {
            DEFAULT_SIZE => default,
            PREFERRED_SIZE => preferred,
            other => other,
        };
        let min = limit(min, natural[0]);
        let max = limit(max, natural[2]).max(min);
        [min, preferred.clamp(min, max), max]
    }
    pub fn apply(self, s: &mut SizeRequirements) {
        [s.minimum, s.preferred, s.maximum] = self.resolve([s.minimum, s.preferred, s.maximum]);
    }
}

pub fn check_padding(pref: i32, max: i32, container: bool) -> Result<(), SizeError> {
    if pref < PREFERRED_SIZE
        || max < PREFERRED_SIZE
        || reversed(pref, max)
        || (container && pref == PREFERRED_SIZE)
    {
        Err(if container {
            SizeError::InvalidContainerGap
        } else {
            SizeError::InvalidPreferredGap
        })
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn explicit_span_and_preferred_limits() {
        let span = |s| SpringSizes::new(s, true).unwrap().resolve([5, 20, 50]);
        assert_eq!(span([-2, 27, -2]), [27; 3]);
        assert_eq!(span([-1, -1, 11]), [5, 11, 11]);
        assert_eq!(span([60, -1, -1]), [60; 3]);
        assert_eq!(span([12, -2, 21]), [12, 20, 21]);
        assert_eq!(
            SpringSizes::new([-2, 7, 21], false)
                .unwrap()
                .resolve([0; 3]),
            [7, 7, 21]
        );
        assert_eq!(
            SpringSizes::new([-1, 4, 8], false).unwrap_err(),
            SizeError::Invalid
        );
        assert_eq!(
            SpringSizes::new([3, -2, 8], false).unwrap_err(),
            SizeError::NegativePreferred
        );
        assert_eq!(
            SpringSizes::new([3, 2, 8], true).unwrap_err(),
            SizeError::OutOfOrder
        );
        assert!(check_padding(-2, -2, false).is_ok());
        assert!(check_padding(-2, -2, true).is_err());
    }
}
