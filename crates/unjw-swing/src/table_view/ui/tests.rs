use super::*;

#[derive(Default)]
struct Cells {
    calls: Vec<(i32, i32, Rectangle)>,
    dragging: Option<(i32, i32)>,
    rtl: bool,
}

impl TablePaint for Cells {
    type Error = ();
    fn index(&mut self, x: i32, y: i32, column: bool) -> Result<i32, ()> {
        let i = if column {
            if self.rtl { (29 - x) / 10 } else { x / 10 }
        } else {
            y / 10
        };
        Ok(if (0..3).contains(&i) { i } else { -1 })
    }
    fn drag(&mut self, _: i32) -> Result<Option<(i32, i32)>, ()> {
        Ok(self.dragging)
    }
    fn rect(&mut self, row: i32, column: i32, spacing: bool) -> Result<Rectangle, ()> {
        let x = if self.rtl { 2 - column } else { column };
        let dim = if spacing { 10 } else { 9 };
        Ok(Rectangle::new(x * 10, row * 10, dim, dim))
    }
    fn draw(&mut self, row: i32, col: i32, r: Rectangle) -> Result<(), ()> {
        self.calls.push((row, col, r));
        Ok(())
    }
}
fn config(synth: bool) -> Paint {
    Paint {
        rows: 3,
        columns: 3,
        horizontal: true,
        vertical: true,
        ltr: true,
        synth,
    }
}

#[test]
fn grid_order_changes_with_look_and_feel() {
    let clip = Rectangle::new(14, 12, 3, 4);
    let mut cells = Cells::default();
    cells.paint(config(false), clip).unwrap();
    let horizontal = (-1, 0, Rectangle::new(10, 19, 10, 1));
    let vertical = (-1, 0, Rectangle::new(19, 10, 1, 10));
    let cell = (1, 1, Rectangle::new(10, 10, 9, 9));
    assert_eq!(cells.calls, [horizontal, vertical, cell]);
    cells.calls.clear();
    cells.paint(config(true), clip).unwrap();
    assert_eq!(cells.calls, [cell, horizontal, vertical]);
}
#[test]
fn dragged_column_paints_last_even_when_source_is_not_visible() {
    let config = Paint {
        horizontal: false,
        vertical: false,
        ltr: false,
        ..config(false)
    };
    let mut cells = Cells {
        rtl: true,
        dragging: Some((0, -12)),
        ..Default::default()
    };
    cells.paint(config, Rectangle::new(1, 0, 17, 9)).unwrap();
    assert_eq!(
        cells.calls,
        [
            (0, 1, Rectangle::new(10, 0, 9, 9)),
            (0, 2, Rectangle::new(0, 0, 9, 9)),
            (-2, 0, Rectangle::new(20, 0, 10, 10)),
            (-3, 0, Rectangle::new(8, 0, 10, 10)),
            (0, 0, Rectangle::new(8, 0, 9, 9))
        ]
    );
}
