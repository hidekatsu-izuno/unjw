# Swing models for unjw

Enable `swing` to use the Rust API through `unjw::swing`. Default builds
exclude this crate. The implementation is handwritten from the
[local Swing tree](../../java/swing/src/main/java). Building it requires
neither a JDK nor generated class files.

## Direct Rust implementation

The port is in progress. These modules use Rust values and callbacks. The
Java application bindings cover a smaller subset, listed below.

* `controls`, `choice`, `spinner`, `colorchooser`, `filechooser`, `menu`,
  `panes`, `desktop` and `windows` hold component state and handle interactions.
  Displaying a top-level window still requires an AWT peer.
* `layout`, `spring`, `utilities` and `managers` cover sizing, positioning,
  focus traversal, keyboard bindings, dirty regions and tooltip timing.
* `table_view` and `tree_view` connect selection, sorting and expansion to
  visible rows. `action`, `event`, `timer`, `progress` and `undo` handle
  callbacks, scheduling and edits.
* `text` includes UTF-16 storage, positions, styles, formatted input, text views
  and partial HTML, CSS and RTF support. The HTML DTD, default stylesheet and
  RTF character maps in `resources` come from the local Swing tree.
* `border`, `defaults` and `plaf` include paint operations, basic delegates,
  multiplexing, Metal themes and Nimbus color and coordinate calculations.
  The graphics backend and the full set of UI delegates are still pending.

## Java application bindings

Java applications can use the following operations without a Swing JAR.

* `DefaultBoundedRangeModel` and `DefaultSingleSelectionModel` provide property updates and change notifications.
* `DefaultListSelectionModel` supports multiple intervals, anchor and lead changes, adjusting events, index shifts and selection snapshots.
* `DefaultListModel` and `DefaultComboBoxModel` support item edits, combo box selection and list data notifications.
* `DefaultTableModel` supports dimensions, named columns, array and vector constructors, cell updates, row edits, resizing and table events. The model retains supplied vectors and exposes its live rows through `getDataVector()`.
* `RowFilter` supports regular expressions, numbers, dates, conjunction, disjunction and negation. `RowSorterEvent` exposes the previous row mapping.
* `DefaultRowSorter` and `TableRowSorter` support multi-column sorting, model and view index conversion, filtered views, custom comparators and string converters. Updates currently rebuild the mappings.
* `TableColumn` and `DefaultTableColumnModel` support width constraints, property listeners, column movement, selection, and width totals.
* `EventListenerList` exposes typed snapshots and supports duplicate registrations. Menu path changes, menu input events, tree selection events and hyperlink events are available. Menu rendering and full input routing are pending.
* `SwingPropertyChangeSupport` and `SwingUtilities.invokeLater` use the AWT event queue. In headless CLI commands built with `swing`, deferred work drains in FIFO order after main returns. A separate concurrent dispatch thread is pending.
* `DefaultMutableTreeNode` and `DefaultTreeModel` support parent and child access, insertion, reparenting and removal. `TreePath` and `TreeModelEvent` support paths and notifications for edits, insertions, removals and structural changes.
* `DefaultTreeSelectionModel` tracks selected paths, the lead path, and mapped rows. Removal currently keeps surviving paths in insertion order. The local Java model may enumerate them in hash order.
* `JInternalFrame` supports basic headless state, iconification and close notifications. Window display, property vetoes and desktop integration are pending.
* `SizeRequirements` supports tiled and aligned layout calculations. `SwingUtilities` provides rectangle containment, intersection, union and difference.
* `DefaultButtonModel`, `ToggleButtonModel` and `ButtonGroup` handle selection, activation, action commands, and item and change notifications. `JLabel`, `JButton`, `JToggleButton`, `JCheckBox` and `JRadioButton` expose basic properties. Buttons support programmatic clicks and model replacement.
* `PlainDocument` supports UTF-16 edits, document properties, change listeners, and reads into a `Segment`. Positions track edits, and the default root exposes line elements with the implicit final newline. Document events report added and removed line elements. Text fields and areas support selection, caret movement, and replacement. Text areas provide logical line offsets. Password fields return independent character arrays.
* `UndoManager` receives `UndoableEditEvent` notifications from plain documents. It supports undo, redo, history limits and discard, significant edits, and named actions. `CompoundEdit` groups application edits and replays them in order. `StateEdit` removes unchanged entries before restoring a snapshot. `UndoableEditSupport` batches nested updates. Undo does not yet restore all position and element identities.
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
# For focused comparisons, name one or more fixtures.
tools/low-load bash tests/compare-swing.sh SwingSorter SwingFilter
tools/low-load cargo test --offline --locked --features swing --lib local_swing_api_inventory -- --ignored --nocapture
tools/low-load cargo test --offline --manifest-path crates/unjw-swing/Cargo.toml --target-dir target -- --include-ignored
```

The CLI comparison uses JDK 25 to compile the local Swing sources as a
reference and passes only application classes to unjw. It tests Java 8
and 25, with newer selection APIs tested only on 25.

The inventory compiles the checkout with javac 25 and counts public and
protected declarations by owner, name, descriptor, visibility and static
modifier. Set `UNJW_SWING_DETAILS` to a class name prefix such as
`javax/swing/undo/` to list gaps. The counts do not measure behavior,
inherited methods or full binary compatibility.

The ignored Rust comparison test needs javac and java. It patches java.desktop
with the model sources from this checkout and compares the output of
OptionalSwing and SwingRange with calls to the Rust models.

See [LICENSE](LICENSE) and [additional license information](ADDITIONAL_LICENSE_INFO).
