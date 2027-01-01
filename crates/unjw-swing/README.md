# Swing for unjw

Enable `swing` to use the Rust API through `unjw::swing`. Default builds
exclude this crate. The implementation is handwritten from the
project’s former `java/swing/src/main/java` tree. Building it requires
neither a JDK nor generated class files.

## Code layout

* [resources/](resources/) holds the package assets and Rust lookup tables.
  [assets.rs](src/assets.rs) maps the original icon, sound and text resource
  names to their bytes for class loader lookups.

* [src/](src/) contains the Rust implementations. [src/api/](src/api/)
  defines the Swing class hierarchy, members, constants and annotations.
  The crate can query these definitions without linking the VM.
* [bridge/link/](bridge/link/) and [bridge/runtime/](bridge/runtime/)
  use private linker and runtime types. The main crate compiles them through
  feature-gated module paths. They handle guest objects, virtual methods,
  callbacks and conversion between Java and Rust values. Some event and UI
  behavior still needs to move from the bridge into the standalone crate.
* The VM [class file adapter](../../src/java/classfile/swing.rs) converts a
  definition into the representation used by the class loader.

## Direct Rust implementation

The port is in progress. These modules use Rust values and callbacks. The
Java application bindings cover a smaller subset, listed below.

* `controls`, `choice`, `spinner`, `colorchooser`, `filechooser`, `menu`,
  `panes`, `desktop` and `windows` hold component state and handle interactions.
  Displaying a top-level window still requires an AWT peer.
  `JOptionPane` supports text, combo box and list input. Use
  `show_text_input_dialog` to edit a string with a `JTextField`.
  `BasicFileChooserUI` resolves file patterns against the host file system
  view. The chooser preserves the identity of its accept-all filter and
  uses application file names and icons in list and detail views.
  `BasicColorChooserUI` keeps channel values in sync when applications
  replace the selection model. Diagram cursors invert the underlying
  pixels, including both strokes at their intersection. Use `edit_channel`
  or `edit_hex` to commit a change across all panels. With host font
  metrics, `paint_with_metrics` displays the initial and selected colors,
  contrast squares and localized preview text.
  `InstalledUI::spinner_ui` paints the formatted editor and both arrow buttons
  using the installed Metal theme or Nimbus painters. The accessible editing
  operations share the field's formatter and selection.
  `JSpinner::new` chooses a list or primitive numeric editor automatically
  for displayable values. Its default decimal format uses a period and comma
  grouping. Hosts supply localized number formats and calendar formats.
  For borrowed or opaque model values, use `JSpinner::without_editor` and
  supply a custom editor. Spinner buttons support click, drag and timed repeat. A model replacement
  rebuilds a standard editor and preserves an explicitly supplied editor.
  Use the spinner's list, numeric and date setters to keep the existing
  editor and update its completion candidates or bounds in place.
* `layout`, `spring`, `utilities` and `managers` cover sizing, positioning,
  focus traversal, dirty regions, clipped child painting and tooltip timing.
  HTML labels and buttons share the editor’s whitespace handling and support
  line breaks, wrapping, foreground and background colors and decorations.
  Hosts can implement `FontMetrics::styled_width` and `Graphics::styled_label`
  for bold and italic text. Hosts supply inline images and their intrinsic
  sizes through `FontMetrics::html_image`.
  `ComponentHierarchy` tracks parent changes and ancestor events.
  `JComponent::layout_child` combines explicit dimensions, UI measurements
  and host defaults. `SwingUtilities::paint_immediately` computes the
  clipped painting root and accounts for overlapping siblings.
  `bindings` resolves key strokes on the focus owner, ancestors and window.
  `SwingUtilities::dispatch_key_bindings` lets the host resolve application
  actions and UI commands before mutating a control. `SwingContext::request_focus`
  checks the permanent focus owner's input verifier before calling AWT.
* `accessible` exposes names, states, selection, values and actions for a
  subset of controls. Platform accessibility bridges remain host work.
* `table_view` and `tree_view` connect selection, sorting and expansion to
  visible rows. Use the table's mutation methods to keep sorting, row heights,
  selection and editing in sync. When modifying the model directly, pass
  its event to `table_changed`. A column renderer takes priority over the
  table default and follows its column through reordering. The list equivalent is `list_data_changed`.
  List cell renderers determine individual row heights in vertical lists.
  `BasicTableUI::paint_with_metrics` uses the label renderer for cell alignment,
  icons and inline HTML. Without font metrics, cells display plain text.
  Trees with automatic row heights use the same bounds for hit testing
  and painting multiline labels.
  Use `node.user_object()` for a snapshot of a tree node's value and
  `value_for_path_changed` to notify listeners when replacing it.
  `JTree::edit_path_with` commits edits to the existing node. The tree's
  `remove_node` and `reload_node` methods also update selection and expansion.
* `panes` lays out row and column headers, scroll bars and corners. The
  `Scrollable` implementations supply unit and page increments for list,
  table, tree and text views. `BasicScrollPaneUI::wheel_with_view` uses
  those increments for each step of a wheel event.
* `UIManager::install_input_map` installs keyboard defaults below application
  mappings. The Basic list, table, tree and tab delegates accept named
  commands via `perform_action`. Button mnemonics and default buttons use
  window bindings. `EventQueue::dispatch_key_event` filters releases and
  respects the active modal internal frame.
* `dispatch` queues work for the dispatch thread. `action`, `event`, `timer`, `progress` and `undo` handle
  callbacks, scheduling and edits. The queue handles timers started with
  `start_timer`, including while an internal option dialog runs. Hosts should
  call `accepts_input` before delivering pointer events and use `timer_wait`
  to schedule the next wakeup if driving dispatch themselves.
  `BasicFileChooserUI::rescan_async` and `JEditorPane::set_page_async`
  accept a host executor. The queue delivers results to the dispatch thread
  and the component discards obsolete results.
* `text` includes UTF-16 storage, positions, styles, formatted input, text views
  and partial HTML, CSS and RTF support. The HTML DTD, default stylesheet and
  RTF character maps in `resources` come from the local Swing tree. Styled
  document history records affected paragraphs and restores character runs,
  line boundaries and positions during undo and redo. Text controls track
  focus, highlight ranges and caret visibility. The host supplies timer ticks.
  Use `JTextPane::set_document` to move caret tracking to another styled
  document. `CaretMouseHandler` processes left-button presses, selections
  and drags. Navigation filters can adjust selection endpoints and keyboard
  movement. `JEditorPane::copy_selection` and `paste_transfer` support
  inline HTML, RTF and plain text. The host owns the clipboard.
  `HTMLDocument::set_document_url` supplies the document location for
  relative base references. Changes to base elements follow undo and redo.
  Spinner editors support list completion, numeric input and date fields.
* `border`, `defaults` and `plaf` include paint operations, basic delegates,
  multiplexing, Metal themes and Nimbus color and coordinate calculations.
  Metal and Synth share file selection, navigation and details views. Synth
  reads a subset of style XML and delegates resource lookup to the host.
  `UIManager::installed_ui()` selects Metal or Nimbus delegates. Obtain a
  fresh installation after changing look and feel defaults. Use
  `with_combo_box` for popup state and painting, and `paint_text` for
  text fields and text areas. Nimbus resolves
  component overrides and uses the local palette, paths and gradients. Tests
  check state lookup and drawing bounds. Pixel equivalence is unverified.
* `group_layout` handles linked component sizes, baselines, automatic gaps,
  visibility and right-to-left placement. `printing` paginates text and tables.
* Graphics operations, fonts, filesystem access and scheduling require host
  callbacks. The VM bindings for these interfaces, complete UI delegates
  and full document format compatibility are still in progress.

## Java application bindings

Java applications can use the following operations without a Swing JAR.

* `JTable` uses application models, vectors or live row arrays. Row
  insertions and deletions shift shared selections once. Structural changes
  rebuild the columns when automatic column creation is enabled. A table
  can have its own column model, selection model and row sorter.
  `JTableHeader` tracks column model replacement, resizing, dragged
  columns and the direction of the component.
* `DefaultCellEditor` supports text fields, check boxes and combo boxes.
  Selection changes during combo popup preparation leave the editor open.
  `JTable` maps reordered columns to model cells, invokes application
  renderers, commits edits to the model and handles cancellation.
  Custom string constructors and locale-specific numeric editing still
  need work.
* `JTree` accepts an application model, builds the sample tree or loads children lazily from arrays, vectors and hash tables. Paths
  Paths map to visible rows as branches open and close. Applications can listen
  for expansion events, supply a selection model and edit node values.
  The table and tree delegates use guest renderers and expose keyboard
  actions. Painting and input support is partial, including drag gestures.
* `ToolTipManager` tracks listener registration. Tables and lists translate
  mouse events into cell coordinates for the renderer and fall back to
  the component tip. Delayed display uses Swing timers. Screen placement and
  HTML rendering still need work.
* `TransferHandler` supports non-drop transfers and a clipboard shared
  within a headless application. Native desktop drag and drop and the
  system clipboard remain separate work.
* `JDesktopPane` manages internal frames, desktop icons and frame order.
  `JLayer` delegates painting and event handling to a `LayerUI`.
  `JFileChooser` and `JOptionPane` expose headless component state and actions.
  Native dialogs and some delegate layouts are still pending.
* `SwingWorker` uses a guest FutureTask to run application code. Published
  chunks and progress notifications are coalesced until the event queue
  delivers them. The precise delivery delay can differ from the reference.
* Text attributes use identity-based style keys, parent resolution and
  named styles. The current style pool retains small sets for the lifetime
  of its context. Styled documents support paragraph and character attributes,
  logical styles, undo and redo. Serialization and preserving unaffected
  element identities across all edits remain pending.
* Editor kits provide plain and styled text actions and document I/O.
  HTML element edits splice parser events and update only the changed
  text range. Rebuilding the tree can replace unaffected elements. Direct
  text edits may leave the stored events out of date. HTML parsing, CSS,
  page loading and RTF round trips remain partially implemented.
  In headless mode an asynchronous page load drains queued UI events
  when installing its document and notifying page listeners. This lets
  a caller wait for the page event before returning from main.
* Text views support wrapping, table layout and asynchronous zone layout.
  The VM distinguishes arrays of Swing interfaces with identical storage
  layouts, including `Position[]` and `CaretListener[]`.
* `ProgressMonitor` and `ProgressMonitorInputStream` track byte counts and
  use the estimated completion time to decide when to display progress.
  In headless mode a popup attempt raises `HeadlessException`.
* `Timer` exposes settings, listener registration and explicit action
  dispatch. A shared daemon timer posts due actions to the AWT queue.
  The headless CLI drains this queue after the main method returns.
* `JMenuBar` tracks selection and notifies listeners when the model or
  margins change. Check box and radio menu items share button selection
  and action bindings. Popup insertion preserves the removal and addition
  order observed by application code. Menu selection routes mouse and key
  events through the guest hierarchy. Menu items notify accessibility
  listeners when their armed, pressed or selected state changes.
* `Spring` supports constants, component dimensions, negation, scaling,
  sums and maxima. Compound springs share operands and call application
  overrides when distributing a new value or clearing the cache.
  `SpringLayout` derives edges, centers and baselines from the last two
  constraints on each axis. Proxies resolve the current constraints on
  other components, including after a replacement.
* `JViewport` and `JScrollPane` coordinate view positions, scrollbar
  models and headers. Comparisons cover replacement of both scrollbars
  and their models, the Metal scroll pane border and right-to-left
  layout. Window blitting, backing stores and wheel input remain unverified.
* `JList` uses application models and renderers to compute cell bounds,
  wrap rows or columns, track selection across model changes and expose
  accessible children. Tests cover list painting and mouse selection.
* `JComboBox` supports model replacement, selection and editing events,
  key selection and switching between Metal and Nimbus. The popup list tracks
  model and renderer replacement. Tests cover mouse release and uninstall.
  Tests simulate dragging and autoscroll. Screen placement remains unverified.
* `JToolBar` supports action buttons, component lookup, margins and rollover.
  Orientation changes update the default layout and rotate toolbar separators.
  Java applications still need floating windows, drag handling and custom
  action change listeners.
* `JTabbedPane` supports insertion, removal, selection and per-tab properties.
  A tab with no tooltip suppresses the pane tooltip over that tab.
  Tests cover wrapped layouts and accessible page identity, names and
  selection. Tests also cover tab painting and scroll button creation.
* `JSplitPane` lays out both panes and the divider, applies resize weights
  and paints the Metal border. Tests exercise divider dragging and one-touch controls.
* `TabSet` and `TabStop` support tab lookup, comparison and hashing.
* `GroupLayout` calculates spring sizes, baselines and preferred gaps with
  the host's insets and layout style. The comparison covers both orientations.
* `JTextField` dispatches action listeners in reverse registration order,
  measures columns and adjusts the horizontal range to reveal a rectangle.
* `LayoutStyle` supports application overrides and the Metal and Nimbus
  spacing rules covered by the comparison fixtures.
* `BoxLayout` and `OverlayLayout` calculate child positions and dimensions.
  `Box` provides struts, glue, rigid areas and resizable fillers.
  `JLayeredPane` maintains layer and position for Swing and AWT children.
  `JRootPane` lays out its menu, content, layered and glass panes and
  tracks the default button.
* `KeyStroke` uses the guest AWT parser and caches equivalent strokes.
  `InputVerifier` supports source and target checks and the verification
  flags on `JComponent`. Window focus traversal remains unverified.
* `InputMap`, `ComponentInputMap`, `ActionMap` and their UI resources support
  parent lookup, key enumeration, and replacement of installed UI parents.
  Components can register keyboard listeners. `SwingUtilities` routes key
  events through the focus owner and its ancestors. Window registrations,
  extended key codes, and map serialization remain incomplete.
* `AbstractAction` supports named properties, changes to enabled state,
  listener registration and cloning. Clones have independent values and
  retain any existing property change support.
* `SwingUtilities` supports ancestry queries, point and rectangle conversions,
  mouse button tests, hit testing, and updating a component tree. The comparison
  uses a detached hierarchy. Native windows and menu-specific children need
  further work.
* Both `SwingUtilities.layoutCompoundLabel` overloads use Rust placement
  with application font metrics and icon sizes. Tests cover plain text,
  clipping, missing labels or icons and right-to-left orientation.
  HTML, complex text clipping and negative glyph bearings still need
  guest integration.
* Geometry queries support reusable output objects and application-provided
  coordinates. Listener queries include Swing and inherited AWT listeners.
* Accessible contexts for panels, separators, tooltips, popup menus and cell
  renderer panes use the public AWT container accessibility API.
* `CellRendererPane` paints through a clipped graphics copy, temporarily
  disables double buffering and parks the component after painting.
  `scrollRectToVisible` converts coordinates through AWT containers and
  stops at a renderer pane.
* `JComponent.paint` and `print` dispatch to application hooks in order,
  with a separate graphics context for each child. The comparison covers
  clipping, painted borders, UI updates and printing on buffered images.
  Repaint requests reach the current `RepaintManager`. Comparisons cover
  immediate painting, buffer reuse and size limits. Onscreen double buffering
  and skipping obscured children still need work.
* Buttons support action changes, model listener factories, mnemonics,
  disabled icons, restoration of UI margins and accessible clicks.
  The guest calls `doClick()` after Rust validates the action index so
  that the scheduler can resume the sleeping thread.
* `JLabel` handles text, mnemonic indices, label targets and accessible
  relations. The basic delegate uses application metrics and painting hooks
  for plain labels and installs keyboard actions. HTML rendering and focus
  transfer in native windows need further work.
* `ImageIcon` uses AWT image loading and tracking, including application
  image observers. `FileSystemView` supports the guest Unix file system,
  file filtering, folder creation and application-provided icons. The
  sized icon overload uses AWT scaling.
* `GrayFilter` handles disabled images, including multi-resolution variants.
* `JColorChooser` installs application panels, tracks their enabled state,
  paints the default preview, and reconnects change listeners on model replacement.
  Java 25 applications can toggle alpha editing on channel panels.
  Native diagram and swatch painting still need guest component integration.
* `JComponent` initializes its locale from the Swing default. Application
  size overrides take priority over UI measurements and container defaults.
  Visible rectangles account for ancestor clipping, and insets come from
  the installed border.
* `JFormattedTextField` can use application-defined formatters. The
  `DefaultFormatterFactory` selects the display, edit, null or default
  formatter when a value is assigned. A failed parse during `commitEdit`
  preserves the previous value.
  Number and date formatters call the application's `Format` and check
  bounds. `MaskFormatter` supports literals, character restrictions and
  placeholders during conversion.
* `JPopupMenu` delegates popup creation to `PopupFactory`,
  including factories supplied by applications.
* `JPanel` accepts an application layout manager or the default flow layout.
  `JSeparator` checks orientation changes and `JToolTip` retains its target
  and tip text. These components support custom UI delegates and switching
  between Metal and Nimbus.
* `AbstractSpinnerModel`, `SpinnerListModel`, `SpinnerNumberModel` and
  `SpinnerDateModel` support changes and listener callbacks. The list model
  retains the application's list or array view. Number steps preserve the
  wrapper type for the six primitive numeric wrappers. Date arithmetic uses
  the VM's calendar. Bounds can be application-defined comparables.
  `JSpinner` forwards changes from its current model, keeps explicitly
  installed editors across model replacements and commits list, numeric
  and date input. Number and date editors accept custom format patterns.
  Full layout, focus handling and accessibility are pending.
* Applications can implement Swing interfaces including `SpinnerModel`,
  `TabableView` and `TabExpander`. `SwingContracts` exercises guest method
  dispatch and a change listener through these interfaces.
  `SwingCallbacks` checks the default methods on `Action` and `SynthIcon`
  with application overrides on Java 25.
* `DefaultBoundedRangeModel` and `DefaultSingleSelectionModel` provide property updates and change notifications.
* `JProgressBar`, `JSlider` and `JScrollBar` expose their bounded range
  models. The comparisons cover listener changes after model replacement,
  progress strings, tick settings and adjustment events.
* `DefaultListSelectionModel` supports multiple intervals, anchor and lead changes, adjusting events, index shifts and selection snapshots.
* `DefaultListModel` and `DefaultComboBoxModel` support item edits, combo box selection and list data notifications.
* `DefaultTableModel` supports dimensions, named columns, array and vector constructors, cell updates, row edits, resizing and table events. The model retains supplied vectors and exposes its live rows through `getDataVector()`.
* `RowFilter` supports regular expressions, numbers, dates, conjunction, disjunction and negation. `RowSorterEvent` exposes the previous row mapping.
* `DefaultRowSorter` and `TableRowSorter` support multi-column sorting, model and view index conversion, filtered views, custom comparators and string converters. Updates currently rebuild the mappings.
* `TableColumn` and `DefaultTableColumnModel` support width constraints, property listeners, column movement, selection, and width totals.
* `EventListenerList` exposes typed snapshots and supports duplicate registrations. Menu path changes, menu input events, tree selection events and hyperlink events are available. Menu rendering and full input routing are pending.
* `SwingPropertyChangeSupport` and `SwingUtilities.invokeLater` use the AWT event queue. In headless CLI commands built with `swing`, deferred work drains in FIFO order after main returns. A separate concurrent dispatch thread is pending.
* `DefaultMutableTreeNode` and `DefaultTreeModel` support parent and child access, insertion, reparenting and removal. `TreePath` and `TreeModelEvent` support paths and notifications for edits, insertions, removals and structural changes.
* `DefaultTreeSelectionModel` tracks selected paths, the lead path, and mapped rows. After removing a path, the model enumerates the remaining paths in guest Hashtable order. Identity hashes can differ across runtimes. The selection comparison also uses nodes with fixed hashes to check ordering and the lead path.
* `JInternalFrame` supports basic headless state, iconification and close notifications. Window display, property vetoes and desktop integration are pending.
* `SizeSequence` supports position and index lookups, size changes, insertions and removals.
* `SizeRequirements` supports tiled and aligned layout calculations. `SwingUtilities` provides rectangle containment, intersection, union and difference.
* `DefaultButtonModel`, `ToggleButtonModel` and `ButtonGroup` handle selection, activation, action commands, and item and change notifications. `JLabel`, `JButton`, `JToggleButton`, `JCheckBox` and `JRadioButton` expose basic properties. Buttons support programmatic clicks and model replacement.
* `PlainDocument` supports UTF-16 edits, document properties, change listeners, and reads into a `Segment`. Positions track edits, and the default root exposes line elements with the implicit final newline. Document events report added and removed line elements. Text fields and areas support selection, caret movement, and replacement. Text areas provide logical line offsets and retain explicit tab sizes on document replacement. Text fields expose alignment and a horizontal visibility model. Password fields expose echo characters and return independent character arrays.
* `UndoManager` receives `UndoableEditEvent` notifications from plain documents. It supports undo, redo, history limits and discard, significant edits, and named actions. `CompoundEdit` groups application edits and replays them in order. `StateEdit` removes unchanged entries before restoring a snapshot. `UndoableEditSupport` batches nested updates. Undo does not yet restore all position and element identities.
* Applications can subclass abstract UI delegates including `ComboBoxUI`, `MenuItemUI` and `SpinnerUI`.
* `UIManager` lists Metal and Nimbus. The [local resource tables](resources/)
  contain English, German, Japanese and simplified Chinese strings from the
  Basic, Metal and Synth bundles. Tests cover typed defaults, change listeners,
  lazy and active values, and input maps created from key and action pairs.
  Application settings take precedence over look and feel defaults. Removing
  an override exposes the underlying value. Tests exercise combined key enumeration
  and application resource bundles.
* `MultiLookAndFeel` maps 43 UI IDs to 30 delegate classes. Applications
  can register auxiliary delegates for buttons, labels, panels, separators,
  spinners, progress bars, sliders, scroll bars, popup menus and tooltips. The protected delegate vector is live and `getUIs` returns
  a copy. [SwingMulti](../../tests/fixtures/SwingMulti.java) checks lookup,
  order and removal. [SwingDispatch](../../tests/fixtures/SwingDispatch.java)
  checks callbacks and return values for panel and combo box delegates.
* UI resources include color, font, dimension and inset constructors, icon and border delegates,
  and empty, line, compound, matte, bevel, soft bevel, etched, stroke and titled borders.
  The Rust painters call public AWT drawing methods on the supplied graphics.
  [SwingBorders](../../tests/fixtures/SwingBorders.java) and
  [SwingMatte](../../tests/fixtures/SwingMatte.java) compare pixels and insets.
  [SwingTitle](../../tests/fixtures/SwingTitle.java) exercises six title
  positions and nested borders. [SwingStroke](../../tests/fixtures/SwingStroke.java)
  compares the entire image with an AWT stroke on each backend. AWT coverage
  for fractional edges still differs across the two rasterizers.
* `FileNameExtensionFilter` accepts directories and matches extensions using
  the last dot of the guest file name. The [comparison](../../tests/fixtures/SwingFileFilter.java)
  includes application-defined files and defensive copies.

The compiler supplies declarations when the application has no definition of
its own. Rust computes model transitions and remaps table cells. The Wasm
adapter keeps object references in the guest heap and invokes Java listeners.
Enable the feature both when converting an application and when running it.
The declaration inventory covers all 995 public and protected types and
13,084 members in the project reference, including internal packages.
Behavioral coverage varies by class. Window peers, event timing, document
identity across undo operations and pixel-level compatibility require
separate checks.

[Action context](../../tests/fixtures/SwingActionContext.java) exercises
mouse modifiers and timestamps on the AWT dispatch thread.
[Combo box reentry](../../tests/fixtures/SwingComboReentry.java) checks
that listener exceptions clear the recursion guard.
[Input methods](../../tests/fixtures/SwingImeDispatch.java) exercise typed
keys and keymap actions for committed text.

```sh
tools/low-load cargo build --offline --locked --bin unjw --features swing
tools/low-load bash tests/compare-swing.sh
# For focused comparisons, name one or more fixtures.
tools/low-load bash tests/compare-swing.sh --batch SwingStyleContext SwingStyledDocument
tools/low-load bash tests/compare-swing.sh --batch SwingTextContent SwingDefaultCaret SwingNavigationFilter SwingCaretEvents SwingHighlighter
tools/low-load bash tests/compare-swing.sh SwingSorter SwingFilter
# Link once per Java release, keep separate processes for each group.
tools/low-load bash tests/compare-swing.sh --shared-groups SwingActionContext SwingImeDispatch 'SwingComboReentry SwingComboEvents'

# Share one JVM per release for independent Java 8-compatible fixtures.
tools/low-load bash tests/compare-swing.sh --batch SwingTableKeys SwingTreeKeys
tools/low-load cargo test --offline --locked --manifest-path crates/unjw-swing/Cargo.toml --target-dir target --test declarations -- --ignored --nocapture
tools/low-load cargo test --offline --locked --features swing --lib local_swing_api_inventory -- --ignored --nocapture
tools/low-load cargo test --offline --locked --features swing --lib local_swing_link_audit -- --ignored --nocapture
tools/low-load cargo test --offline --manifest-path crates/unjw-swing/Cargo.toml --target-dir target -- --include-ignored
```

For expensive UI comparisons, `--shared-groups` shares a Wasm module and a
temporary AOT cache across independent runs. A group containing a Java 25
fixture runs only on 25. In this mode each guest receives an empty private
`/tmp` directory and no host commands. Use `--groups` for applications
that need access to checkout files or independent linking.

[Comparison scripts](../../tests/extract-swing-reference.sh) extract the
former Java module from commit `83139b2fd4adccea1b69c1ea91f163a533d64f78d42f788fb7145fd051021eea`
into a temporary directory. Only reference tests need that Git history.
The CLI comparison uses JDK 25 to compile these sources as a
reference and passes only application classes to unjw. It tests Java 8
and 25, with newer APIs such as sized file icons and selected indices tested only on 25.

The crate inventory checks declarations without compiling the VM. The
second inventory also checks how the VM converts each class definition.
The link audit asks the linker to resolve individual native methods, so
one inaccessible field cannot hide unrelated failures. Set `UNJW_SWING_AUDIT`
to a class prefix to focus the audit. Set `UNJW_SWING_AUDIT_WASM=1` to
link those methods as entry points after resolution succeeds and
`UNJW_VALIDATE_ALL_BODIES=1` to report all invalid Wasm functions in tests.
The full audit resolved 13,364 methods for Java 8 and 13,375 for Java 25
and validated both Wasm modules. Java 8 uses a single cached image and
omits the private painter class that extends AbstractMultiResolutionImage.
The four overloads that accept FocusEvent.Cause require Java 9 or later.
Application comparisons check the behavior of the resulting code.

The crate inventory also compares direct superclasses, required interfaces
and class modifiers. Each inventory compiles the reference with javac 25 and counts public and
protected declarations by owner, name, descriptor, visibility and static
modifier. Set `UNJW_SWING_DETAILS` to a class name prefix such as
`javax/swing/undo/` to list gaps. The counts do not measure behavior,
inherited methods or full binary compatibility.

The ignored Rust comparisons require javac and java. The model comparison
patches java.desktop with the local model sources for OptionalSwing and
SwingRange. The component comparison uses JDK 25 to compile the full reference
and runs SwingDirect through the comparison-only SwingHost launcher. It checks
button groups, accessible actions and values, styled text, positions and undo
against the direct Rust API.

See [LICENSE](LICENSE) and [additional license information](ADDITIONAL_LICENSE_INFO).
