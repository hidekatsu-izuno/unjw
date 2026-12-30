//! Compare with the local Java implementation, never the JDK implementation.
use std::{cell::RefCell, fmt::Write, path::Path, process::Command, rc::Rc};
use unjw_swing::*;

fn reference(main: &str, work: &Path) -> String {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let fixture = root.join("tests/fixtures").join(format!("{main}.java"));
    assert!(
        Command::new("javac")
            .args(["--release", "8", "-Xlint:-options", "-d"])
            .arg(work)
            .arg(fixture)
            .status()
            .unwrap()
            .success()
    );
    let result = Command::new("java")
        .arg("--patch-module")
        .arg(format!("java.desktop={}/models", work.display()))
        .arg("-cp")
        .arg(work)
        .arg(main)
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    String::from_utf8(result.stdout).unwrap()
}
#[test]
#[ignore = "needs javac and java"]
fn compare_models() {
    let work = std::env::temp_dir().join(format!("unjw-swing-models-{}", std::process::id()));
    std::fs::create_dir(&work).unwrap();
    let java = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../java");
    assert!(
        Command::new("javac")
            .current_dir(java)
            .args(["--release", "8", "-Xlint:-options", "-d"])
            .arg(work.join("models"))
            .arg("@swing/swing-models.list")
            .status()
            .unwrap()
            .success()
    );
    let output = Rc::new(RefCell::new(String::new()));
    let mut list = DefaultListModel::default();
    list.add("one");
    list.add("two");
    writeln!(
        output.borrow_mut(),
        "{}/{}",
        list.remove(0),
        list.items()[0]
    )
    .unwrap();
    let mut combo = DefaultComboBoxModel::default();
    combo.add(Rc::new("first"));
    writeln!(output.borrow_mut(), "{}", combo.selected().unwrap()).unwrap();
    let mut r = DefaultBoundedRangeModel::new(0, 2, 0, 10).unwrap();
    let log = output.clone();
    r.changes
        .add(move |e| writeln!(log.borrow_mut(), "change {}", e.value).unwrap());
    r.set_value(12);
    let mut table = DefaultTableModel::new(1, 2);
    let log = output.clone();
    table.events.add(move |e| {
        if let TableModelEvent::Update {
            column: Some(i), ..
        } = e
        {
            writeln!(log.borrow_mut(), "column {i}").unwrap();
        }
    });
    table.set_value_at(Some("hello"), 0, 1);
    writeln!(output.borrow_mut(), "{}", table.rows()[0][1].unwrap()).unwrap();
    let tree = DefaultTreeModel::new(DefaultMutableTreeNode::new("root", true));
    tree.insert(DefaultMutableTreeNode::new("child", true), &tree.root, 0)
        .unwrap();
    writeln!(output.borrow_mut(), "{}", tree.root.child(0).unwrap().value).unwrap();
    assert_eq!(*output.borrow(), reference("OptionalSwing", &work));

    output.borrow_mut().clear();
    let mut r = DefaultBoundedRangeModel::default();
    let log = output.clone();
    r.changes.add(move |e| {
        writeln!(
            log.borrow_mut(),
            "{}/{}/{}/{}/{}",
            e.value,
            e.extent,
            e.min,
            e.max,
            e.adjusting
        )
        .unwrap()
    });
    for (value, extent, min, max, adjusting) in [
        (30, 999, 40, 10, true),
        (30, 999, 40, 10, true),
        (i32::MAX - 2, i32::MAX, 0, i32::MAX, false),
        (i32::MIN, i32::MAX, 0, i32::MAX, true),
        (-12, -8, 0, 10, false),
    ] {
        r.set_range_properties(Range {
            value,
            extent,
            min,
            max,
            adjusting,
        });
    }
    r.set_adjusting(true);
    r.set_adjusting(true);
    let count = output.borrow().lines().count();
    writeln!(output.borrow_mut(), "notifications={count}").unwrap();
    assert_eq!(*output.borrow(), reference("SwingRange", &work));
    std::fs::remove_dir_all(work).unwrap();
}
