//! Exercise temporary failures and application callbacks without a running VM.
use std::collections::HashMap;
use unjw_swing::{
    ColumnWidths,
    table_view::{
        editing::{CellBounds, Start, Value, convert},
        layout::Columns,
        renderers::Registry,
    },
};

#[derive(Default)]
struct StartProbe {
    active: bool,
    veto: bool,
    prepared: bool,
    log: Vec<&'static str>,
}
impl Start for StartProbe {
    type Handle = i32;
    type Error = ();
    fn current(&mut self) -> Result<Option<i32>, ()> {
        Ok(self.active.then_some(1))
    }
    fn stop(&mut self, editor: i32) -> Result<bool, ()> {
        assert_eq!(editor, 1);
        self.log.push("stop");
        self.active = self.veto;
        Ok(!self.veto)
    }
    fn rows(&mut self) -> Result<i32, ()> {
        self.log.push("rows");
        Ok(3)
    }
    fn columns(&mut self) -> Result<i32, ()> {
        Ok(2)
    }
    fn hit(&mut self, _: i32, _: i32) -> Result<bool, ()> {
        Ok(true)
    }
    fn editable(&mut self, _: i32, _: i32) -> Result<bool, ()> {
        Ok(true)
    }
    fn editor(&mut self, _: i32, _: i32) -> Result<Option<i32>, ()> {
        Ok(Some(2))
    }
    fn accepts(&mut self, editor: i32) -> Result<bool, ()> {
        assert_eq!(editor, 2);
        Ok(true)
    }
    fn prepare(&mut self, _: i32, _: i32, _: i32) -> Result<Option<i32>, ()> {
        self.log.push("prepare");
        Ok(self.prepared.then_some(3))
    }
    fn remove(&mut self) -> Result<(), ()> {
        self.log.push("remove");
        Ok(())
    }
    fn install(&mut self, editor: i32, component: i32, r: i32, c: i32) -> Result<(), ()> {
        assert_eq!((editor, component, r, c), (2, 3, 1, 0));
        self.active = true;
        self.log.push("install");
        Ok(())
    }
    fn listen(&mut self, editor: i32) -> Result<(), ()> {
        assert!(self.active);
        assert_eq!(editor, 2);
        self.log.push("listen");
        Ok(())
    }
}
#[test]
fn veto_precedes_even_the_requested_cell_bounds_check() {
    let mut p = StartProbe {
        active: true,
        veto: true,
        ..Default::default()
    };
    assert_eq!(p.edit(99, 0), Ok(false));
    assert!(p.active);
    assert_eq!(p.log, ["stop"]);
    p.veto = false;
    assert_eq!(p.edit(99, 0), Ok(false));
    assert!(!p.active);
    assert_eq!(p.log, ["stop", "stop", "rows"]);
}
#[test]
fn missing_component_does_not_register_an_editor() {
    let mut p = StartProbe::default();
    assert_eq!(p.edit(1, 0), Ok(false));
    assert_eq!(p.log, ["rows", "prepare", "remove"]);
    p.prepared = true;
    p.log.clear();
    assert_eq!(p.edit(1, 0), Ok(true));
    assert_eq!(p.log, ["rows", "prepare", "install", "listen"]);
}
#[test]
fn signed_value_conversion_keeps_empty_text_and_rejects_out_of_range_integers() {
    let parse = |k, s: &str| convert(k, &s.encode_utf16().collect::<Vec<_>>());
    assert_eq!(parse(0, ""), Some(Value::Text));
    assert_eq!(parse(3, ""), Some(Value::Empty));
    assert_eq!(parse(1, "128"), None);
    assert_eq!(parse(1, "-128"), Some(Value::Byte(-128)));
    assert_eq!(parse(3, "-2147483648"), Some(Value::Int(i32::MIN)));
    assert_eq!(parse(4, "9223372036854775808"), None);
    let Some(Value::Double(v)) = parse(6, "-0.00E+3") else {
        panic!()
    };
    assert!(v.is_sign_negative());
}
#[test]
fn right_to_left_spacing_clamps_to_the_cell() {
    let mut cell = CellBounds {
        column: 1,
        columns: 2,
        table_width: 145,
        left: 7,
        right: 5,
        left_to_right: false,
        y: 20,
        height: 8,
        valid_row: true,
        row_margin: 11,
        column_margin: 3,
    };
    let width = |i| Ok::<_, ()>([35, 50][i as usize]);
    assert_eq!(cell.rect(false, width), Ok((56, 24, 47, 0)));
    assert_eq!(cell.rect(true, width), Ok((55, 20, 50, 8)));
    cell.column = -1;
    assert_eq!(cell.rect(false, width), Ok((145, 20, 0, 8)));
}

struct Widths([ColumnWidths; 3]);
impl Columns for Widths {
    type Error = ();
    fn count(&mut self) -> Result<usize, ()> {
        Ok(3)
    }
    fn resizing(&mut self, i: usize) -> Result<bool, ()> {
        Ok(i == 0)
    }
    fn widths(&mut self, i: usize) -> Result<ColumnWidths, ()> {
        Ok(self.0[i])
    }
    fn set(&mut self, i: usize, width: i32, preferred: bool) -> Result<(), ()> {
        let c = &mut self.0[i];
        let width = width.clamp(c.min, c.max);
        if preferred {
            c.preferred = width;
        } else {
            c.width = width;
        }
        Ok(())
    }
    fn preferred_space(&mut self) -> Result<i32, ()> {
        Ok(self.0.iter().map(|c| c.preferred).sum())
    }
}
#[test]
fn a_drag_that_exceeds_the_next_columns_range_returns_the_remainder() {
    let mut cols = Widths([ColumnWidths::new(75); 3]);
    cols.0[1].max = 80;
    cols.resize(1, 248, true, -1).unwrap();
    assert_eq!(cols.0.map(|c| c.width), [93, 80, 75]);
}
#[derive(Default)]
struct RegistryProbe {
    map: HashMap<i32, i32>,
    created: usize,
}
impl Registry for RegistryProbe {
    type Handle = i32;
    type Error = ();
    fn equal(&self, a: i32, b: i32) -> Result<bool, ()> {
        Ok(a == b)
    }
    fn get(&mut self, k: i32) -> Result<Option<i32>, ()> {
        Ok(self.map.get(&k).copied())
    }
    fn materialize(&mut self, k: i32) -> Result<i32, ()> {
        self.created += 1;
        Ok(k + 100)
    }
    fn put(&mut self, k: i32, v: i32) -> Result<(), ()> {
        self.map.insert(k, v);
        Ok(())
    }
    fn parent(&mut self, k: i32) -> Result<Option<i32>, ()> {
        Ok((k == 2).then_some(1))
    }
    fn fallback(&mut self, k: Option<i32>) -> Result<Option<i32>, ()> {
        self.lookup(k, 0)
    }
}
#[test]
fn renderer_lookup_shares_parent_entries_and_falls_back_for_interfaces() {
    let mut p = RegistryProbe::default();
    p.map.insert(1, 1);
    p.map.insert(0, 0);
    assert_eq!(p.lookup(Some(2), 0), Ok(Some(101)));
    assert_eq!(p.lookup(Some(1), 0), Ok(Some(101)));
    assert_eq!(p.created, 1);
    assert_eq!(p.lookup(Some(3), 0), Ok(Some(100)));
    assert_eq!(p.created, 2);
    p.map.remove(&0);
    assert_eq!(p.lookup(Some(3), 0), Ok(None));
}
