use super::*;
use crate::plaf::synth::SynthConstants as S;
pub struct DesktopPanePainter;
pub struct InternalFramePainter;
pub struct InternalFrameTitlePaneCloseButtonPainter;
pub struct InternalFrameTitlePaneIconifyButtonPainter;
pub struct InternalFrameTitlePaneMaximizeButtonPainter;
pub struct InternalFrameTitlePaneMenuButtonPainter;
impl DesktopPanePainter {
    pub fn paint(c: &mut Canvas<'_>) {
        let mut a = Artwork::new(c, "DesktopPane");
        a.fill(Path(1), Gradient(1));
        a.fill(Path(2), Gradient(2));
        a.fill(Path(3), Color(5));
        for i in 4..=9 {
            a.fill(Path(i), Gradient(i - 1))
        }
    }
}
impl InternalFramePainter {
    pub fn paint(c: &mut Canvas<'_>, focused: bool) {
        let mut a = Artwork::new(c, "InternalFrame");
        if focused {
            a.fill(Round(2), Color(8));
            a.fill(Path(5), Color(9));
            a.fill(Path(1), Gradient(2));
            for i in 6..=9 {
                a.fill(Path(i), Color(i + 6))
            }
            a.fill(Rect(1), Color(6));
            for _ in 0..3 {
                a.fill(Rect(3), Color(9))
            }
            a.fill(Rect(4), Gradient(3));
            a.fill(Rect(2), Color(18))
        } else {
            a.fill(Round(1), Color(1));
            a.fill(Path(1), Gradient(1));
            for i in 2..=4 {
                a.fill(Path(i), Color(i + 1))
            }
            a.fill(Rect(1), Color(6));
            a.fill(Rect(2), Color(7))
        }
    }
}
#[derive(PartialEq, Eq, Copy, Clone)]
enum TitleState {
    Disabled,
    Inactive,
    Normal,
    Hover,
    Pressed,
}
use TitleState::*;
fn title_state(state: u32, focused: bool) -> TitleState {
    if state & S::DISABLED != 0 {
        Disabled
    } else if state & S::PRESSED != 0 {
        Pressed
    } else if state & S::MOUSE_OVER != 0 {
        Hover
    } else if focused {
        Normal
    } else {
        Inactive
    }
}
impl InternalFrameTitlePaneCloseButtonPainter {
    pub fn paint(c: &mut Canvas<'_>, state: u32, focused: bool) {
        let mut a = Artwork::new(c, "InternalFrameTitlePaneCloseButton");
        let (shadow, edge, mark) = match title_state(state, focused) {
            Disabled => {
                a.fill(Round(1), Gradient(1));
                a.fill(Path(1), Color(3));
                a.fill(Path(2), Color(4));
                return;
            }
            Inactive => {
                a.fill(Round(1), Gradient(8));
                a.fill(Round(3), Gradient(9));
                a.fill(Path(2), Color(34));
                return;
            }
            Normal => (5, 2, 12),
            Hover => (5, 4, 20),
            Pressed => (21, 6, 28),
        };
        a.fill(Round(2), Color(shadow));
        a.fill(Round(1), Gradient(edge));
        a.fill(Round(if edge == 4 { 4 } else { 3 }), Gradient(edge + 1));
        a.fill(Path(1), Color(mark));
        a.fill(Path(2), Color(13))
    }
}
impl InternalFrameTitlePaneIconifyButtonPainter {
    pub fn paint(c: &mut Canvas<'_>, state: u32, focused: bool) {
        let mut a = Artwork::new(c, "InternalFrameTitlePaneIconifyButton");
        let (edge, shadow, mark) = match title_state(state, focused) {
            Normal => (1, 7, 8),
            Disabled => (3, 14, 15),
            Hover => (5, 23, 8),
            Pressed => (7, 30, 8),
            Inactive => (9, 14, 37),
        };
        a.fill(Round(1), Color(1));
        a.fill(Round(2), Gradient(edge));
        a.fill(Round(3), Gradient(edge + 1));
        a.fill(Rect(if edge == 7 { 4 } else { 1 }), Color(shadow));
        a.fill(Rect(2), Color(mark));
        if edge != 1 {
            for _ in 0..7 {
                a.fill(Rect(3), Color(16))
            }
        }
    }
}
impl InternalFrameTitlePaneMenuButtonPainter {
    pub fn paint(c: &mut Canvas<'_>, state: u32, focused: bool) {
        let mut a = Artwork::new(c, "InternalFrameTitlePaneMenuButton");
        let edge = match title_state(state, focused) {
            Disabled => {
                a.fill(Round(1), Color(11));
                a.fill(Round(2), Gradient(4));
                a.fill(Path(2), Color(15));
                return;
            }
            Normal => 1,
            Hover => 5,
            Pressed => 8,
            Inactive => 11,
        };
        if edge != 11 {
            a.fill(Round(1), Color(1))
        }
        a.fill(Round(2), Gradient(edge));
        a.fill(Round(3), Gradient(edge + 1));
        a.fill(Path(if edge == 11 { 3 } else { 1 }), Gradient(edge + 2));
        a.fill(Path(2), Color(if edge == 11 { 40 } else { 10 }))
    }
}
impl InternalFrameTitlePaneMaximizeButtonPainter {
    pub fn paint(c: &mut Canvas<'_>, state: u32, focused: bool, maximized: bool) {
        let mut a = Artwork::new(c, "InternalFrameTitlePaneMaximizeButton");
        let mode = title_state(state, focused);
        let (shadow, edge, face) = match mode {
            Disabled => (0, 1, 12),
            Normal => (13, 4, 5),
            Hover => (66, 6, 14),
            Pressed => (69, 8, 15),
            Inactive => (0, 10, 16),
        };
        if shadow != 0 {
            a.fill(Round(3), Color(if maximized { 13 } else { shadow }))
        }
        a.fill(Round(1), Gradient(edge));
        a.fill(Round(2), Gradient(if maximized { edge + 1 } else { face }));
        a.fill(Rect(1), Color(4));
        if !maximized {
            if mode != Inactive {
                a.fill(
                    Path(3),
                    Color(match mode {
                        Disabled => 61,
                        Normal => 64,
                        Hover => 68,
                        Pressed => 71,
                        Inactive => unreachable!(),
                    }),
                )
            }
            a.fill(
                Path(4),
                match mode {
                    Disabled => Gradient(13),
                    Inactive => Color(72),
                    _ => Color(65),
                },
            );
            return;
        }
        match mode {
            Disabled => {
                for (i, color) in [5, 6, 6, 7, 8, 9, 7].into_iter().enumerate() {
                    a.fill(Rect(i + 2), Color(color))
                }
                a.fill(Path(1), Gradient(3));
                a.fill(Path(2), Color(12))
            }
            Inactive => {
                for (rect, color) in [(4, 54), (5, 55), (8, 56)] {
                    a.fill(Rect(rect), Color(color))
                }
                a.fill(Path(1), Color(57));
                a.fill(Path(2), Color(58))
            }
            _ => {
                let colors = match mode {
                    Pressed => [40, 41, 42, 43, 44, 45, 46, 47],
                    Hover => [28, 29, 30, 31, 32, 33, 34, 31],
                    _ => [19; 8],
                };
                for (rect, color) in [2, 3, 4, 5, if mode == Pressed { 6 } else { 9 }, 7, 10, 8]
                    .into_iter()
                    .zip(colors)
                {
                    a.fill(Rect(rect), Color(color))
                }
                a.fill(Path(1), Color(20));
                a.fill(Path(2), Color(21))
            }
        }
    }
}
