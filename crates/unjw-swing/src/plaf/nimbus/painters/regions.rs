use super::*;
use crate::plaf::synth::SynthConstants as S;
pub struct ScrollBarButtonPainter;
pub struct ScrollBarTrackPainter;
pub struct ScrollBarThumbPainter;
pub struct ProgressBarPainter;
pub struct SplitPaneDividerPainter;
pub struct TabbedPaneTabPainter;
pub struct TabbedPaneTabAreaPainter;
pub struct TableHeaderRendererPainter;
pub struct TreePainter;

impl ScrollBarButtonPainter {
    pub fn foreground(c: &mut Canvas<'_>, state: u32) {
        let mut a = Artwork::new(c, "ScrollBarButton");
        a.fill(Path(1), Color(1));
        if state & S::DISABLED != 0 {
            return;
        }
        let edge = if state & S::PRESSED != 0 {
            7
        } else if state & S::MOUSE_OVER != 0 {
            4
        } else {
            1
        };
        a.fill(Path(2), Gradient(edge));
        a.fill(Path(3), Gradient(edge + 1));
        a.fill(
            Path(4),
            if edge == 7 {
                Color(31)
            } else {
                Gradient(edge + 2)
            },
        );
        a.fill(Path(5), Color(13))
    }
}
impl ScrollBarThumbPainter {
    pub fn paint(c: &mut Canvas<'_>, state: u32) {
        if state & S::DISABLED != 0 {
            return;
        }
        let mut a = Artwork::new(c, "ScrollBarThumb");
        let pressed = state & S::PRESSED != 0;
        a.fill(Path(1), Gradient(if pressed { 6 } else { 1 }));
        a.fill(
            Path(2),
            Gradient(if pressed {
                7
            } else if state & S::MOUSE_OVER != 0 {
                5
            } else {
                2
            }),
        );
        a.fill(Path(3), Gradient(if pressed { 8 } else { 3 }));
        a.fill(Path(4), Color(10));
        if pressed {
            a.fill(Path(6), Gradient(9))
        } else {
            a.fill(Path(5), Gradient(4))
        }
    }
}
impl ScrollBarTrackPainter {
    pub fn paint(c: &mut Canvas<'_>, enabled: bool) {
        let mut a = Artwork::new(c, "ScrollBarTrack");
        a.fill(Rect(1), Gradient(if enabled { 2 } else { 1 }));
        if enabled {
            for i in 1..=4 {
                a.fill(Path(i), Gradient(i + 2))
            }
        }
    }
}
impl ProgressBarPainter {
    pub fn background(c: &mut Canvas<'_>, enabled: bool) {
        let mut a = Artwork::new(c, "ProgressBar");
        let edge = if enabled { 1 } else { 3 };
        a.fill(Rect(1), Gradient(edge));
        a.fill(Rect(2), Gradient(edge + 1))
    }
    pub fn foreground(c: &mut Canvas<'_>, enabled: bool, finished: bool, indeterminate: bool) {
        let mut a = Artwork::new(c, "ProgressBar");
        if indeterminate {
            a.fill(Rect(7), Gradient(if enabled { 7 } else { 11 }));
            a.fill(
                Path(if enabled { 3 } else { 5 }),
                Gradient(if enabled { 8 } else { 12 }),
            );
            if enabled {
                a.fill(Rect(8), Color(31));
                a.fill(Rect(9), Color(32))
            }
        } else {
            let edge = if enabled { 5 } else { 9 };
            let rect = if finished { 5 } else { 3 };
            a.fill(
                Path(if !finished {
                    1
                } else if enabled {
                    2
                } else {
                    4
                }),
                Color(if enabled { 17 } else { 33 }),
            );
            a.fill(Rect(rect), Gradient(edge));
            a.fill(Rect(rect + 1), Gradient(edge + 1))
        }
    }
}
impl SplitPaneDividerPainter {
    pub fn background(c: &mut Canvas<'_>, focused: bool) {
        Artwork::new(c, "SplitPaneDivider").fill(Rect(1), Gradient(if focused { 2 } else { 1 }))
    }
    pub fn foreground(c: &mut Canvas<'_>, vertical: bool) {
        let mut a = Artwork::new(c, "SplitPaneDivider");
        if vertical {
            a.fill(Round(3), Gradient(5));
            a.fill(Rect(2), Gradient(6))
        } else {
            a.fill(Round(1), Gradient(3));
            a.fill(Round(2), Gradient(4))
        }
    }
}
impl TabbedPaneTabPainter {
    pub fn paint(c: &mut Canvas<'_>, state: u32) {
        let mut a = Artwork::new(c, "TabbedPaneTab");
        let selected = state & S::SELECTED != 0;
        let focused = state & S::FOCUSED != 0;
        let pressed = state & S::PRESSED != 0;
        let over = state & S::MOUSE_OVER != 0;
        let (outside, inside, edge, face, ring) = if state & S::DISABLED != 0 {
            if selected {
                (7, 2, 7, 9, 0)
            } else {
                (5, 6, 7, 8, 0)
            }
        } else if selected {
            if pressed || over {
                let g = if pressed { 13 } else { 11 };
                if focused {
                    (12, 13, g, g + 1, 14)
                } else {
                    (8, 9, g, g + 1, 0)
                }
            } else if focused {
                (1, 10, 10, 9, 11)
            } else {
                (7, 2, 10, 9, 0)
            }
        } else if pressed {
            (3, 4, 5, 6, 0)
        } else if over {
            (1, 2, 3, 4, 0)
        } else {
            (1, 2, 1, 2, 0)
        };
        a.fill(Path(outside), Gradient(edge));
        a.fill(Path(inside), Gradient(face));
        if ring != 0 {
            a.fill(Path(ring), Color(37))
        }
    }
}
impl TabbedPaneTabAreaPainter {
    pub fn paint(c: &mut Canvas<'_>, state: u32) {
        let mut a = Artwork::new(c, "TabbedPaneTabArea");
        let g = if state & S::DISABLED != 0 {
            2
        } else if state & S::PRESSED != 0 {
            4
        } else if state & S::MOUSE_OVER != 0 {
            3
        } else {
            a.fill(Rect(1), Color(1));
            1
        };
        a.fill(Rect(2), Gradient(g))
    }
}
impl TableHeaderRendererPainter {
    pub fn paint(c: &mut Canvas<'_>, state: u32, sorted: bool) {
        let mut a = Artwork::new(c, "TableHeaderRenderer");
        let focused = state & S::FOCUSED != 0;
        let face = if state & S::DISABLED != 0 {
            2
        } else if sorted {
            if focused { 6 } else { 5 }
        } else if state & S::PRESSED != 0 {
            4
        } else if state & S::MOUSE_OVER != 0 {
            3
        } else {
            2
        };
        a.fill(Rect(1), Color(1));
        a.fill(Rect(2), Gradient(1));
        a.fill(Rect(3), Gradient(face));
        if focused && state & S::DISABLED == 0 && matches!(face, 2 | 6) {
            a.fill(Path(1), Color(10))
        }
    }
}
impl TreePainter {
    pub fn leaf(c: &mut Canvas<'_>) {
        let mut a = Artwork::new(c, "Tree");
        a.fill(Path(1), Color(1));
        a.fill(Rect(1), Color(2));
        a.fill(Path(2), Gradient(1));
        a.fill(Path(3), Gradient(2));
        a.fill(Path(4), Color(7));
        a.fill(Path(5), Color(8))
    }
    pub fn folder(c: &mut Canvas<'_>, open: bool) {
        let mut a = Artwork::new(c, "Tree");
        let back = if open { 12 } else { 7 };
        a.fill(Path(6), Color(9));
        a.fill(Path(back), Gradient(3));
        a.fill(Path(back + 1), Gradient(4));
        for i in 2..=4 {
            a.fill(Rect(i), Color(13 + i))
        }
        a.fill(Path(back + 2), Gradient(5));
        a.fill(Path(back + 3), Gradient(if open { 7 } else { 6 }));
        a.fill(Path(11), Color(23))
    }
    pub fn handle(c: &mut Canvas<'_>, expanded: bool, selected: bool) {
        Artwork::new(c, "Tree").fill(
            Path(if expanded { 17 } else { 16 }),
            Color(if selected { 4 } else { 26 }),
        )
    }
}
