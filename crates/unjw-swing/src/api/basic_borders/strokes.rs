//! BasicGraphicsUtils coordinates, relative to the translated drawing origin.
pub const UP: i32 = 0;
pub const DOWN: i32 = 1;
pub const DEFAULT: i32 = 2;
pub const DEFAULT_DOWN: i32 = 3;
pub const GROOVE: i32 = 4;
pub const ETCHED: i32 = 5;
pub const ROLL: i32 = 6;
pub const ROLL_DOWN: i32 = 7;
pub const MENU: i32 = 8;
pub const LOWERED: i32 = 9;
pub fn paint(mode: i32, w: i32, h: i32, mut emit: impl FnMut(usize, bool, [i32; 4])) {
    let u = w - 1;
    let v = h - 1;
    macro_rules! line {
        ($color:expr,$x:expr,$y:expr,$x2:expr,$y2:expr) => {
            emit($color, false, [$x, $y, $x2, $y2])
        };
    }
    macro_rules! rect {
        ($color:expr,$x:expr,$y:expr,$w:expr,$h:expr) => {
            emit($color, true, [$x, $y, $w, $h])
        };
    }
    match mode {
        ETCHED => {
            line!(0, 0, 0, u, 0);
            line!(0, 0, 1, 0, v - 1);
            line!(1, 1, 1, u - 2, 1);
            line!(1, 1, 2, 1, v - 2);
            line!(3, u, 0, u, v);
            line!(3, 0, v, u, v);
            line!(2, u - 1, 1, u - 1, v - 2);
            line!(2, 1, v - 1, u - 1, v - 1);
        }
        GROOVE => {
            rect!(0, 0, 0, u - 1, v - 1);
            line!(1, 1, v - 2, 1, 1);
            line!(1, 1, 1, u - 2, 1);
            line!(1, 0, v, u, v);
            line!(1, u, v, u, 0);
        }
        DEFAULT_DOWN => {
            rect!(1, 0, 0, u, v);
            rect!(0, 1, 1, u - 2, v - 2);
        }
        DOWN | LOWERED => {
            line!(1, 0, 0, 0, v);
            line!(1, 1, 0, u - 1, 0);
            line!(0, 1, 1, 1, v - 1);
            line!(0, 1, 1, u - 2, 1);
            line!(3, 0, v, u, v);
            line!(3, u, v, u, 0);
            line!(2, 1, v - 1, u - 1, v - 1);
            line!(2, u - 1, v - 1, u - 1, 1);
        }
        DEFAULT | UP => {
            let i = i32::from(mode == DEFAULT);
            if i == 1 {
                rect!(1, 0, 0, u, v);
            }
            line!(3, i, i, i, v - 2 * i);
            line!(3, i + 1, i, u - 1 - i, i);
            line!(2, i + 1, i + 1, i + 1, v - 2 - i);
            line!(2, i + 2, i + 1, u - 2 - i, i + 1);
            line!(0, i + 1, v - 1 - i, u - 1 - i, v - 1 - i);
            line!(0, u - 1 - i, i + 1, u - 1 - i, v - 2 - i);
            line!(1, i, v - i, u - i, v - i);
            line!(1, u - i, v - i, u - i, i);
        }
        ROLL | ROLL_DOWN => {
            let (face, shade) = if mode == ROLL { (3, 0) } else { (0, 3) };
            rect!(face, 0, 0, u, v);
            line!(shade, u, 0, u, v);
            line!(shade, 0, v, u, v);
        }
        MENU => {
            line!(0, 0, v - 1, u, v - 1);
            line!(1, 0, v, u, v);
        }
        _ => {}
    }
}
