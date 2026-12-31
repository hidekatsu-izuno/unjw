use super::*;
use crate::plaf::synth::SynthConstants as S;
pub struct SpinnerNextButtonPainter;
pub struct SpinnerPreviousButtonPainter;
pub struct SpinnerPanelSpinnerFormattedTextFieldPainter;
pub struct ComboBoxArrowButtonPainter;
pub struct ComboBoxPainter;
pub struct ComboBoxTextFieldPainter;
pub struct TextAreaPainter;
impl SpinnerNextButtonPainter {
    pub fn background(c: &mut Canvas<'_>, state: u32) {
        let mut a = Artwork::new(c, "SpinnerNextButton");
        if state & S::DISABLED != 0 {
            a.fill(Path(1), Gradient(1));
            a.fill(Path(2), Gradient(2));
            a.fill(Rect(1), Color(5));
            return;
        }
        let focused = state & S::FOCUSED != 0;
        let pressed = state & S::PRESSED != 0;
        if focused {
            a.fill(Path(5), Color(12))
        }
        let (edge, face, base) = if pressed {
            (8, if focused { 9 } else { 11 }, 24)
        } else if state & S::MOUSE_OVER != 0 {
            (6, if focused { 7 } else { 10 }, 18)
        } else {
            (3, if focused { 5 } else { 4 }, 11)
        };
        a.fill(Path(if pressed { 6 } else { 3 }), Gradient(edge));
        a.fill(Path(4), Gradient(face));
        a.fill(Rect(1), Color(base));
        if pressed && !focused {
            a.fill(Rect(2), Color(25))
        }
    }
    pub fn foreground(c: &mut Canvas<'_>, state: u32) {
        let mut a = Artwork::new(c, "SpinnerNextButton");
        if state & S::DISABLED != 0 {
            a.fill(Path(7), Color(26))
        } else if state & S::PRESSED != 0 {
            a.fill(Path(9), Color(29))
        } else {
            a.fill(
                Path(if state & S::FOCUSED != 0 { 8 } else { 7 }),
                Gradient(12),
            )
        }
    }
}
impl SpinnerPreviousButtonPainter {
    pub fn background(c: &mut Canvas<'_>, state: u32) {
        let mut a = Artwork::new(c, "SpinnerPreviousButton");
        let focused = state & S::FOCUSED != 0;
        let (path, edge) = if state & S::DISABLED != 0 {
            (1, 1)
        } else if state & S::PRESSED != 0 {
            if focused {
                a.fill(Path(4), Color(13))
            } else {
                a.fill(Path(8), Color(27))
            }
            (1, 7)
        } else if state & S::MOUSE_OVER != 0 {
            if focused {
                a.fill(Path(5), Color(13));
                (6, 5)
            } else {
                a.fill(Path(3), Color(26));
                (1, 5)
            }
        } else {
            if focused {
                a.fill(Path(4), Color(13))
            } else {
                a.fill(Path(3), Color(6))
            }
            (1, 3)
        };
        a.fill(Path(path), Gradient(edge));
        a.fill(Path(path + 1), Gradient(edge + 1))
    }
    pub fn foreground(c: &mut Canvas<'_>, state: u32) {
        Artwork::new(c, "SpinnerPreviousButton").fill(
            Path(9),
            Color(if state & S::DISABLED != 0 {
                28
            } else if state & S::PRESSED != 0 {
                30
            } else {
                29
            }),
        )
    }
}
impl SpinnerPanelSpinnerFormattedTextFieldPainter {
    pub fn paint(c: &mut Canvas<'_>, state: u32) {
        field(c, state, true)
    }
}
impl ComboBoxTextFieldPainter {
    pub fn paint(c: &mut Canvas<'_>, state: u32) {
        field(c, state, false)
    }
}
fn field(c: &mut Canvas<'_>, state: u32, spinner: bool) {
    let mut a = Artwork::new(
        c,
        if spinner {
            "SpinnerPanelSpinnerFormattedTextField"
        } else {
            "ComboBoxTextField"
        },
    );
    let disabled = state & S::DISABLED != 0;
    let focused = spinner && !disabled && state & S::FOCUSED != 0;
    if focused {
        a.fill(Rect(6), Color(14))
    } else {
        a.fill(Rect(1), Color(1))
    }
    a.fill(
        Rect(2),
        Gradient(if disabled {
            1
        } else if focused {
            5
        } else {
            3
        }),
    );
    a.fill(Rect(3), Gradient(if disabled { 2 } else { 4 }));
    a.fill(Rect(4), Color(if disabled { 6 } else { 12 }));
    a.fill(
        Rect(5),
        Color(if disabled {
            7
        } else if spinner {
            13
        } else {
            11
        }),
    )
}
impl ComboBoxArrowButtonPainter {
    pub fn background(c: &mut Canvas<'_>, state: u32, editable: bool) {
        if !editable {
            return;
        }
        let mut a = Artwork::new(c, "ComboBoxArrowButton");
        let edge = if state & S::DISABLED != 0 {
            1
        } else if state & (S::PRESSED | S::SELECTED) != 0 {
            7
        } else if state & S::MOUSE_OVER != 0 {
            5
        } else {
            3
        };
        a.fill(Path(1), Color(if edge == 1 { 1 } else { 9 }));
        a.fill(Path(2), Gradient(edge));
        a.fill(Path(3), Color(4));
        a.fill(Path(4), Gradient(edge + 1))
    }
    pub fn foreground(c: &mut Canvas<'_>, state: u32) {
        let mut a = Artwork::new(c, "ComboBoxArrowButton");
        if state & S::DISABLED != 0 {
            a.fill(Path(7), Color(30))
        } else if state & S::PRESSED != 0 {
            a.fill(Path(8), Color(31))
        } else if state & S::SELECTED != 0 {
            a.fill(Path(7), Color(31))
        } else {
            a.fill(
                Path(if state & S::MOUSE_OVER != 0 { 6 } else { 5 }),
                Gradient(9),
            )
        }
    }
}
impl ComboBoxPainter {
    pub fn paint(c: &mut Canvas<'_>, state: u32, editable: bool, background: Option<u32>) {
        let mut a = Artwork::new(c, "ComboBox");
        let disabled = state & S::DISABLED != 0;
        let focused = !disabled && state & S::FOCUSED != 0;
        let pressed = state & S::PRESSED != 0;
        let over = state & S::MOUSE_OVER != 0;
        if editable {
            if focused {
                a.fill(Path(6), Color(26))
            } else {
                a.fill(
                    Rect(if !disabled && (pressed || over) { 2 } else { 1 }),
                    Color(53),
                )
            }
            return;
        }
        if disabled {
            a.fill(Path(1), Color(1));
            for i in 1..=4 {
                a.fill(Path(i + 1), Gradient(i))
            }
            return;
        }
        let selected = state & S::SELECTED != 0;
        if focused {
            a.fill(Round(1), Color(26))
        } else {
            a.fill(
                Path(1),
                Color(if pressed {
                    51
                } else if selected {
                    52
                } else {
                    14
                }),
            )
        }
        let (edge, arrow) = if pressed || selected {
            a.components(&[41, 42, 43, 44, 47, 48, 49, 50], background);
            (11, 12)
        } else if over {
            a.components(&[29, 30, 31, 32, 35, 36, 37, 25, 38], background);
            (9, 10)
        } else {
            a.components(&[17, 18, 6, 19, 22, 23, 24, 25], background);
            (5, 7)
        };
        a.fill(Path(2), Gradient(edge));
        a.fill(Path(3), Gradient(6));
        a.fill(Path(4), Gradient(arrow));
        a.fill(Path(5), Gradient(8))
    }
}
impl TextAreaPainter {
    pub fn background(
        c: &mut Canvas<'_>,
        state: u32,
        in_scroll_pane: bool,
        background: Option<u32>,
    ) {
        let mut a = Artwork::new(c, "TextArea");
        let selected = state & S::SELECTED != 0;
        let color = if state & S::DISABLED != 0 {
            Color(1)
        } else if selected {
            Color(2)
        } else {
            background.map_or(Color(2), Custom)
        };
        a.fill(Rect(if in_scroll_pane && !selected { 1 } else { 2 }), color)
    }
    pub fn border(c: &mut Canvas<'_>, state: u32, in_scroll_pane: bool, background: Option<u32>) {
        if in_scroll_pane {
            return;
        }
        let mut a = Artwork::new(c, "TextArea");
        if state & S::DISABLED != 0 {
            a.fill(Rect(3), Gradient(1));
            a.fill(Rect(4), Gradient(2));
            a.fill(Rect(5), Color(6));
            a.fill(Rect(6), Color(4));
            a.fill(Rect(7), Color(4))
        } else {
            let focused = state & S::FOCUSED != 0;
            a.components(&[9, 2], background);
            a.fill(Rect(8), Gradient(if focused { 3 } else { 5 }));
            a.fill(Rect(9), Gradient(4));
            a.fill(Rect(10), Color(10));
            a.fill(Rect(11), Color(10));
            a.fill(Rect(12), Color(11));
            if focused {
                a.fill(Path(1), Color(12))
            }
        }
    }
}
