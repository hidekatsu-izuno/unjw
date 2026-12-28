import java.awt.Point;
import java.awt.Rectangle;
import java.awt.datatransfer.Clipboard;
import java.awt.datatransfer.DataFlavor;
import java.io.StringReader;
import java.text.ParseException;
import java.util.ArrayList;
import java.util.List;
import java.util.Vector;
import javax.accessibility.*;
import javax.swing.*;
import javax.swing.event.TableModelEvent;
import javax.swing.plaf.basic.BasicListUI;
import javax.swing.table.DefaultTableModel;
import javax.swing.table.TableRowSorter;
import javax.swing.text.*;
import javax.swing.text.html.StyleSheet;

public class OptionalSwingRegressions {
    // JDK-8393918
    static void clipboard() throws Exception {
        String literal = "<b>猫</b>&lt;";
        String markup = "<html><i>cat</i></html>";
        JList<String> list = new JList<>(new String[]{literal, markup});
        list.setUI(new BasicListUI());
        list.setSelectionInterval(0, 1);
        Clipboard clipboard = new Clipboard("local");
        list.getTransferHandler().exportToClipboard(list, clipboard, TransferHandler.COPY);
        String html = (String) clipboard.getData(
                new DataFlavor("text/html;class=java.lang.String"));
        if (!html.contains("<li>&lt;b&gt;猫&lt;/b&gt;&amp;lt;") || !html.contains("<li>" + markup)
                || !(literal + "\n" + markup).equals(clipboard.getData(DataFlavor.stringFlavor)))
            throw new AssertionError(html);
    }

    // JDK-8390296
    static void defaults() {
        UIDefaults defaults = UIManager.getDefaults();
        UIDefaults laf = UIManager.getLookAndFeelDefaults();
        Object key = new Object();
        laf.put(key, (UIDefaults.LazyValue) table -> { throw new AssertionError("loaded"); });
        try {
            if (!defaults.keySet().contains(key) || !defaults.containsKey(key))
                throw new AssertionError("missing look and feel key");
        } finally {
            laf.remove(key);
        }
        if (defaults.containsKey(key)) throw new AssertionError("removed key");
    }

    // JDK-8391985
    static void navigation() throws Exception {
        PlainDocument document = new PlainDocument();
        document.insertString(0, "x", null);
        View view = new PlainView(document.getDefaultRootElement());
        for (int direction : new int[]{SwingConstants.NORTH, SwingConstants.SOUTH}) {
            Position.Bias[] bias = new Position.Bias[1];
            if (view.getNextVisualPositionFrom(0, Position.Bias.Forward,
                    new Rectangle(), direction, bias) != -1)
                throw new AssertionError("detached view");
        }
    }

    // JDK-8380790
    static void listeners() throws Exception {
        JEditorPane pane = new JEditorPane("text/html", "<a href='a'>A</a>");
        AbstractDocument doc = (AbstractDocument) pane.getDocument();
        var context = pane.getAccessibleContext();
        AccessibleHypertext text = (AccessibleHypertext) context.getAccessibleText();
        int count = doc.getDocumentListeners().length;
        for (int i = 0; i < 5; i++) context.getAccessibleText();
        if (doc.getDocumentListeners().length != count)
            throw new AssertionError("document listeners accumulated");
        if (text.getLinkCount() != 1) throw new AssertionError("missing link");
        doc.remove(0, doc.getLength());
        if (text.getLinkCount() != 0) throw new AssertionError("stale link");
        pane.setDocument(pane.getEditorKit().createDefaultDocument());
        context.getAccessibleText();
        for (var listener : doc.getDocumentListeners())
            if (listener == text) throw new AssertionError("old document retained listener");
    }

    // JDK-6291631
    static void tableCoordinates() {
        JTable table = new JTable(2, 1);
        for (int height : new int[]{table.getRowHeight(), 25}) {
            if (height == 25) table.setRowHeight(0, height);
            if (table.rowAtPoint(new Point(0, -1)) != -1
                    || table.rowAtPoint(new Point(0, 0)) != 0
                    || table.rowAtPoint(new Point(0, height)) != 1)
                throw new AssertionError("row boundary");
        }
    }

    // JDK-6575588, JDK-4777756, JDK-6669521
    static void tableEditing() {
        DefaultTableModel model = new DefaultTableModel(3, 1);
        JTable table = new JTable(model);
        if (!table.editCellAt(1, 0)) throw new AssertionError();
        model.removeRow(0);
        if (table.getEditingRow() != 0) throw new AssertionError("shift after removal");
        model.insertRow(0, new Object[]{"before"});
        if (table.getEditingRow() != 1) throw new AssertionError("shift after insertion");
        model.removeRow(1);
        if (table.isEditing() || table.getEditingRow() != -1 || model.getValueAt(1, 0) != null)
            throw new AssertionError("deleted cell still active");
        if (!table.editCellAt(0, 0)) throw new AssertionError();
        model.fireTableDataChanged();
        if (table.isEditing()) throw new AssertionError("stale editor after refresh");
        if (!table.editCellAt(0, 0)) throw new AssertionError();
        table.setEnabled(false);
        if (table.isEditing() || table.getEditorComponent() != null)
            throw new AssertionError("active editor on disabled table");
    }

    // JDK-8366188
    static void tableSelection() {
        DefaultTableModel filtered = new DefaultTableModel(new Object[][]{{0}, {1}, {2}}, new Object[]{"a"});
        JTable table = new JTable(filtered);
        TableRowSorter<DefaultTableModel> sorter = new TableRowSorter<>(filtered);
        table.setRowSorter(sorter);
        table.setRowSelectionInterval(2, 2);
        sorter.setRowFilter(new RowFilter<DefaultTableModel, Integer>() {
            public boolean include(Entry<? extends DefaultTableModel, ? extends Integer> entry) {
                return entry.getIdentifier() != 0;
            }
        });
        filtered.insertRow(2, new Object[]{"x"});
        if (table.getSelectedRowCount() != 1 || table.getSelectedRow() != 2
                || table.getSelectionModel().getLeadSelectionIndex() != 2)
            throw new AssertionError("selection inherited by inserted row");
    }

    // JDK-8299722
    static void tableComparator() {
        DefaultTableModel model = new DefaultTableModel(1, 1);
        JTable table = new JTable(model);
        TableRowSorter<DefaultTableModel> sorter = new TableRowSorter<>(model);
        table.setRowSorter(sorter);
        sorter.setComparator(0, String.CASE_INSENSITIVE_ORDER);
        model.addTableModelListener(e -> sorter.getComparator(1));
        model.addColumn("second");
        try {
            sorter.getComparator(2);
            throw new AssertionError("invalid column accepted");
        } catch (IndexOutOfBoundsException expected) {
        }
    }

    // JDK-8156844 and JDK-8156778
    static void propertyChanges() {
        JButton button = new JButton();
        button.setAlignmentX(0.5f);
        button.setAlignmentY(0.5f);
        List<String> changes = new ArrayList<>();
        button.addPropertyChangeListener(e -> changes.add(e.getPropertyName() + ":"
                + e.getOldValue() + ":" + e.getNewValue()));
        button.setAlignmentX(-1);
        button.setAlignmentX(0);
        button.setAlignmentY(2);
        button.setAlignmentY(1);
        if (!changes.equals(List.of("alignmentX:0.5:0.0", "alignmentY:0.5:1.0")))
            throw new AssertionError(changes);

        JTabbedPane tabs = new JTabbedPane();
        tabs.addTab("tab", new JPanel());
        Icon icon = new ImageIcon();
        changes.clear();
        tabs.addPropertyChangeListener(e -> {
            if (e.getNewValue() == icon || e.getOldValue() == icon)
                changes.add(e.getPropertyName());
        });
        tabs.setIconAt(0, icon);
        tabs.setIconAt(0, icon);
        tabs.setDisabledIconAt(0, icon);
        tabs.setDisabledIconAt(0, null);
        tabs.setIconAt(0, null);
        if (!changes.equals(List.of("iconAt", "disabledIconAt", "disabledIconAt", "iconAt")))
            throw new AssertionError(changes);
    }

    // JDK-6482679
    static void tabSize() throws Exception {
        JTextArea area = new JTextArea();
        PlainDocument document = new PlainDocument();
        document.putProperty(PlainDocument.tabSizeAttribute, 5);
        area.setDocument(document);
        if (area.getTabSize() != 5) throw new AssertionError("document setting");
        area.setTabSize(3);
        area.read(new StringReader("a\tb"), null);
        if (area.getTabSize() != 3) throw new AssertionError("tab size after read");
        area.setDocument(new PlainDocument());
        if (area.getTabSize() != 3) throw new AssertionError("tab size after replacement");
    }

    // JDK-6471791
    static void listEditor() throws Exception {
        JSpinner spinner = new JSpinner(new SpinnerListModel(new Integer[]{12, 34}));
        JFormattedTextField field = ((JSpinner.ListEditor) spinner.getEditor()).getTextField();
        field.setText("99");
        try {
            spinner.commitEdit();
            throw new AssertionError("unknown item");
        } catch (ParseException expected) {
            if (!spinner.getValue().equals(12)) throw new AssertionError("model changed");
        }
        field.setText("34");
        spinner.commitEdit();
        if (!spinner.getValue().equals(34)) throw new AssertionError("lost item type");
    }

    // JDK-6220071
    static void newRows() {
        DefaultTableModel model = new DefaultTableModel(0, 2);
        model.getDataVector().add(new Vector<>());
        model.newRowsAdded(new TableModelEvent(model));
        if (model.getDataVector().get(0).size() != 2 || model.getValueAt(0, 1) != null)
            throw new AssertionError("row width after all-rows event");
    }

    // JDK-6220090, JDK-6463646, JDK-6583583
    static void modelBoundaries() throws Exception {
        DefaultTableModel model = new DefaultTableModel(1, 2);
        model.getDataVector().get(0).setSize(1);
        int[] events = {0};
        model.addTableModelListener(event -> {
            if (event == null || event.getFirstRow() != 0 || event.getLastRow() != Integer.MAX_VALUE)
                throw new AssertionError("missing all-rows event");
            events[0]++;
        });
        model.newRowsAdded(null);
        if (events[0] != 1 || model.getDataVector().get(0).size() != 2)
            throw new AssertionError("null rows event");

        GapContent content = new GapContent();
        content.insertString(0, "a");
        try {
            content.insertString(content.length(), "b");
            throw new AssertionError("inserted after implied newline");
        } catch (BadLocationException expected) {
            if (!"a\n".equals(content.getString(0, content.length()))) throw new AssertionError();
        }

        checkNumber(Long.MAX_VALUE, -2, RowFilter.ComparisonType.BEFORE);
        checkNumber(1, 1.5, RowFilter.ComparisonType.AFTER);
        checkNumber(9007199254740992d, 9007199254740993L, RowFilter.ComparisonType.AFTER);
        checkNumber(java.math.BigInteger.ONE.shiftLeft(1100), Double.POSITIVE_INFINITY,
                RowFilter.ComparisonType.AFTER);
        checkNumber(java.math.BigDecimal.TEN, 10L, RowFilter.ComparisonType.EQUAL);
    }

    static void checkNumber(Number limit, Number value, RowFilter.ComparisonType type) {
        RowFilter.Entry<Object, Integer> entry = new RowFilter.Entry<>() {
            public Object getModel() { return this; }
            public int getValueCount() { return 1; }
            public Object getValue(int i) { return value; }
            public Integer getIdentifier() { return 0; }
        };
        if (!RowFilter.numberFilter(type, limit).include(entry))
            throw new AssertionError(value + " " + type + " " + limit);
    }

    // JDK-4406437
    static void defaultKit() {
        int[] installs = {0};
        JEditorPane pane = new JEditorPane() {
            protected EditorKit createDefaultEditorKit() {
                return new DefaultEditorKit() {
                    public void install(JEditorPane editor) {
                        installs[0]++;
                        super.install(editor);
                    }
                };
            }
        };
        pane.getEditorKit();
        pane.getEditorKit();
        if (installs[0] != 1) throw new AssertionError("install count " + installs[0]);
    }

    // JDK-6512801
    static void listMarkers() throws Exception {
        StyleSheet.ListPainter painter = new StyleSheet().getListPainter(SimpleAttributeSet.EMPTY);
        var format = StyleSheet.ListPainter.class.getDeclaredMethod("formatAlphaNumerals", int.class);
        format.setAccessible(true);
        int[] numbers = {1, 26, 27, 51, 52, 53, 702, 703};
        String[] markers = {"a", "z", "aa", "ay", "az", "ba", "zz", "aaa"};
        for (int i = 0; i < numbers.length; i++) {
            if (!markers[i].equals(format.invoke(painter, numbers[i])))
                throw new AssertionError("list marker " + numbers[i]);
        }
    }

    // JDK-8360070
    static void lastCharacter() {
        JTextField field = new JTextField("ab");
        AccessibleText text = field.getAccessibleContext().getAccessibleText();
        int part = AccessibleText.CHARACTER;
        if (!"b".equals(text.getBeforeIndex(part, 2))
                || text.getAtIndex(part, 2) != null || text.getAfterIndex(part, 2) != null
                || text.getBeforeIndex(part, 3) != null || text.getBeforeIndex(part, 0) != null)
            throw new AssertionError("text boundaries");
        AccessibleTextSequence seq = ((AccessibleExtendedText) text).getTextSequenceBefore(part, 2);
        if (seq == null || seq.startIndex != 1 || seq.endIndex != 2 || !"b".equals(seq.text))
            throw new AssertionError("sequence");
        field.setText("");
        if (text.getBeforeIndex(part, 0) != null) throw new AssertionError("empty");
        JPasswordField password = new JPasswordField("ab");
        password.setEchoChar('*');
        if (!"*".equals(password.getAccessibleContext().getAccessibleText().getBeforeIndex(part, 2)))
            throw new AssertionError("password");
    }

    // JDK-6427772
    static void menuParent() {
        JMenu menu = new JMenu("menu");
        JMenuItem item = new JMenuItem("item");
        AccessibleContext context = item.getAccessibleContext();
        for (int i = 0; i < 3; i++) {
            menu.add(item);
            if (menu.getAccessibleContext().getAccessibleChild(0) != item
                    || context.getAccessibleParent() != menu) throw new AssertionError("parent");
            if (i == 0) menu.remove(item);
            if (i == 1) menu.remove(0);
            if (i == 2) menu.removeAll();
            if (context.getAccessibleParent() != null) throw new AssertionError("retained menu");
        }
        JMenu other = new JMenu("other");
        menu.add(item);
        other.add(item);
        if (context.getAccessibleParent() != other) throw new AssertionError("reparent");
    }

    // JDK-8229817
    static void labelRelations() {
        JLabel label = new JLabel("label");
        JTextField a = new JTextField(), b = new JTextField();
        label.setLabelFor(a);
        AccessibleContext ac = a.getAccessibleContext(), lc = label.getAccessibleContext();
        String from = AccessibleRelation.LABEL_FOR, to = AccessibleRelation.LABELED_BY;
        if (ac.getAccessibleRelationSet().get(to).getTarget()[0] != label
                || lc.getAccessibleRelationSet().get(from).getTarget()[0] != a)
            throw new AssertionError("label");
        label.setLabelFor(b);
        if (ac.getAccessibleRelationSet().contains(to)
                || lc.getAccessibleRelationSet().get(from).getTarget()[0] != b)
            throw new AssertionError("stale relation");
        AccessibleRelation explicit = new AccessibleRelation(to, b);
        ac.getAccessibleRelationSet().add(explicit);
        label.setLabelFor(a);
        label.setLabelFor(null);
        if (ac.getAccessibleRelationSet().get(to) != explicit
                || lc.getAccessibleRelationSet().contains(from)) throw new AssertionError("explicit");
    }

    public static void main(String[] args) throws Exception {
        SwingUtilities.invokeAndWait(() -> {
            try {
                lastCharacter();
                menuParent();
                labelRelations();
                newRows();
                modelBoundaries();
                defaultKit();
                listMarkers();
                propertyChanges();
                tabSize();
                listEditor();
                tableCoordinates();
                tableEditing();
                tableSelection();
                tableComparator();
                clipboard();
                defaults();
                navigation();
                listeners();
            } catch (Exception e) {
                throw new RuntimeException(e);
            }
        });
        System.out.println("PASS Swing regressions");
    }
}
