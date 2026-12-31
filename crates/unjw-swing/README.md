# Swing models for unjw

Enable `swing` to use the Rust API through `unjw::swing`. Default builds
exclude this crate. The implementation is handwritten from the
[local Swing tree](../../java/swing/src/main/java). Building it requires
neither a JDK nor generated class files.

The current subset covers button states, bounded ranges, lists, selection intervals,
combo boxes, tables, mutable trees, listener notifications, layout size
requirements, UTF-16 plain text edits and undo history. These APIs use Rust values and callbacks.

Java applications can use the following operations without a Swing JAR.

* `DefaultBoundedRangeModel` and `DefaultSingleSelectionModel` provide property updates and change notifications.
* `DefaultListSelectionModel` supports multiple intervals, anchor and lead changes, adjusting events, index shifts and selection snapshots.
* `DefaultListModel` and `DefaultComboBoxModel` support item edits, combo box selection and list data notifications.
* `DefaultTableModel` supports dimension-based construction, cell updates, row edits, resizing and table events. Vector-backed access and named columns are pending.
* `DefaultMutableTreeNode` and `DefaultTreeModel` support parent and child access, insertion, reparenting and removal. `TreePath` and `TreeModelEvent` support paths and notifications for edits, insertions, removals and structural changes.
* `SizeRequirements` supports tiled and aligned layout calculations. `SwingUtilities` provides rectangle containment, intersection, union and difference.
* `DefaultButtonModel`, `ToggleButtonModel` and `ButtonGroup` handle selection, activation, action commands, and item and change notifications. `JLabel`, `JButton`, `JToggleButton`, `JCheckBox` and `JRadioButton` expose basic properties. Buttons support programmatic clicks and model replacement.
* `PlainDocument` supports UTF-16 edits, document properties, change listeners, and reads into a `Segment`. Positions track edits, and the default root exposes line elements with the implicit final newline. Text fields and areas support selection, caret movement, and replacement. Text areas provide logical line offsets. Password fields return independent character arrays.
* `UndoManager` receives `UndoableEditEvent` notifications from plain documents. It supports undo, redo, history limits and discard, significant edits, and named actions. `CompoundEdit` groups application edits and replays them in order. The bindings do not yet implement the complete protected API or restore all position and element identities on undo.
* `UIManager` lists Metal and Nimbus and selects their button and label UI classes. `MultiButtonUI` exposes auxiliary button delegates. The [local resource tables](resources/) contain English, German, Japanese and simplified Chinese strings from the Basic, Metal and Synth bundles.
* UI resources include color, font, dimension and inset constructors, icon and border delegates, and empty borders.

The compiler supplies declarations when the application has no definition of
its own. Rust computes model transitions and remaps table cells. The Wasm
adapter keeps object references in the guest heap and invokes Java listeners.
Enable the feature both when converting an application and when running it.
The bindings cover a subset of the Java APIs. Selecting a UI class does
not paint the component. The complete Metal and Nimbus painters, Synth XML
loading, windows, most widgets, accessibility and keyboard handling are
still pending. The caret model covers operations outside the event dispatch
thread. It clamps positions on access and does not yet track every
intermediate change in an externally edited document. Button action events currently use the system clock and
zero input modifiers. Applications requiring missing APIs still need the
separate Java library.

```sh
tools/low-load cargo build --offline --locked --bin unjw --features swing
tools/low-load bash tests/compare-swing.sh
tools/low-load cargo test --offline --manifest-path crates/unjw-swing/Cargo.toml --target-dir target -- --include-ignored
```

The CLI comparison uses JDK 25 to compile the local Swing sources as a
reference and passes only application classes to unjw. It tests Java 8
and 25, with newer selection APIs tested only on 25.

The ignored Rust comparison test needs javac and java. It patches java.desktop
with the model sources from this checkout and compares the output of
OptionalSwing and SwingRange with calls to the Rust models.

See [LICENSE](LICENSE) and [additional license information](ADDITIONAL_LICENSE_INFO).
