//! CharacterRangeTable coordinates and flags for javac's -Xjcov option.
use crate::java::compiler::Span;

pub(super) const STATEMENT: u16 = 1;
pub(super) const BLOCK: u16 = 2;
pub(super) const ASSIGNMENT: u16 = 4;
pub(super) const FLOW_CONTROLLER: u16 = 8;
pub(super) const FLOW_TARGET: u16 = 16;
pub(super) const INVOKE: u16 = 32;
pub(super) const CREATE: u16 = 64;
pub(super) const BRANCH_TRUE: u16 = 128;
pub(super) const BRANCH_FALSE: u16 = 256;

// Indexed by original UTF-16 offset, including the exclusive end of the unit.
// Zero denotes a position outside the 22-bit line and 10-bit column limits.
pub(super) struct Positions(Vec<u32>);

impl Positions {
    pub(super) fn new(text: &[u16]) -> Self {
        let mut positions = Vec::with_capacity(text.len() + 1);
        let (mut line, mut column) = (1usize, 1usize);
        let mut previous = 0;
        for unit in text.iter().copied().chain(std::iter::once(0)) {
            positions.push(if line < 1 << 22 && column < 1 << 10 {
                ((line << 10) | column) as u32
            } else {
                0
            });
            match unit {
                10 if previous == 13 => {}
                10 | 13 => {
                    line += 1;
                    column = 1;
                }
                9 => column += 8 - (column - 1) % 8,
                _ => column += 1,
            }
            previous = unit;
        }
        Self(positions)
    }

    pub(super) fn range(&self, span: Span) -> Option<(u32, u32)> {
        let start = *self.0.get(span.start)?;
        let end = *self.0.get(span.end)?;
        (start > 0 && end > start).then_some((start, end))
    }
}
