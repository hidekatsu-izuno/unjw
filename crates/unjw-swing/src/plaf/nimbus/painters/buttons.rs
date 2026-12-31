use super::*;
use crate::plaf::synth::SynthConstants as S;
pub struct ButtonPainter;
pub struct ToggleButtonPainter;
const NORMAL: [f32; 11] = [
    0., 0.024, 0.06, 0.276, 0.6, 0.65, 0.7, 0.856, 0.96, 0.98399997, 1.,
];
const FOCUSED: [f32; 11] = [0., 0.03, 0.06, 0.33, 0.6, 0.65, 0.7, 0.825, 0.95, 0.975, 1.];
const SELECTED: [f32; 5] = [0., 0.06684492, 0.13368984, 0.56684494, 1.];
impl ButtonPainter {
    pub fn paint(c: &mut Canvas<'_>, state: u32, background: Option<u32>) {
        paint_button(c, state, background, false)
    }
}
impl ToggleButtonPainter {
    pub fn paint(c: &mut Canvas<'_>, state: u32, background: Option<u32>) {
        paint_button(c, state, background, true)
    }
}
fn paint_button(c: &mut Canvas<'_>, state: u32, background: Option<u32>, toggle: bool) {
    let disabled = state & S::DISABLED != 0;
    let selected = toggle && state & S::SELECTED != 0;
    let default = !toggle && state & S::DEFAULT != 0 && !disabled;
    let focused = state & S::FOCUSED != 0 && !disabled;
    let pressed = state & S::PRESSED != 0 && !disabled;
    let over = state & S::MOUSE_OVER != 0 && !pressed && !disabled;
    let mut p = Palette::new(if toggle { "ToggleButton" } else { "Button" }, c.defaults);
    let (shadow, edge, face) = if selected {
        if disabled {
            (46, 47, [48, 49, 49, 0, 0])
        } else if pressed {
            (30, 36, [38, 39, 40, 0, 0])
        } else if over {
            (30, 41, [43, 44, 45, 0, 0])
        } else {
            (30, 31, [33, 34, 35, 0, 0])
        }
    } else if toggle {
        if disabled {
            (1, 2, [4, 5, 6, 7, 8])
        } else if pressed {
            (22, 23, [25, 26, 27, 28, 29])
        } else if over {
            (9, 17, [19, 20, 21, 15, 15])
        } else {
            (9, 10, [12, 13, 6, 14, 15])
        }
    } else if default {
        if pressed {
            (17, 18, [20, 21, 22, 23, 24])
        } else if over {
            (1, 10, [12, 13, 14, 15, 16])
        } else {
            (1, 2, [4, 5, 6, 7, 8])
        }
    } else if disabled {
        (25, 26, [28, 29, 30, 31, 32])
    } else if pressed {
        (44, 45, [47, 48, 49, 50, 51])
    } else if over {
        (1, 39, [41, 42, 43, 38, 38])
    } else {
        (1, 33, [35, 36, 30, 37, 38])
    };
    let outline = p.color(if focused {
        if toggle { 16 } else { 9 }
    } else {
        shadow
    });
    let edge_colors = [p.color(edge), p.color(edge + 1)];
    let face = face.map(|i| {
        if i == 0 {
            0
        } else {
            p.component(i, if disabled { None } else { background })
        }
    });
    let (rect, arc) = if focused {
        (
            [
                0.08571429,
                0.08571429,
                2.914286,
                if selected { 2.9142857 } else { 2.914286 },
            ],
            11.,
        )
    } else {
        (
            [0.2857143, 0.42857143, 2.7142859, 2.857143],
            if selected || (default && over) {
                9.
            } else {
                12.
            },
        )
    };
    let r = c.bounds(rect);
    c.graphics.rectangle(r, arc, Paint::Solid(outline));
    let fractions = if selected {
        [0., 0.5, 1.]
    } else if pressed || default {
        [0.05, 0.5, 0.95]
    } else {
        [0.09, 0.52, 0.95]
    };
    let stops = gradient_stops(&edge_colors, &fractions);
    c.gradient_box(
        [0.2857143, 0.2857143, 2.7142859, 2.7142859],
        9.,
        [0.5, 0., 1.],
        &stops,
    );
    let stops = if selected {
        gradient_stops(&face[..3], &SELECTED)
    } else {
        let [a, b, d, e, f] = face;
        let mut fractions = if disabled || (!default && focused && !pressed && !over) {
            FOCUSED
        } else {
            NORMAL
        };
        if over && !default {
            fractions[9] = 0.98
        }
        gradient_stops(&[a, b, d, d, e, f], &fractions)
    };
    c.gradient_box(
        [0.42857143, 0.42857143, 2.5714285, 2.5714285],
        7.,
        [0.5, 0., 1.],
        &stops,
    )
}

pub struct CheckBoxPainter;
pub struct RadioButtonPainter;
pub struct SliderThumbPainter;
impl CheckBoxPainter {
    pub fn paint(c: &mut Canvas<'_>, state: u32) {
        paint_choice(c, state, "CheckBox")
    }
}
impl RadioButtonPainter {
    pub fn paint(c: &mut Canvas<'_>, state: u32) {
        paint_choice(c, state, "RadioButton")
    }
}
fn paint_choice(c: &mut Canvas<'_>, state: u32, name: &'static str) {
    let check = name == "CheckBox";
    let radio = name == "RadioButton";
    let shape = if check { Round } else { Oval };
    let mut art = Artwork::new(c, name);
    let selected = name != "SliderThumb" && state & S::SELECTED != 0;
    let pressed = state & S::PRESSED != 0;
    let disabled = state & S::DISABLED != 0;
    let over = state & S::MOUSE_OVER != 0;
    if !disabled {
        if state & S::FOCUSED != 0 {
            art.fill(shape(4), Color(12))
        } else {
            let shadow = match name {
                "RadioButton" => {
                    if pressed {
                        19
                    } else {
                        7
                    }
                }
                "CheckBox" if selected && pressed => 29,
                "SliderThumb" if pressed => 23,
                _ => 6,
            };
            art.fill(shape(3), Color(shadow))
        }
    }
    let edge = if selected {
        if disabled {
            if radio { 17 } else { 15 }
        } else if pressed {
            if radio { 12 } else { 11 }
        } else if over {
            if radio { 15 } else { 13 }
        } else {
            9
        }
    } else if disabled {
        1
    } else if pressed {
        7
    } else if over {
        5
    } else {
        3
    };
    art.fill(shape(1), Gradient(edge));
    art.fill(shape(2), Gradient(edge + 1));
    if selected {
        if radio {
            art.fill(
                Oval(5),
                Gradient(if disabled {
                    19
                } else if pressed {
                    14
                } else {
                    11
                }),
            )
        } else {
            art.fill(Path(1), Color(if disabled { 45 } else { 28 }))
        }
    }
}
impl SliderThumbPainter {
    pub fn paint(c: &mut Canvas<'_>, state: u32, arrow: bool) {
        if !arrow {
            return paint_choice(c, state, "SliderThumb");
        }
        let mut art = Artwork::new(c, "SliderThumb");
        let disabled = state & S::DISABLED != 0;
        let focused = state & S::FOCUSED != 0;
        if !disabled {
            if focused {
                art.fill(Path(4), Color(12))
            } else {
                art.fill(Path(1), Color(24))
            }
        }
        let edge = if disabled {
            11
        } else if state & S::PRESSED != 0 {
            15
        } else if state & S::MOUSE_OVER != 0 {
            13
        } else {
            9
        };
        art.fill(Path(2), Gradient(edge));
        art.fill(
            Path(3),
            Gradient(if focused && edge == 9 { 17 } else { edge + 1 }),
        )
    }
}
pub struct ToolBarToggleButtonPainter;
pub struct ToolBarButtonPainter;
impl ToolBarToggleButtonPainter {
    pub fn paint(c: &mut Canvas<'_>, state: u32) {
        toolbar(c, state, true)
    }
}
impl ToolBarButtonPainter {
    pub fn paint(c: &mut Canvas<'_>, state: u32) {
        toolbar(c, state, false)
    }
}
fn toolbar(c: &mut Canvas<'_>, state: u32, toggle: bool) {
    let mut art = Artwork::new(
        c,
        if toggle {
            "ToolBarToggleButton"
        } else {
            "ToolBarButton"
        },
    );
    let selected = toggle && state & S::SELECTED != 0;
    let disabled = state & S::DISABLED != 0;
    let focused = !disabled && state & S::FOCUSED != 0;
    let pressed = state & S::PRESSED != 0;
    let over = state & S::MOUSE_OVER != 0;
    if disabled && !selected {
        return;
    }
    if toggle && (selected || pressed) {
        if focused {
            art.fill(Round(8), Color(1))
        } else {
            art.fill(Round(5), Color(if disabled { 25 } else { 9 }))
        }
        let edge = if disabled {
            9
        } else if pressed && selected {
            7
        } else if pressed || over {
            3
        } else {
            5
        };
        art.fill(Round(6), Gradient(edge));
        art.fill(Round(7), Gradient(edge + 1))
    } else if pressed || over {
        if focused {
            art.fill(Round(4), Color(1))
        } else {
            art.fill(Round(1), Color(2))
        }
        art.fill(Round(2), Gradient(1));
        art.fill(Round(3), Gradient(if pressed { 3 } else { 2 }))
    } else if focused {
        art.fill(Path(1), Color(1))
    }
}
pub struct CheckBoxMenuItemPainter;
pub struct RadioButtonMenuItemPainter;
impl CheckBoxMenuItemPainter {
    pub fn background(c: &mut Canvas<'_>, state: u32) {
        if state & S::MOUSE_OVER != 0 && state & S::DISABLED == 0 {
            Artwork::new(c, "CheckBoxMenuItem").fill(Rect(1), Color(1))
        }
    }
    pub fn check_icon(c: &mut Canvas<'_>, state: u32) {
        menu_check(c, state, false)
    }
}
impl RadioButtonMenuItemPainter {
    pub fn background(c: &mut Canvas<'_>, state: u32) {
        if state & S::MOUSE_OVER != 0 && state & S::DISABLED == 0 {
            Artwork::new(c, "RadioButtonMenuItem").fill(Rect(1), Color(1))
        }
    }
    pub fn check_icon(c: &mut Canvas<'_>, state: u32) {
        menu_check(c, state, true)
    }
}
fn menu_check(c: &mut Canvas<'_>, state: u32, radio: bool) {
    if state & S::SELECTED == 0 {
        return;
    }
    let mut art = Artwork::new(
        c,
        if radio {
            "RadioButtonMenuItem"
        } else {
            "CheckBoxMenuItem"
        },
    );
    let disabled = state & S::DISABLED != 0;
    art.fill(
        Path(if radio && !disabled { 2 } else { 1 }),
        Color(if disabled {
            2
        } else if state & S::MOUSE_OVER != 0 {
            4
        } else {
            3
        }),
    )
}
