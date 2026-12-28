import java.awt.Point;
import java.awt.event.MouseEvent;
import java.awt.Graphics2D;
import java.awt.RenderingHints;
import java.awt.image.BufferedImage;
import java.awt.Rectangle;
import java.awt.datatransfer.Clipboard;
import java.awt.datatransfer.DataFlavor;
import java.io.File;
import java.io.StringReader;
import java.nio.file.Files;
import javax.swing.filechooser.FileSystemView;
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
import javax.swing.tree.DefaultMutableTreeNode;
import javax.swing.tree.DefaultTreeModel;
import javax.swing.tree.TreePath;
import javax.swing.text.html.HTML;
import javax.swing.text.html.HTMLDocument;
import javax.swing.text.html.StyleSheet;

public class OptionalSwingRegressions {
    // JDK-8328977
    static void cancelPage() throws Exception {
        var started = new java.util.concurrent.CountDownLatch(1);
        var release = new java.util.concurrent.CountDownLatch(1);
        var first = java.net.URI.create("file:/slow").toURL();
        var next = java.net.URI.create("file:/next").toURL();
        JEditorPane pane = new JEditorPane() {
            protected java.io.InputStream getStream(java.net.URL url) throws java.io.IOException {
                if (url.equals(first)) {
                    started.countDown();
                    try {
                        release.await();
                    } catch (InterruptedException cancelled) {
                        // A stream can still return normally after cancellation.
                    }
                }
                return new java.io.ByteArrayInputStream(url.getPath().getBytes(java.nio.charset.StandardCharsets.UTF_8));
            }
        };
        pane.setEditorKit(new DefaultEditorKit());
        var document = (AbstractDocument)pane.getDocument();
        document.setAsynchronousLoadPriority(4);
        pane.setPage(first);
        try {
            if (!started.await(5, java.util.concurrent.TimeUnit.SECONDS))
                throw new AssertionError("page loader did not start");
            var field = JEditorPane.class.getDeclaredField("pageLoader");
            field.setAccessible(true);
            var worker = (SwingWorker<?, ?>)field.get(pane);
            document.setAsynchronousLoadPriority(-1);
            pane.setPage(next);
            if (!worker.isCancelled() || !next.equals(pane.getPage()) || !"/next".equals(pane.getText()))
                throw new AssertionError("page cancellation " + worker.isCancelled() + " " + pane.getPage());
        } finally {
            release.countDown();
        }
    }

    // JDK-6586009 and JDK-6665817
    static void removedDraggedColumn(boolean rebuild) throws Exception {
        LookAndFeel original = UIManager.getLookAndFeel();
        try {
            UIManager.setLookAndFeel(new javax.swing.plaf.nimbus.NimbusLookAndFeel());
            JTable table = new JTable(2, 2);
            new JScrollPane(table);
            table.setSize(150, 40);
            var column = table.getColumnModel().getColumn(1);
            table.getTableHeader().setDraggedColumn(column);
            if (rebuild) ((DefaultTableModel)table.getModel()).fireTableStructureChanged();
            else table.removeColumn(column);
            var g = new BufferedImage(150, 40, BufferedImage.TYPE_INT_RGB).createGraphics();
            try {
                table.paint(g);
            } finally {
                g.dispose();
            }
        } finally {
            UIManager.setLookAndFeel(original);
        }
    }

    // JDK-6435962
    static void documentLocks() throws Exception {
        class Styled extends DefaultStyledDocument {
            boolean ownsLock() { return getCurrentWriter() == Thread.currentThread(); }
        }
        Styled doc = new Styled();
        doc.addDocumentListener(new javax.swing.event.DocumentListener() {
            public void insertUpdate(javax.swing.event.DocumentEvent event) {
                try {
                    doc.setCharacterAttributes(0, 1, SimpleAttributeSet.EMPTY, false);
                    throw new AssertionError("mutation accepted");
                } catch (IllegalStateException expected) {
                    if (!doc.ownsLock()) throw new AssertionError("lost outer lock");
                }
            }
            public void removeUpdate(javax.swing.event.DocumentEvent event) {}
            public void changedUpdate(javax.swing.event.DocumentEvent event) {}
        });
        doc.insertString(0, "x", null);
        if (doc.ownsLock()) throw new AssertionError("leaked lock");
    }

    // JDK-4891518
    static void rowHeights() throws Exception {
        JTable table = new JTable(3, 1);
        table.setRowHeight(21);
        table.setRowHeight(1, 43);
        var bytes = new java.io.ByteArrayOutputStream();
        try (var out = new java.io.ObjectOutputStream(bytes)) {
            out.writeObject(table);
        }
        try (var in = new java.io.ObjectInputStream(new java.io.ByteArrayInputStream(bytes.toByteArray()))) {
            JTable copy = (JTable)in.readObject();
            if (copy.getRowHeight(0) != 21 || copy.getRowHeight(1) != 43
                    || copy.getCellRect(2, 0, true).y != 64) throw new AssertionError("row heights");
            copy.setRowHeight(1, 28);
            if (copy.getCellRect(2, 0, true).y != 49) throw new AssertionError("resize");
        }
    }

    // JDK-4725009
    static void columnMoveEvents() {
        JTable table = new JTable(1, 5);
        var columns = table.getColumnModel();
        var selection = columns.getSelectionModel();
        var last = columns.getColumn(4);
        selection.setSelectionInterval(4, 4);
        List<Integer> changes = new ArrayList<>();
        selection.addListSelectionListener(event -> {
            columns.getColumn(event.getLastIndex());
            changes.add(event.getLastIndex());
        });
        columns.moveColumn(4, 1);
        if (changes.isEmpty() || columns.getColumn(1) != last || !selection.isSelectedIndex(1))
            throw new AssertionError("moved column selection");
    }

    // JDK-6754151
    private static final Action customEnter = new AbstractAction(JTextField.notifyAction) {
        public void actionPerformed(java.awt.event.ActionEvent event) {}
    };

    private static class CustomField extends JFormattedTextField {
        public Action[] getActions() {
            return TextAction.augmentList(super.getActions(), new Action[] {customEnter});
        }
    }

    static void fieldActions() {
        for (boolean custom : new boolean[] {true, false, true}) {
            JTextField field = custom ? new CustomField() : new JFormattedTextField();
            Action enter = field.getActionMap().get(JTextField.notifyAction);
            if (enter == null || (enter == customEnter) != custom)
                throw new AssertionError("shared Enter action " + custom);
        }
    }

    // JDK-6386677
    static void unrelatedMove() {
        JTable table = new JTable(1, 5);
        table.setColumnSelectionAllowed(true);
        table.setColumnSelectionInterval(4, 4);
        var selection = table.getColumnModel().getSelectionModel();
        selection.addListSelectionListener(e -> { throw new AssertionError("unchanged selection"); });
        table.moveColumn(0, 1);
        table.moveColumn(1, 0);
        if (selection.getLeadSelectionIndex() != 4 || selection.getAnchorSelectionIndex() != 4
                || table.getSelectedColumn() != 4) throw new AssertionError("selection moved");
    }

    // JDK-6290972
    static void headerCursor() {
        var header = new JTable(1, 2).getTableHeader();
        JPanel parent = new JPanel();
        parent.add(header);
        header.setSize(150, 24);
        parent.setCursor(java.awt.Cursor.getPredefinedCursor(java.awt.Cursor.CROSSHAIR_CURSOR));
        header.dispatchEvent(new MouseEvent(header, MouseEvent.MOUSE_MOVED, 1, 0, 74, 8, 0, false));
        if (header.getCursor().getType() != java.awt.Cursor.E_RESIZE_CURSOR)
            throw new AssertionError("resize cursor");
        parent.setCursor(java.awt.Cursor.getDefaultCursor());
        header.dispatchEvent(new MouseEvent(header, MouseEvent.MOUSE_MOVED, 2, 0, 35, 8, 0, false));
        if (header.isCursorSet() || header.getCursor() != parent.getCursor())
            throw new AssertionError("stale inherited cursor");
    }

    // JDK-6660836
    static void treeEditorOrientation() {
        JTree tree = new JTree();
        var editor = new javax.swing.tree.DefaultTreeCellEditor(tree,
                new javax.swing.tree.DefaultTreeCellRenderer());
        for (boolean rtl : new boolean[] {true, false}) {
            tree.setComponentOrientation(rtl ? java.awt.ComponentOrientation.RIGHT_TO_LEFT
                                             : java.awt.ComponentOrientation.LEFT_TO_RIGHT);
            var box = (java.awt.Container) editor.getTreeCellEditorComponent(tree,
                    tree.getModel().getRoot(), true, true, false, 0);
            box.setSize(200, 24);
            box.doLayout();
            if ((box.getComponent(0).getX() == 0) != rtl)
                throw new AssertionError("editor icon " + rtl);
            editor.cancelCellEditing();
        }
    }

    // JDK-6298089
    static void fastColumnDrag(boolean rtl) {
        JTable table = new JTable(2, 5);
        if (rtl) table.applyComponentOrientation(java.awt.ComponentOrientation.RIGHT_TO_LEFT);
        var header = table.getTableHeader();
        header.setSize(375, 24);
        table.setSize(375, 48);
        header.setComponentOrientation(table.getComponentOrientation());
        var columns = table.getColumnModel();
        var first = columns.getColumn(0);
        int x = rtl ? 340 : 35;
        int end = rtl ? 40 : 335;
        header.dispatchEvent(new MouseEvent(header, MouseEvent.MOUSE_PRESSED, 1,
                MouseEvent.BUTTON1_DOWN_MASK, x, 12, 1, false, MouseEvent.BUTTON1));
        header.dispatchEvent(new MouseEvent(header, MouseEvent.MOUSE_DRAGGED, 2,
                MouseEvent.BUTTON1_DOWN_MASK, end, 12, 0, false));
        if (columns.getColumn(4) != first || header.getDraggedDistance() != 0)
            throw new AssertionError("fast drag " + rtl + " " + header.getDraggedDistance());
        table.removeColumn(first);
        header.dispatchEvent(new MouseEvent(header, MouseEvent.MOUSE_DRAGGED, 3,
                MouseEvent.BUTTON1_DOWN_MASK, x, 12, 0, false));
        if (header.getDraggedColumn() != null) throw new AssertionError("stale drag");
    }

    // JDK-6893623
    static void lazyDefaults() {
        UIDefaults values = new UIDefaults();
        for (int i = 0; i < 5; i++)
            values.put(i, (UIDefaults.LazyValue)table -> null);
        var keys = values.keySet();
        int count = 0;
        for (Object key : keys) {
            values.get(key);
            count++;
        }
        if (count != 5 || !keys.isEmpty()) throw new AssertionError("lazy defaults");
        values.put("new", "value");
        var it = keys.iterator();
        if (!"new".equals(it.next())) throw new AssertionError("detached keys");
        it.remove();
        if (!values.isEmpty()) throw new AssertionError("iterator removal");
    }

    // JDK-6616210
    static void parentEntry() {
        File root = File.listRoots()[0];
        JFileChooser chooser = new JFileChooser(root);
        var model = ((javax.swing.plaf.basic.BasicFileChooserUI) chooser.getUI()).getModel();
        if (model.getDirectories().stream().anyMatch(f -> f.getName().equals("..")))
            throw new AssertionError("parent of root");
        chooser = new JFileChooser(new File(".").getAbsoluteFile());
        model = ((javax.swing.plaf.basic.BasicFileChooserUI) chooser.getUI()).getModel();
        if (!chooser.getFileSystemView().isRoot(chooser.getCurrentDirectory())
                && model.getDirectories().stream().noneMatch(f -> f.getName().equals("..")))
            throw new AssertionError("missing parent");
    }

    // JDK-7110156 and JDK-4893572
    static void chooserSelection() throws Exception {
        File dir = Files.createTempDirectory("reselect").toFile();
        try {
            JFileChooser chooser = new JFileChooser(dir.getParentFile());
            var ui = (javax.swing.plaf.basic.BasicFileChooserUI)chooser.getUI();
            chooser.setFileSelectionMode(JFileChooser.DIRECTORIES_ONLY);
            chooser.setSelectedFile(dir);
            chooser.setCurrentDirectory(dir);
            chooser.setSelectedFile(dir);
            File shown = new File(ui.getFileName());
            if (!shown.isAbsolute()) shown = new File(chooser.getCurrentDirectory(), ui.getFileName());
            if (!dir.equals(shown)) throw new AssertionError("reselected " + shown);
            ui.getApproveSelectionAction().actionPerformed(null);
            if (!dir.equals(chooser.getSelectedFile())) throw new AssertionError("approved parent");

            chooser.setFileSelectionMode(JFileChooser.FILES_ONLY);
            File child = new File(dir, "old.txt");
            chooser.setSelectedFile(child);
            chooser.setSelectedFile(null);
            if (!ui.getFileName().isEmpty()) throw new AssertionError("stale file " + ui.getFileName());
            chooser.setSelectedFile(child);
            ui.setFileName("new.txt");
            chooser.setSelectedFile(null);
            if (!"new.txt".equals(ui.getFileName())) throw new AssertionError("lost typed name");
        } finally {
            Files.delete(dir.toPath());
        }
    }

    // JDK-6519105
    static void submitURLs(List<String> results) throws Exception {
        var base = java.net.URI.create("https://example.invalid/form?old=value").toURL();
        for (String attributes : new String[]{"", "action='next?q=old#part'",
                "method='post' action='next?q=old#part'"}) {
            var kit = new javax.swing.text.html.HTMLEditorKit();
            kit.setAutoFormSubmission(false);
            JEditorPane pane = new JEditorPane();
            pane.setEditorKit(kit);
            pane.setText("<html><body><form " + attributes
                    + "><input id='submit' type='submit'></form></body></html>");
            HTMLDocument doc = (HTMLDocument)pane.getDocument();
            doc.setBase(base);
            pane.addHyperlinkListener(event -> results.add(event.getURL().toExternalForm()));
            class Submit extends javax.swing.text.html.FormView {
                Submit() { super(doc.getElement("submit")); }
                public java.awt.Container getContainer() { return pane; }
                void send() { submitData("new=A%26B"); }
            }
            new Submit().send();
        }
    }

    static void checkURLs(List<String> results) {
        if (!results.equals(List.of("https://example.invalid/form?new=A%26B",
                "https://example.invalid/next?new=A%26B#part",
                "https://example.invalid/next?q=old#part")))
            throw new AssertionError("form URLs " + results);
    }

    // JDK-6618068
    static void htmlSizeUnits() {
        for (String tag : new String[]{"font", "div"}) {
            JEditorPane pane = new JEditorPane("text/html", "<html><body><" + tag
                    + " style='font-size:11px'>sample</" + tag + "></body></html>");
            String text = pane.getText();
            if (text.contains("size=\"11px\"") || !text.contains("11px"))
                throw new AssertionError(text);
        }
    }

    // JDK-4626900
    static void strikeRTF() throws Exception {
        var kit = new javax.swing.text.rtf.RTFEditorKit();
        var source = new DefaultStyledDocument();
        var style = new SimpleAttributeSet();
        StyleConstants.setStrikeThrough(style, true);
        source.insertString(0, "A", style);
        source.insertString(1, "B", SimpleAttributeSet.EMPTY);
        var bytes = new java.io.ByteArrayOutputStream();
        kit.write(bytes, source, 0, source.getLength());
        var doc = new DefaultStyledDocument();
        kit.read(new java.io.ByteArrayInputStream(bytes.toByteArray()), doc, 0);
        if (!StyleConstants.isStrikeThrough(doc.getCharacterElement(0).getAttributes())
                || StyleConstants.isStrikeThrough(doc.getCharacterElement(1).getAttributes()))
            throw new AssertionError("RTF strike");
    }

    // JDK-8342302
    static void cancelPress() {
        JButton button = new JButton();
        int[] actions = {0};
        button.addActionListener(e -> actions[0]++);
        button.getModel().setArmed(true);
        button.getModel().setPressed(true);
        var loss = new java.awt.event.FocusEvent(button, java.awt.event.FocusEvent.FOCUS_LOST);
        for (var listener : button.getFocusListeners()) listener.focusLost(loss);
        if (actions[0] != 0 || button.getModel().isArmed() || button.getModel().isPressed())
            throw new AssertionError("action on focus loss");
        button.doClick(0);
        if (actions[0] != 1) throw new AssertionError("normal click");
    }

    // JDK-6724188
    static void decodedHTML() throws Exception {
        JEditorPane pane = new JEditorPane();
        pane.setContentType("text/html");
        var doc = pane.getDocument();
        doc.putProperty("IgnoreCharsetDirective", Boolean.FALSE);
        pane.setText("<html><head><meta http-equiv='Content-Type' "
                + "content='text/html; charset=iso-8859-1'></head><body>日本語</body></html>");
        if (!doc.getText(0, doc.getLength()).contains("日本語")
                || doc.getProperty("IgnoreCharsetDirective") != Boolean.FALSE)
            throw new AssertionError("charset directive in decoded HTML");
    }

    // JDK-6626034
    static void groupedSelectors() {
        StyleSheet sheet = new StyleSheet();
        sheet.addRule("H1,H2, H3,SPAN.Blue { color: blue }");
        for (String selector : new String[]{"h1", "h2", "h3", "span.Blue"}) {
            if (!java.awt.Color.BLUE.equals(sheet.getForeground(sheet.getRule(selector))))
                throw new AssertionError("grouped selector " + selector);
        }
        if (java.awt.Color.BLUE.equals(sheet.getForeground(sheet.getRule("span.blue"))))
            throw new AssertionError("class case");
    }

    // JDK-6745693
    static void htmlFontSize() {
        JEditorPane pane = new JEditorPane("text/html",
                "<html><body><span style='font-size:10pt'>small</span>"
                + "<font size='4'>large</font></body></html>");
        String text = pane.getText();
        if (text.contains("size=\"10pt\"") || !text.contains("10pt") || !text.contains("size=\"4\""))
            throw new AssertionError(text);
    }

    // JDK-6371670
    static void filteredRead() throws Exception {
        for (String replacement : new String[]{"", "  "}) {
            PlainDocument doc = new PlainDocument();
            doc.insertString(0, "AB", null);
            doc.setDocumentFilter(new DocumentFilter() {
                public void insertString(FilterBypass fb, int offset, String text, AttributeSet attr)
                        throws BadLocationException {
                    fb.insertString(offset, text.replace("\t", replacement), attr);
                }
            });
            String body = "x".repeat(4094);
            new DefaultEditorKit().read(new StringReader("\t" + body + "\r\nY\t\r\nZ"), doc, 1);
            String expected = "A" + replacement + body + "\nY" + replacement + "\nZB";
            if (!expected.equals(doc.getText(0, doc.getLength())))
                throw new AssertionError("filtered insertion");
        }
    }

    // JDK-6463898
    static void internalFrameManager() {
        class Manager extends java.awt.DefaultKeyboardFocusManager {
            void focus(java.awt.Component target) {
                firePropertyChange("permanentFocusOwner", null, target);
            }
        }
        var saved = java.awt.KeyboardFocusManager.getCurrentKeyboardFocusManager();
        JInternalFrame frame = new JInternalFrame();
        JButton a = new JButton();
        JButton b = new JButton();
        frame.add(a, "North");
        frame.add(b, "South");
        try {
            for (JButton target : new JButton[] {b, a}) {
                Manager next = new Manager();
                java.awt.KeyboardFocusManager.setCurrentKeyboardFocusManager(next);
                next.focus(target);
                if (frame.getMostRecentFocusOwner() != target)
                    throw new AssertionError("internal frame lost focus history");
            }
        } finally {
            java.awt.KeyboardFocusManager.setCurrentKeyboardFocusManager(saved);
        }
    }

    private static <T> void collectControls(java.awt.Container parent, Class<T> type, List<T> found) {
        for (var child : parent.getComponents()) {
            if (type.isInstance(child)) found.add(type.cast(child));
            if (child instanceof java.awt.Container nested) collectControls(nested, type, found);
        }
    }

    // JDK-6180929
    static void virtualFolders() throws Exception {
        File root = new File(".").getCanonicalFile();
        File folder = new File(System.getProperty("java.home")).getCanonicalFile();
        FileSystemView virtual = new FileSystemView() {
            public File createNewFolder(File parent) { throw new UnsupportedOperationException(); }
            public File[] getRoots() { return new File[] {root}; }
            public File getDefaultDirectory() { return root; }
            public File getParentDirectory(File file) { return folder.equals(file) ? root : null; }
            public File[] getFiles(File dir, boolean hidden) { return new File[0]; }
        };
        JFileChooser chooser = new JFileChooser(root, virtual);
        chooser.setCurrentDirectory(folder);
        List<JComboBox> boxes = new ArrayList<>();
        collectControls(chooser, JComboBox.class, boxes);
        for (var box : boxes) {
            if (box.getItemCount() == 2 && root.equals(box.getItemAt(0))
                    && folder.equals(box.getItemAt(1)) && folder.equals(box.getSelectedItem())) return;
        }
        throw new AssertionError("missing virtual folder " + UIManager.getLookAndFeel());
    }

    // JDK-6369090
    static void folderScroll() {
        JFileChooser chooser = new JFileChooser();
        List<JList> lists = new ArrayList<>();
        collectControls(chooser, JList.class, lists);
        if (lists.size() < 2) throw new AssertionError("missing lists");
        for (var list : lists) {
            var viewport = (JViewport)list.getParent();
            viewport.setExtentSize(new java.awt.Dimension(100, 100));
            viewport.setViewSize(new java.awt.Dimension(100, 500));
            viewport.setViewPosition(new Point(0, 300));
        }
        chooser.setCurrentDirectory(new File(System.getProperty("java.home")));
        for (var list : lists) {
            if (((JViewport)list.getParent()).getViewPosition().y != 0)
                throw new AssertionError("old directory scroll offset");
        }
    }

    // JDK-6573293
    static void directoryTooltip() throws Exception {
        LookAndFeel original = UIManager.getLookAndFeel();
        try {
            for (String laf : new String[]{"javax.swing.plaf.metal.MetalLookAndFeel",
                    "javax.swing.plaf.nimbus.NimbusLookAndFeel",
                    "com.sun.java.swing.plaf.motif.MotifLookAndFeel"}) {
                UIManager.setLookAndFeel(laf);
                if (laf.contains("motif")) folderScroll();
                else virtualFolders();
                chooserSelection();
                JFileChooser chooser = new JFileChooser();
                JButton approve = chooser.getUI().getDefaultButton(chooser);
                String fileTip = approve.getToolTipText();
                chooser.setFileSelectionMode(JFileChooser.DIRECTORIES_ONLY);
                String folderTip = UIManager.getString("FileChooser.directoryOpenButtonToolTipText");
                if (folderTip == null || !folderTip.equals(approve.getToolTipText()))
                    throw new AssertionError(laf + " directory tooltip " + approve.getToolTipText());
                chooser.setFileSelectionMode(JFileChooser.FILES_ONLY);
                if (!fileTip.equals(approve.getToolTipText())) throw new AssertionError(laf);
                chooser.setApproveButtonToolTipText("custom");
                chooser.setFileSelectionMode(JFileChooser.DIRECTORIES_ONLY);
                if (!"custom".equals(approve.getToolTipText())) throw new AssertionError(laf);
            }
        } finally {
            UIManager.setLookAndFeel(original);
        }
    }

    // JDK-6522565
    static void largeList() {
        JList<String> list = new JList<>(new AbstractListModel<>() {
            public int getSize() { return 128_000_000; }
            public String getElementAt(int i) { return "Index " + i; }
        });
        list.setFixedCellHeight(20);
        list.setFixedCellWidth(100);
        JScrollPane pane = new JScrollPane(list);
        pane.setSize(300, 300);
        pane.doLayout();
        if (!pane.getVerticalScrollBar().isVisible()
                || list.getPreferredSize().height != Integer.MAX_VALUE
                || list.getCellBounds(127_999_999, 127_999_999).y < 0)
            throw new AssertionError("vertical list " + list.getPreferredSize());
        list.setLayoutOrientation(JList.VERTICAL_WRAP);
        list.setVisibleRowCount(2);
        if (list.getPreferredSize().width != Integer.MAX_VALUE
                || list.getCellBounds(127_999_999, 127_999_999).x < 0)
            throw new AssertionError("wrapped list " + list.getPreferredSize());
    }

    // JDK-8224098
    static void listColors() throws Exception {
        LookAndFeel original = UIManager.getLookAndFeel();
        try {
            UIManager.setLookAndFeel(new javax.swing.plaf.nimbus.NimbusLookAndFeel());
            JList<String> list = new JList<>(new String[]{"first", "second"});
            list.setFixedCellHeight(22);
            list.setSize(160, 44);
            list.setSelectedIndex(0);
            for (int i = 0; i < 3; i++) {
                if (i == 1) list.setCellRenderer(new DefaultListCellRenderer());
                if (i == 2) list.setSelectionBackground(java.awt.Color.MAGENTA);
                BufferedImage image = new BufferedImage(160, 44, BufferedImage.TYPE_INT_RGB);
                Graphics2D g = image.createGraphics();
                list.paint(g);
                g.dispose();
                if (image.getRGB(140, 11) != list.getSelectionBackground().getRGB()
                        || image.getRGB(140, 33) != list.getBackground().getRGB())
                    throw new AssertionError("list colors " + i);
            }
        } finally {
            UIManager.setLookAndFeel(original);
        }
    }

    // JDK-7168287
    static void synthClasses() throws Exception {
        UIDefaults defaults = new javax.swing.plaf.nimbus.NimbusLookAndFeel().getDefaults();
        Class<?> combo = defaults.getUIClass("ComboBoxUI");
        if (combo != javax.swing.plaf.synth.SynthComboBoxUI.class)
            throw new AssertionError("ComboBoxUI " + combo);
        for (Object key : defaults.keySet().toArray()) {
            if (key instanceof String id && id.endsWith("UI") && !id.contains(".")) {
                Class<?> type = defaults.getUIClass(id);
                if (type == null || !javax.swing.plaf.ComponentUI.class.isAssignableFrom(type))
                    throw new AssertionError(id + " " + type);
                type.getMethod("createUI", JComponent.class);
            }
        }
        defaults.put("InvalidUI", String.class.getName());
        if (defaults.getUIClass("InvalidUI") != null)
            throw new AssertionError("invalid UI type");
    }

    // JDK-6733142
    static void toolbarSizes() throws Exception {
        LookAndFeel original = UIManager.getLookAndFeel();
        try {
            UIManager.setLookAndFeel(new javax.swing.plaf.nimbus.NimbusLookAndFeel());
            for (int orientation : new int[]{JToolBar.HORIZONTAL, JToolBar.VERTICAL}) {
                JToolBar bar = new JToolBar(orientation);
                bar.setFloatable(false);
                bar.setComponentOrientation(java.awt.ComponentOrientation.RIGHT_TO_LEFT);
                JPanel fixed = new JPanel(), flex = new JPanel();
                fixed.setPreferredSize(new java.awt.Dimension(20, 20));
                fixed.setMinimumSize(new java.awt.Dimension(20, 20));
                flex.setPreferredSize(new java.awt.Dimension(100, 100));
                flex.setMinimumSize(new java.awt.Dimension(30, 30));
                bar.add(fixed);
                bar.add(Box.createGlue());
                bar.add(flex);
                var insets = bar.getInsets();
                for (int space : new int[]{80, 40, 140}) {
                    bar.setSize(space + insets.left + insets.right, space + insets.top + insets.bottom);
                    bar.doLayout();
                    boolean horizontal = orientation == JToolBar.HORIZONTAL;
                    int size = horizontal ? flex.getWidth() : flex.getHeight();
                    int glue = horizontal ? bar.getComponent(1).getWidth() : bar.getComponent(1).getHeight();
                    if (size != Math.max(30, Math.min(100, space - 20)) || glue != Math.max(0, space - 120))
                        throw new AssertionError("toolbar " + orientation + " " + space + " " + size + " " + glue);
                }
            }
        } finally {
            UIManager.setLookAndFeel(original);
        }
    }

    // JDK-8156776
    static void rendererProperties() throws Exception {
        for (JLabel label : new JLabel[]{new JLabel(), new javax.swing.plaf.basic.BasicComboBoxRenderer(),
                new DefaultListCellRenderer(), new javax.swing.table.DefaultTableCellRenderer(),
                new javax.swing.tree.DefaultTreeCellRenderer()}) {
            int[] calls = {0};
            label.addPropertyChangeListener("icon", e -> calls[0]++);
            label.setIcon(new ImageIcon());
            var property = label.getClass().getMethod("setIcon", Icon.class)
                    .getAnnotation(java.beans.BeanProperty.class);
            if (property == null || calls[0] != (property.bound() ? 1 : 0))
                throw new AssertionError("icon notification " + label.getClass());
        }
    }

    // JDK-8001423 and JDK-8167270
    static void textAttributes() {
        StyleContext sc = new StyleContext();
        var named = sc.new SmallAttributeSet(sc.new NamedStyle(StyleContext.DEFAULT_STYLE, null));
        var inherited = sc.new SmallAttributeSet(sc.new NamedStyle(null, sc.getStyle(StyleContext.DEFAULT_STYLE)));
        var copy = sc.new SmallAttributeSet(named);
        SimpleAttributeSet simple = new SimpleAttributeSet(named);
        boolean symmetric = !named.equals(inherited) && !inherited.equals(named)
                && !simple.equals(inherited) && !inherited.equals(simple);
        boolean equal = named.equals(copy) && named.isEqual(copy) && named.equals(simple)
                && simple.equals(named) && named.hashCode() == simple.hashCode();
        class DocumentWithHooks extends DefaultStyledDocument {
            Element paragraph, leaf;
            protected Element createBranchElement(Element parent, AttributeSet a) {
                return paragraph = super.createBranchElement(parent, a);
            }
            protected Element createLeafElement(Element parent, AttributeSet a, int start, int end) {
                return leaf = super.createLeafElement(parent, a, start, end);
            }
        }
        DocumentWithHooks doc = new DocumentWithHooks();
        boolean hooks = doc.getParagraphElement(0) == doc.paragraph && doc.getCharacterElement(0) == doc.leaf;
        if (!symmetric || !equal || !hooks)
            throw new AssertionError("attributes " + symmetric + " " + equal + " " + hooks);
    }

    // JDK-6212300 and JDK-6324007
    static void stylesheetImages() throws Exception {
        var dir = Files.createTempDirectory("css-images");
        var file = dir.resolve("tile.png");
        var css = dir.resolve("theme.css");
        try {
            javax.imageio.ImageIO.write(new BufferedImage(3, 2, BufferedImage.TYPE_INT_RGB),
                    "png", file.toFile());
            Files.writeString(css, "p {background-image: url(tile.png)} div {background: url(tile.png) no-repeat}");
            StyleSheet sheet = new StyleSheet();
            sheet.setBase(dir.resolve("pages/index.html").toUri().toURL());
            sheet.importStyleSheet(css.toUri().toURL());
            var get = StyleSheet.class.getDeclaredMethod("getBackgroundImage", AttributeSet.class);
            get.setAccessible(true);
            for (String tag : List.of("p", "div")) {
                ImageIcon icon = (ImageIcon) get.invoke(sheet, sheet.getRule(tag));
                if (icon == null || icon.getIconWidth() != 3 || icon.getIconHeight() != 2)
                    throw new AssertionError("background image for " + tag);
            }
        } finally {
            Files.deleteIfExists(css);
            Files.deleteIfExists(file);
            Files.deleteIfExists(dir);
        }
    }

    // JDK-6461998, JDK-6483866 and JDK-6621837
    static void htmlRuleNames() {
        JEditorPane pane = new JEditorPane("text/html",
                "<div id='box' class='BLUE' title='A&amp;B&quot;&lt;&gt;'>item</div>"
                + "<select><option value='A B&amp;C'>first</select>");
        HTMLDocument doc = (HTMLDocument) pane.getDocument();
        HTML.Tag div = HTML.Tag.DIV;
        StyleSheet sheet = doc.getStyleSheet();
        StyleSheet linked = new StyleSheet();
        linked.addRule(".BLUE { color: #0000ff }");
        linked.addRule("DIV#box { font-weight: bold }");
        sheet.addStyleSheet(linked);
        Style rule = sheet.getRule(div, doc.getElement("box"));
        boolean colored = java.awt.Color.BLUE.equals(sheet.getForeground(rule));
        boolean bold = sheet.getFont(rule).isBold();
        sheet.addRule("DIV.BLUE { color: #ff0000 }");
        boolean updated = java.awt.Color.RED.equals(sheet.getForeground(rule));
        StyleSheet cases = new StyleSheet();
        cases.addRule("SPAN.BLUE { color: #0000ff }");
        boolean upper = java.awt.Color.BLUE.equals(cases.getForeground(cases.getRule("span.BLUE")));
        boolean lower = java.awt.Color.BLUE.equals(cases.getForeground(cases.getRule("span.blue")));
        String html = pane.getText();
        boolean quoted = html.contains("title=\"A&amp;B&quot;&lt;&gt;\"")
                && html.contains("value=\"A B&amp;C\"");
        if (!colored || !bold || !updated || !upper || lower || !quoted)
            throw new AssertionError("CSS " + colored + " " + bold + " " + updated
                    + " " + upper + " " + lower + " " + html);
    }

    // JDK-6456850 and JDK-7124398
    static void insetChanges() {
        JEditorPane editor = new JEditorPane("text/html", "abc");
        editor.setBorder(BorderFactory.createEmptyBorder(20, 20, 20, 20));
        editor.setSize(210, 130);
        Position.Bias[] bias = new Position.Bias[1];
        int offset = editor.getUI().viewToModel2D(editor, new Point(26, 10), bias);
        if (offset != 1 || bias[0] != Position.Bias.Forward)
            throw new AssertionError("top inset " + offset + " " + bias[0]);

        JComboBox<String> box = new JComboBox<>(new String[]{"item"});
        box.setEditable(true);
        int height = box.getPreferredSize().height - box.getInsets().top - box.getInsets().bottom;
        box.setBorder(BorderFactory.createTitledBorder("Title"));
        if (box.getPreferredSize().height != height + box.getInsets().top + box.getInsets().bottom)
            throw new AssertionError("combo border");
        box.setBorder(null);
        if (box.getPreferredSize().height != height) throw new AssertionError("removed border");
    }

    // JDK-6815439 and JDK-4765336
    static void tabAndFrameRemoval() throws Exception {
        class Tabs extends javax.swing.plaf.basic.BasicTabbedPaneUI {
            boolean html(int index) { return getTextViewForTab(index) != null; }
        }
        JTabbedPane pane = new JTabbedPane();
        Tabs ui = new Tabs();
        pane.setUI(ui);
        pane.addTab("empty", null);
        pane.addTab("<html>title</html>", new JPanel());
        pane.addTab("plain", new JPanel());
        pane.removeTabAt(0);
        boolean aligned = ui.html(0) && !ui.html(1);
        pane.removeTabAt(0);
        boolean plain = !ui.html(0);
        JDesktopPane desktop = new JDesktopPane();
        JInternalFrame frame = new JInternalFrame();
        JInternalFrame other = new JInternalFrame();
        desktop.add(frame);
        desktop.add(other);
        desktop.setSelectedFrame(frame);
        desktop.remove(other);
        if (desktop.getSelectedFrame() != frame) throw new AssertionError("unrelated removal");
        // JDK-6262706. Ctrl+F8 must respect the selected frame's resizable flag.
        Action resize = desktop.getActionMap().get("resize");
        if (resize.accept(desktop)) throw new AssertionError("fixed frame");
        frame.setResizable(true);
        if (!resize.accept(desktop)) throw new AssertionError("resizable frame");
        desktop.remove(frame);
        boolean cleared = desktop.getSelectedFrame() == null;
        desktop.add(frame);
        desktop.setSelectedFrame(frame);
        desktop.removeAll();
        if (!aligned || !plain || !cleared || desktop.getSelectedFrame() != null)
            throw new AssertionError("stale tab or frame");
        desktop.add(frame);
        desktop.setSelectedFrame(frame);
        frame.setIconifiable(true);
        frame.setIcon(true);
        if (desktop.getSelectedFrame() != frame || frame.getDesktopPane() != desktop)
            throw new AssertionError("iconified");
        desktop.remove(frame.getDesktopIcon());
        if (desktop.getSelectedFrame() != null) throw new AssertionError("removed icon");
    }

    // JDK-6890942, JDK-6886901 and JDK-6251014
    static void comboEvents() {
        JComboBox<String> box = new JComboBox<>(new String[]{"a"});
        List<String> enabled = new ArrayList<>();
        box.addPropertyChangeListener("enabled", e -> enabled.add(e.getOldValue() + "/" + e.getNewValue()));
        box.setEnabled(true);
        box.setEnabled(false);
        box.setEnabled(false);
        box.setEnabled(true);
        List<String> items = new ArrayList<>();
        box.addItemListener(e -> items.add(e.getItem() + "/" + e.getStateChange()));
        box.setModel(new DefaultComboBoxModel<>(new String[]{"b"}));
        box.setModel(new DefaultComboBoxModel<>(new String[]{new String("b")}));
        box.setModel(new DefaultComboBoxModel<>());
        box.setModel(new DefaultComboBoxModel<>(new String[]{"c"}));
        box.setEditor(new javax.swing.plaf.basic.BasicComboBoxEditor() {
            public Object getItem() { return null; }
        });
        box.setEditable(true);
        java.awt.Component field = box.getEditor().getEditorComponent();
        for (boolean temporary : new boolean[]{true, false}) {
            java.awt.event.FocusEvent lost = new java.awt.event.FocusEvent(field,
                    java.awt.event.FocusEvent.FOCUS_LOST, temporary);
            for (var listener : field.getFocusListeners()) listener.focusLost(lost);
            if (temporary && box.getSelectedItem() == null) throw new AssertionError("temporary");
        }
        if (!enabled.equals(List.of("true/false", "false/true"))
                || !items.equals(List.of("a/2", "b/1", "b/2", "c/1", "c/2"))
                || box.getSelectedItem() != null)
            throw new AssertionError(enabled + " " + items + " " + box.getSelectedItem());
    }

    // JDK-8139214 and JDK-6411225
    static void scrollBarAlignment() {
        for (boolean rtl : new boolean[]{false, true}) {
            for (JComponent view : new JComponent[]{new JPanel(), new JTextArea()}) {
                view.setPreferredSize(new java.awt.Dimension(200, 83));
                JScrollPane pane = new JScrollPane(view);
                pane.setComponentOrientation(rtl ? java.awt.ComponentOrientation.RIGHT_TO_LEFT
                                                 : java.awt.ComponentOrientation.LEFT_TO_RIGHT);
                pane.setBorder(null);
                pane.setViewportBorder(BorderFactory.createEmptyBorder(1, 2, 1, 3));
                pane.getHorizontalScrollBar().setPreferredSize(new java.awt.Dimension(40, 16));
                pane.getVerticalScrollBar().setPreferredSize(new java.awt.Dimension(16, 40));
                for (int height : new int[]{110, 95, 70, 95, 110}) {
                    pane.setSize(100, height);
                    pane.doLayout();
                    JScrollBar bar = pane.getHorizontalScrollBar();
                    Rectangle bounds = pane.getViewportBorderBounds();
                    if (!bar.isVisible() || pane.getVerticalScrollBar().isVisible() != (height < 110)
                            || bar.getX() != bounds.x || bar.getWidth() != bounds.width)
                        throw new AssertionError(bar.getBounds() + " vs " + bounds);
                }
            }
        }
    }

    // JDK-8295248 and JDK-6921680
    static void htmlControls() {
        for (boolean initial : new boolean[]{false, true}) {
            String option = initial ? "<option selected>" : "<option>";
            String html = "<form><select id=s size=5 multiple>" + option + "1"
                    + "<option>2<option>3<option>4" + option + "5</select>"
                    + "<input type=reset id=r></form>"
                    + "<hr id=h size=1 noshade><hr id=i size=2 noshade>";
            javax.swing.text.html.HTMLDocument doc = (javax.swing.text.html.HTMLDocument)
                    new JEditorPane("text/html", html).getDocument();
            ListSelectionModel list = (ListSelectionModel) doc.getElement("s")
                    .getAttributes().getAttribute(StyleConstants.ModelAttribute);
            list.setSelectionInterval(3, 3);
            new javax.swing.text.html.FormView(doc.getElement("r")).actionPerformed(null);
            for (int i = 0; i < 5; i++)
                if (list.isSelectedIndex(i) != (initial && (i == 0 || i == 4)))
                    throw new AssertionError("option " + i);
            ViewFactory views = new javax.swing.text.html.HTMLEditorKit.HTMLFactory();
            float one = views.create(doc.getElement("h")).getPreferredSpan(View.Y_AXIS);
            float two = views.create(doc.getElement("i")).getPreferredSpan(View.Y_AXIS);
            if (one + 1 != two) throw new AssertionError("rule height " + one + " " + two);
        }
    }

    // JDK-7050995
    static void unnamedAncestor() {
        StyleSheet sheet = new StyleSheet();
        sheet.addRule("p { color: red }");
        Element leaf = new PlainDocument().getDefaultRootElement().getElement(0);
        Style rule = sheet.getRule(javax.swing.text.html.HTML.Tag.P, leaf);
        if (!java.awt.Color.RED.equals(sheet.getForeground(rule))
                || sheet.getRule(null, leaf) != null)
            throw new AssertionError("incomplete HTML element");
    }

    // JDK-6450197
    static void tooltipSerialization() throws Exception {
        ToolTipManager manager = ToolTipManager.sharedInstance();
        for (JComponent c : new JComponent[]{new JLabel(), new JButton(),
                new javax.swing.table.JTableHeader()}) {
            if (!(c instanceof javax.swing.table.JTableHeader)) c.setToolTipText("tip");
            for (int expected : new int[]{1, 1, 0}) {
                if (expected == 0) manager.unregisterComponent(c);
                try (java.io.ObjectOutputStream out = new java.io.ObjectOutputStream(
                        new java.io.ByteArrayOutputStream())) {
                    out.writeObject(c);
                }
                int count = 0;
                for (java.awt.event.MouseListener listener : c.getMouseListeners())
                    if (listener == manager) count++;
                if (count != expected) throw new AssertionError(c.getClass() + " " + count);
            }
        }
    }

    // JDK-6595854 and JDK-6600657
    static void tableMargins() {
        JTable table = new JTable(2, 2);
        table.setSize(150, 48);
        table.setIntercellSpacing(new java.awt.Dimension(6, 6));
        table.setAutoCreateRowSorter(true);
        javax.swing.table.JTableHeader header = table.getTableHeader();
        header.setSize(150, 24);
        int x = header.getHeaderRect(0).width - 1;
        for (boolean resize : new boolean[]{true, false}) {
            header.setResizingAllowed(resize);
            header.dispatchEvent(new MouseEvent(header, MouseEvent.MOUSE_CLICKED, 1, 0,
                    x, 9, 1, false, MouseEvent.BUTTON1));
            if (table.getRowSorter().getSortKeys().isEmpty() != resize)
                throw new AssertionError("resize boundary");
        }
        DefaultCellEditor editor = new DefaultCellEditor(new JTextField());
        editor.setClickCountToStart(1);
        table.setDefaultEditor(Object.class, editor);
        for (int at : new int[]{x, 8}) {
            MouseEvent press = new MouseEvent(table, MouseEvent.MOUSE_PRESSED, 1, 0,
                    at, 8, 1, false, MouseEvent.BUTTON1);
            if (table.editCellAt(0, 0, press) != (at == 8))
                throw new AssertionError("cell margin");
        }
        editor.cancelCellEditing();
    }

    // JDK-6488342
    static void sharedSelection() {
        JTable first = new JTable(5, 1);
        DefaultTableModel rows = (DefaultTableModel) first.getModel();
        JTable second = new JTable(rows);
        JTable independent = new JTable(rows);
        first.setSelectionModel(second.getSelectionModel());
        first.setRowSelectionInterval(3, 3);
        independent.setRowSelectionInterval(2, 2);
        rows.removeRow(0);
        if (second.getSelectedRow() != 2 || independent.getSelectedRow() != 1)
            throw new AssertionError("delete row");
        rows.insertRow(0, new Object[]{"new"});
        if (first.getSelectedRow() != 3 || independent.getSelectedRow() != 2)
            throw new AssertionError("insert row");
        second.setModel(new DefaultTableModel());
        first.setRowSelectionInterval(3, 3);
        rows.removeRow(0);
        if (first.getSelectedRow() != 2) throw new AssertionError("detached view");
    }

    // JDK-4109871
    static void tableCombo() {
        class Editor extends JComboBox<String> {
            boolean popup;
            Editor() { super(new String[]{"A", "B"}); }
            public boolean isPopupVisible() { return popup; }
            public void setPopupVisible(boolean show) { popup = show; }
        }
        Editor box = new Editor();
        JTable table = new JTable(new DefaultTableModel(new Object[][]{{"B"}}, new String[]{"value"}));
        table.getColumnModel().getColumn(0).setCellEditor(new DefaultCellEditor(box));
        if (!table.editCellAt(0, 0)) throw new AssertionError("start editing");
        Object key = box.getInputMap(JComponent.WHEN_ANCESTOR_OF_FOCUSED_COMPONENT)
                .get(KeyStroke.getKeyStroke("alt DOWN"));
        Action toggle = box.getActionMap().get(key);
        java.awt.event.ActionEvent event = new java.awt.event.ActionEvent(box,
                java.awt.event.ActionEvent.ACTION_PERFORMED, "");
        toggle.actionPerformed(event);
        if (!box.popup || !table.isEditing() || box.getSelectedIndex() != 1)
            throw new AssertionError("open editor popup");
        toggle.actionPerformed(event);
        if (table.isEditing() || !"B".equals(table.getValueAt(0, 0)))
            throw new AssertionError("commit editor selection");

        // JDK-6481977. Reuse the editor on a row whose value is outside the model.
        ((DefaultTableModel) table.getModel()).addRow(new Object[]{""});
        if (!table.editCellAt(1, 0) || box.getSelectedIndex() != -1)
            throw new AssertionError("previous row selected");
        box.setSelectedItem("B");
        if (table.isEditing() || !"B".equals(table.getValueAt(1, 0)))
            throw new AssertionError("reselect previous value");
        box.setEditable(true);
        table.setValueAt("free text", 1, 0);
        if (!table.editCellAt(1, 0) || !"free text".equals(box.getSelectedItem()))
            throw new AssertionError("editable value");
        table.getCellEditor().cancelCellEditing();
    }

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

    // JDK-6439213, JDK-6439216
    static void htmlBounds() {
        for (JComponent c : new JComponent[] {
                new JButton("<html>abc</html>"), new JLabel("<html>abc</html>")}) {
            c.setSize(160, 50);
            AccessibleText t = c.getAccessibleContext().getAccessibleText();
            if (t.getIndexAtPoint(new Point(-1, -1)) != -1
                    || t.getIndexAtPoint(new Point(300, 300)) != -1)
                throw new AssertionError("outside text");
            for (int i : new int[]{-1, t.getCharCount()}) {
                Rectangle r = t.getCharacterBounds(i);
                if (c instanceof JButton ? r == null || !r.isEmpty() : r != null)
                    throw new AssertionError("invalid character " + r);
            }
            for (int i = 1; i < t.getCharCount(); i++) {
                Rectangle r = t.getCharacterBounds(i);
                if (r == null || r.isEmpty()
                        || t.getIndexAtPoint(new Point(r.x + r.width / 2, r.y + r.height / 2)) != i)
                    throw new AssertionError("character " + i + " " + r);
            }
        }
    }

    // JDK-6442024
    static void htmlSerialization() throws Exception {
        JEditorPane pane = new JEditorPane("text/html", "<html><b>abc</b></html>");
        int children = pane.getAccessibleContext().getAccessibleChildrenCount();
        pane.getAccessibleContext().getAccessibleText();
        java.io.ByteArrayOutputStream bytes = new java.io.ByteArrayOutputStream();
        try (java.io.ObjectOutputStream out = new java.io.ObjectOutputStream(bytes)) {
            out.writeObject(pane);
        }
        try (java.io.ObjectInputStream in = new java.io.ObjectInputStream(
                new java.io.ByteArrayInputStream(bytes.toByteArray()))) {
            JEditorPane copy = (JEditorPane)in.readObject();
            if (children == 0 || copy.getAccessibleContext().getAccessibleChildrenCount() != children)
                throw new AssertionError("missing HTML children");
            // JDK-6505521. LinkController's transient bias array must be usable again.
            copy.setEditable(false);
            copy.setSize(240, 120);
            copy.getPreferredSize();
            copy.dispatchEvent(new java.awt.event.MouseEvent(copy,
                    java.awt.event.MouseEvent.MOUSE_MOVED, 1, 0, 5, 8, 0, false));
        }
    }

    // JDK-6490806
    static void htmlPositions() throws Exception {
        var kit = new javax.swing.text.html.HTMLEditorKit();
        Document doc = kit.createDefaultDocument();
        kit.read(new StringReader("<html><body><hr><img></body></html>"), doc, 0);
        ElementIterator elements = new ElementIterator(doc);
        int tested = 0;
        for (Element e = elements.first(); e != null; e = elements.next()) {
            if (!e.getName().equals("img") && !e.getName().equals("hr")) continue;
            View view = kit.getViewFactory().create(e);
            int start = view.getStartOffset();
            int end = view.getEndOffset();
            Rectangle alloc = new Rectangle(3, 4, 20, 10);
            if (view.modelToView(start, alloc, Position.Bias.Forward).getBounds().x != 3
                    || view.modelToView(end, alloc, Position.Bias.Backward).getBounds().x != 23)
                throw new AssertionError(e.getName());
            for (int pos : new int[]{start - 1, end + 1}) {
                try {
                    view.modelToView(pos, alloc, Position.Bias.Forward);
                    throw new AssertionError(e.getName() + " accepted " + pos);
                } catch (BadLocationException ex) {
                    if (ex.offsetRequested() != pos) throw ex;
                }
            }
            tested++;
        }
        if (tested != 2) throw new AssertionError("HTML elements " + tested);
    }

    // JDK-4907759
    static void rtfEscapes() throws Exception {
        for (String page : new String[]{"", "\\ansicpg1252"}) {
            var kit = new javax.swing.text.rtf.RTFEditorKit();
            Document doc = kit.createDefaultDocument();
            String rtf = "{\\rtf1\\ansi" + page + " \\'80\\'91\\'97\\'9c\\'a0}";
            kit.read(new java.io.ByteArrayInputStream(rtf.getBytes(java.nio.charset.StandardCharsets.US_ASCII)),
                    doc, 0);
            String expected = "\u20ac\u2018\u2014\u0153\u00a0";
            if (!doc.getText(0, doc.getLength()).startsWith(expected))
                throw new AssertionError("RTF escapes " + page);
            java.io.ByteArrayOutputStream out = new java.io.ByteArrayOutputStream();
            kit.write(out, doc, 0, doc.getLength());
            Document copy = kit.createDefaultDocument();
            kit.read(new java.io.ByteArrayInputStream(out.toByteArray()), copy, 0);
            if (!copy.getText(0, copy.getLength()).startsWith(expected))
                throw new AssertionError("RTF round trip " + page);
        }
    }

    // JDK-4304521, JDK-4479990, JDK-6429713
    static void rtfParagraphs() throws Exception {
        var kit = new javax.swing.text.rtf.RTFEditorKit();
        var doc = new DefaultStyledDocument();
        doc.insertString(0, "a\tb\nplain", null);
        var attrs = new SimpleAttributeSet();
        var tabs = new TabSet(new TabStop[]{new TabStop(40),
                new TabStop(85, TabStop.ALIGN_RIGHT, TabStop.LEAD_DOTS)});
        StyleConstants.setTabSet(attrs, tabs);
        doc.setParagraphAttributes(0, 1, attrs, false);
        var out = new java.io.ByteArrayOutputStream();
        kit.write(out, doc, 0, doc.getLength());
        String rtf = out.toString("ISO-8859-1");
        if (!rtf.contains("\\tx800") || !rtf.contains("\\tqr\\tldot\\tx1700"))
            throw new AssertionError(rtf);
        for (String input : new String[]{rtf,
                "{\\rtf1\\ansi\\pard\\li568\\tx800\\tqr\\tldot\\tx1700 a\\tab b\\par\\pard plain\\par}"}) {
            var copy = new DefaultStyledDocument();
            kit.read(new StringReader(input), copy, 0);
            var first = copy.getParagraphElement(0).getAttributes();
            var next = copy.getParagraphElement(4).getAttributes();
            if (!tabs.equals(StyleConstants.getTabSet(first)) || StyleConstants.getTabSet(next) != null
                    || StyleConstants.getLeftIndent(next) != 0
                    || (input.contains("\\li568") && StyleConstants.getLeftIndent(first) != 28.4f))
                throw new AssertionError(input);
        }
    }

    // JDK-4735839
    static void rtfHighlight() throws Exception {
        var kit = new javax.swing.text.rtf.RTFEditorKit();
        var doc = new DefaultStyledDocument();
        kit.read(new StringReader("{\\rtf1\\ansi{\\colortbl;\\red255\\green255\\blue0;}"
                + "\\qr\\highlight1 a\\highlight0 b\\highlight1 c\\plain d\\par}"), doc, 0);
        for (int i = 0; i < 2; i++) {
            if (StyleConstants.getAlignment(doc.getParagraphElement(0).getAttributes())
                    != StyleConstants.ALIGN_RIGHT) throw new AssertionError("RTF alignment");
            for (int j = 0; j < 4; j++) {
                Object bg = doc.getCharacterElement(j).getAttributes().getAttribute(StyleConstants.Background);
                if (j % 2 == 0 ? !java.awt.Color.YELLOW.equals(bg) : bg != null)
                    throw new AssertionError("RTF highlight at " + j + " " + bg);
            }
            var out = new java.io.ByteArrayOutputStream();
            kit.write(out, doc, 0, doc.getLength());
            if (!out.toString("ISO-8859-1").contains("\\highlight"))
                throw new AssertionError("missing RTF highlight");
            doc = new DefaultStyledDocument();
            kit.read(new java.io.ByteArrayInputStream(out.toByteArray()), doc, 0);
        }
    }

    // JDK-6221596
    static void rtfTrailingLines() throws Exception {
        var kit = new javax.swing.text.rtf.RTFEditorKit();
        for (String text : new String[]{"", "abc\n", "abc\n\n"}) {
            var doc = new DefaultStyledDocument();
            doc.insertString(0, text, null);
            for (int i = 0; i < 3; i++) {
                var out = new java.io.ByteArrayOutputStream();
                kit.write(out, doc, 0, doc.getLength());
                doc = new DefaultStyledDocument();
                kit.read(new java.io.ByteArrayInputStream(out.toByteArray()), doc, 0);
                if (!text.equals(doc.getText(0, doc.getLength())))
                    throw new AssertionError("extra RTF paragraph");
            }
        }
    }

    // JDK-6812858
    static void rtfInsertion() throws Exception {
        var kit = new javax.swing.text.rtf.RTFEditorKit();
        String input = "{\\rtf1\\ansi\\b first\\b0 next\\par}";
        for (boolean bytes : new boolean[]{true, false}) {
            var doc = new DefaultStyledDocument();
            doc.insertString(0, "abcdef", null);
            if (bytes) {
                kit.read(new java.io.ByteArrayInputStream(input.getBytes("US-ASCII")), doc, 3);
            } else {
                kit.read(new StringReader(input), doc, 3);
            }
            if (!"abcfirstnext\ndef".equals(doc.getText(0, doc.getLength()))
                    || !StyleConstants.isBold(doc.getCharacterElement(3).getAttributes())
                    || StyleConstants.isBold(doc.getCharacterElement(8).getAttributes()))
                throw new AssertionError("RTF insertion");
            for (int bad : new int[]{-1, doc.getLength() + 1}) {
                try {
                    kit.read(new StringReader(input), doc, bad);
                    throw new AssertionError("invalid RTF offset");
                } catch (BadLocationException expected) {}
            }
        }
    }

    static void spin(JSpinner spinner) {
        spinner.getActionMap().get("increment").actionPerformed(
                new java.awt.event.ActionEvent(spinner, 0, "increment"));
    }

    // JDK-6593610, JDK-5067114, JDK-8060136
    static void spinnerFields() throws Exception {
        var start = new java.util.GregorianCalendar(2002, 3, 13, 9, 13, 42);
        var model = new SpinnerDateModel(start.getTime(), null, null, java.util.Calendar.DAY_OF_MONTH);
        var spinner = new JSpinner(model);
        spinner.setLocale(java.util.Locale.US);
        var hours = new JSpinner.DateEditor(spinner, "dd.MM.yyyy kk:mm:ss:SS");
        spinner.setEditor(hours);
        hours.getTextField().setCaretPosition(11);
        spin(spinner);
        start.add(java.util.Calendar.HOUR_OF_DAY, 1);
        if (!start.getTime().equals(model.getDate()) || !"10".equals(hours.getTextField().getSelectedText()))
            throw new AssertionError("spinner hour 1-24");

        var days = new JSpinner.DateEditor(spinner, "dd-MM");
        spinner.setEditor(days);
        days.getTextField().setCaretPosition(0);
        spin(spinner);
        start.add(java.util.Calendar.DAY_OF_MONTH, 1);
        if (!start.getTime().equals(model.getDate())) throw new AssertionError("hidden date fields");

        var values = new SpinnerNumberModel();
        spinner = new JSpinner(values);
        values.setValue((short)6);
        values.setMinimum((short)5);
        values.setMaximum((short)12);
        values.setStepSize((short)1);
        spin(spinner);
        if (!Short.valueOf((short)7).equals(values.getValue())) throw new AssertionError("short step");
        ((JSpinner.NumberEditor)spinner.getEditor()).getTextField().setText("9");
        spinner.commitEdit();
        if (!Short.valueOf((short)9).equals(values.getValue())) throw new AssertionError("short edit");
    }

    // JDK-6321570
    static void boundedDateSpinner() {
        var c = new java.util.GregorianCalendar(2002, 3, 13, 6, 45, 0);
        var min = c.getTime();
        c.add(java.util.Calendar.MINUTE, 5);
        var value = c.getTime();
        c.add(java.util.Calendar.MINUTE, 1435);
        var model = new SpinnerDateModel(value, min, c.getTime(), java.util.Calendar.MINUTE);
        var spinner = new JSpinner(model);
        var editor = new JSpinner.DateEditor(spinner, "yyyy MM dd HH:mm");
        spinner.setEditor(editor);
        spin(spinner);
        if (model.getDate().getTime() != value.getTime() + 60000
                || !"51".equals(editor.getTextField().getSelectedText()))
            throw new AssertionError("initial bounded date step");
        editor.getTextField().select(0, 4);
        spin(spinner);
        if (model.getDate().getTime() != value.getTime() + 60000)
            throw new AssertionError("explicit year selection");
    }

    // JDK-6342337
    static void spinnerControls() {
        JSpinner spinner = new JSpinner();
        JSpinner.DefaultEditor editor = new JSpinner.DefaultEditor(spinner);
        JButton custom = new JButton();
        custom.setEnabled(false);
        editor.add(custom);
        spinner.setEditor(editor);
        if (custom.isEnabled()) throw new AssertionError("custom button enabled on install");
        spinner.setEnabled(false);
        if (editor.getTextField().isEnabled()) throw new AssertionError("enabled spinner field");
        spinner.setEnabled(true);
        if (custom.isEnabled() || !editor.getTextField().isEnabled())
            throw new AssertionError("spinner descendants");
    }

    // JDK-6479103
    static void caretPolicy() {
        JTextArea area = new JTextArea();
        for (int policy : new int[]{DefaultCaret.ALWAYS_UPDATE, DefaultCaret.NEVER_UPDATE}) {
            ((DefaultCaret) area.getCaret()).setUpdatePolicy(policy);
            area.updateUI();
            if (((DefaultCaret) area.getCaret()).getUpdatePolicy() != policy)
                throw new AssertionError("caret policy reset");
        }
        DefaultCaret custom = new DefaultCaret();
        area.setCaret(custom);
        area.updateUI();
        if (area.getCaret() != custom || custom.getUpdatePolicy() != DefaultCaret.UPDATE_WHEN_ON_EDT)
            throw new AssertionError("custom caret replaced");
    }

    // JDK-8299048, JDK-8011005, JDK-6427290
    static void textFieldChanges() throws Exception {
        JTextField field = new JTextField() {
            @Override public boolean isFocusOwner() { return true; }
        };
        var caret = (DefaultCaret) field.getCaret();
        var flasher = DefaultCaret.class.getDeclaredField("flasher");
        flasher.setAccessible(true);
        try {
            field.setEditable(false);
            caret.setBlinkRate(250);
            caret.focusGained(new java.awt.event.FocusEvent(field, java.awt.event.FocusEvent.FOCUS_GAINED));
            field.setEditable(true);
            var timer = (Timer) flasher.get(caret);
            if (timer == null || !timer.isRunning() || timer.getDelay() != 250)
                throw new AssertionError("caret blinking");
            field.setEnabled(false);
            field.setEditable(false);
            field.setEnabled(true);
            field.setEditable(true);
            if (!caret.isActive()) throw new AssertionError("caret hidden after enabling");
        } finally {
            caret.setVisible(false);
        }

        var doc = (AbstractDocument) field.getDocument();
        doc.setDocumentFilter(new DocumentFilter());
        field.setText("a\nb");
        if (!"a b".equals(field.getText())) throw new AssertionError("filtered replacement");
        doc.setDocumentFilter(new DocumentFilter() {
            @Override public void insertString(FilterBypass fb, int off, String str, AttributeSet a)
                    throws BadLocationException {
                fb.insertString(off, "\n" + str, a);
            }
        });
        doc.insertString(3, "c", null);
        if (!"a b c".equals(field.getText())) throw new AssertionError("filtered insertion");
        var area = new JTextArea();
        ((AbstractDocument) area.getDocument()).setDocumentFilter(new DocumentFilter());
        area.setText("a\nb");
        if (!"a\nb".equals(area.getText())) throw new AssertionError("multiline text");
    }

    // JDK-6582564
    static void sharedSorter() {
        var model = new DefaultTableModel(new String[]{"name"}, 0);
        JTable data = new JTable(model), header = new JTable(model);
        var sorter = new TableRowSorter<>(model);
        data.setRowSorter(sorter);
        header.setRowSorter(sorter);
        model.addRow(new Object[]{"c"});
        sorter.toggleSortOrder(0);
        model.addRow(new Object[]{"a"});
        model.insertRow(1, new Object[]{"b"});
        if (data.getRowCount() != 3 || !"a".equals(data.getValueAt(0, 0))
                || !"b".equals(header.getValueAt(1, 0)))
            throw new AssertionError("shared sorter insertion");
        model.removeRow(2);
        model.removeRow(0);
        if (header.getRowCount() != 1 || !"b".equals(data.getValueAt(0, 0)))
            throw new AssertionError("shared sorter deletion");
    }

    // JDK-8305918
    static void nullAttributes() {
        SimpleAttributeSet first = new SimpleAttributeSet(), second = new SimpleAttributeSet();
        first.addAttribute("key", null);
        second.addAttribute("key", null);
        if (!first.isEqual(second) || !first.containsAttributes(second)
                || first.containsAttribute("missing", null))
            throw new AssertionError("null attribute comparison");
        second.removeAttribute("key");
        second.addAttribute("other", null);
        if (first.isEqual(second) || second.isEqual(first))
            throw new AssertionError("missing null attribute");
        first.removeAttributes(first.copyAttributes());
        if (first.getAttributeCount() != 0) throw new AssertionError("null attribute removal");
    }

    // JDK-6472844
    static void removedTreePaths() {
        var root = new DefaultMutableTreeNode("root");
        var first = new DefaultMutableTreeNode("first");
        var second = new DefaultMutableTreeNode("second");
        var keep = new DefaultMutableTreeNode("keep");
        root.add(first);
        root.add(second);
        root.add(keep);
        first.add(new DefaultMutableTreeNode("a"));
        second.add(new DefaultMutableTreeNode("b"));
        DefaultTreeModel model = new DefaultTreeModel(root);
        JTree tree = new JTree(model);
        TreePath a = new TreePath(first.getPath()), b = new TreePath(second.getPath());
        TreePath remaining = new TreePath(keep.getPath());
        tree.expandPath(a);
        tree.expandPath(b);
        tree.setSelectionPaths(new TreePath[]{a, a.pathByAddingChild(first.getChildAt(0)),
                b, b.pathByAddingChild(second.getChildAt(0)), remaining});
        root.remove(second);
        root.remove(first);
        model.nodesWereRemoved(root, new int[]{0, 1}, new Object[]{first, second});
        if (tree.hasBeenExpanded(a) || tree.hasBeenExpanded(b)
                || tree.getSelectionCount() != 1 || !tree.isPathSelected(remaining))
            throw new AssertionError("removed tree paths");
    }

    // JDK-8401004
    static void treeScrollTimer() {
        class TreeUI extends javax.swing.plaf.basic.BasicTreeUI {
            class Listener extends ComponentHandler {
                boolean active() { return timer != null && timer.isRunning(); }
            }
            Listener listener;
            @Override protected java.awt.event.ComponentListener createComponentListener() {
                return listener = new Listener();
            }
        }
        JTree tree = new JTree();
        tree.setRowHeight(20);
        tree.setLargeModel(true);
        JScrollBar bar = new JScrollPane(tree).getVerticalScrollBar();
        TreeUI ui = new TreeUI();
        tree.setUI(ui);
        bar.setValueIsAdjusting(true);
        ui.listener.componentMoved(new java.awt.event.ComponentEvent(tree,
                java.awt.event.ComponentEvent.COMPONENT_MOVED));
        if (!ui.listener.active()) throw new AssertionError("missing scroll timer");
        tree.updateUI();
        bar.setValueIsAdjusting(false);
        if (ui.listener.active()) throw new AssertionError("live timer on detached UI");
    }

    // JDK-8282423, JDK-8282424. Paint the marker alone on a transparent
    // surface so the label text cannot affect the edge pixel count.
    static View findList(View view) {
        if (view instanceof javax.swing.text.html.ListView) return view;
        for (int i = 0; i < view.getViewCount(); i++) {
            View result = findList(view.getView(i));
            if (result != null) return result;
        }
        return null;
    }

    static int markerEdges(String type, Object hint) {
        String html = "<" + type + "><li>sample</li></" + type + ">";
        JEditorPane pane = new JEditorPane("text/html", html);
        pane.putClientProperty(RenderingHints.KEY_TEXT_ANTIALIASING, hint);
        pane.setSize(300, 100);
        pane.getPreferredSize();
        View list = findList(pane.getUI().getRootView(pane));
        StyleSheet sheet = ((javax.swing.text.html.HTMLDocument)pane.getDocument()).getStyleSheet();
        BufferedImage out = new BufferedImage(300, 100, BufferedImage.TYPE_INT_ARGB);
        Graphics2D g = out.createGraphics();
        try {
            g.setRenderingHint(RenderingHints.KEY_TEXT_ANTIALIASING, RenderingHints.VALUE_TEXT_ANTIALIAS_OFF);
            g.setRenderingHint(RenderingHints.KEY_ANTIALIASING, RenderingHints.VALUE_ANTIALIAS_OFF);
            sheet.getListPainter(list.getAttributes()).paint(g, 80, 10, 160, 50, list, 0);
            if (g.getRenderingHint(RenderingHints.KEY_ANTIALIASING) != RenderingHints.VALUE_ANTIALIAS_OFF ||
                g.getRenderingHint(RenderingHints.KEY_TEXT_ANTIALIASING) != RenderingHints.VALUE_TEXT_ANTIALIAS_OFF)
                throw new AssertionError("marker changed graphics hints");
        } finally {
            g.dispose();
        }
        int partial = 0, total = 0;
        for (int y = 0; y < out.getHeight(); y++) {
            for (int x = 0; x < out.getWidth(); x++) {
                int alpha = out.getRGB(x, y) >>> 24;
                if (alpha != 0) total++;
                if (alpha != 0 && alpha != 255) partial++;
            }
        }
        if (total == 0) throw new AssertionError("no marker");
        return partial;
    }

    static void markerRendering() {
        for (String type : new String[]{"ul", "ol"}) {
            if (markerEdges(type, RenderingHints.VALUE_TEXT_ANTIALIAS_OFF) != 0 ||
                markerEdges(type, RenderingHints.VALUE_TEXT_ANTIALIAS_ON) == 0)
                throw new AssertionError(type + " marker antialiasing");
        }
    }

    // JDK-6740328, JDK-6459965
    static void zoneLayout(boolean zone) {
        class ZoneKit extends StyledEditorKit implements ViewFactory {
            @Override public ViewFactory getViewFactory() { return this; }
            @Override public View create(Element element) {
                if (AbstractDocument.SectionElementName.equals(element.getName()))
                    return zone ? new ZoneView(element, View.Y_AXIS) : new AsyncBoxView(element, View.Y_AXIS);
                return super.getViewFactory().create(element);
            }
        }
        // Run the pending work on the EDT to keep the test deterministic
        // and avoid starting LayoutQueue's persistent background thread.
        LayoutQueue original = LayoutQueue.getDefaultQueue();
        var tasks = new java.util.ArrayDeque<Runnable>();
        LayoutQueue.setDefaultQueue(new LayoutQueue() {
            @Override public void addTask(Runnable task) { tasks.add(task); }
        });
        try {
            JTextPane pane = new JTextPane();
            pane.setEditorKit(new ZoneKit());
            pane.setText("first\nsecond");
            while (!tasks.isEmpty()) tasks.remove().run();
            if (pane.getPreferredSize().width <= 0 || !pane.getText().contains("second"))
                throw new AssertionError("zone layout");
        } finally {
            LayoutQueue.setDefaultQueue(original);
        }
    }

    // JDK-6852579
    static void nullableHtmlFont() throws Exception {
        LookAndFeel original = UIManager.getLookAndFeel();
        try {
            UIManager.setLookAndFeel(new javax.swing.plaf.nimbus.NimbusLookAndFeel());
            JTextPane pane = new JTextPane();
            pane.setContentType("text/html");
            pane.setEditable(false);
            pane.setText("<html>Test <a href='x'>link</a></html>");
            var doc = (javax.swing.text.html.HTMLDocument)pane.getDocument();
            doc.getStyleSheet().addRule("body {font-family: Arial;}");
            pane.setFont(null);
            pane.setFont(new java.awt.Font("Dialog", java.awt.Font.PLAIN, 17));
            if (pane.getPreferredSize().height <= 0 || !pane.getText().contains("link"))
                throw new AssertionError("restoring HTML font");
        } finally {
            UIManager.setLookAndFeel(original);
        }
    }

    // JDK-6622061, JDK-8015747
    static void htmlEdits() throws Exception {
        var kit = new javax.swing.text.html.HTMLEditorKit();
        JTextPane pane = new JTextPane();
        pane.setEditorKit(kit);
        for (String suffix : new String[]{"", "<p></p>"}) {
            var doc = (javax.swing.text.html.HTMLDocument)kit.createDefaultDocument();
            pane.setDocument(doc);
            kit.insertHTML(doc, 0, "<table border=1><tr><td></td><td></td></tr></table>" + suffix,
                    0, 0, null);
            for (int i = 0; i < 3; i++) {
                String html = pane.getText();
                if (html.split("<td>", -1).length != 3 || !html.contains("<table")
                        || (!suffix.isEmpty() && !html.contains("<p>")))
                    throw new AssertionError(html);
                pane.setText(html);
            }
        }
        var doc = (javax.swing.text.html.HTMLDocument)kit.createDefaultDocument();
        pane.setDocument(doc);
        pane.setText("<html><head><title>Sample</title></head><body>text</body></html>");
        Element head = doc.getDefaultRootElement().getElement(0);
        doc.insertBeforeEnd(head, "<meta content='hello' name='any'>");
        String html = pane.getText();
        if (html.indexOf("<meta") < 0 || html.indexOf("<meta") >= html.indexOf("</head>")
                || !html.contains("hello") || !html.contains("Sample") || !html.contains("text"))
            throw new AssertionError(html);
    }

    // JDK-8398001. Exercise the EDT update directly without disk I/O or timing limits.
    @SuppressWarnings("unchecked")
    static void directoryRemoval() throws Exception {
        class Entry extends File {
            Entry(int i) { super("entry" + i); }
            @Override public boolean equals(Object other) {
                throw new AssertionError("unexpected equality search on EDT");
            }
            @Override public int hashCode() { return super.hashCode(); }
        }
        var model = new javax.swing.plaf.basic.BasicDirectoryModel(null) {
            @Override public void validateFileCache() {}
        };
        var cacheField = javax.swing.plaf.basic.BasicDirectoryModel.class.getDeclaredField("fileCache");
        cacheField.setAccessible(true);
        Vector<File> cache = (Vector<File>)cacheField.get(model);
        for (int i = 0; i < 1000; i++) cache.add(new Entry(i));
        var update = Class.forName("javax.swing.plaf.basic.BasicDirectoryModel$DoChangeContents")
                .getDeclaredConstructor(javax.swing.plaf.basic.BasicDirectoryModel.class, List.class,
                        int.class, int.class, int.class, int.class);
        update.setAccessible(true);
        File first = cache.firstElement(), last = cache.lastElement();
        ((Runnable)update.newInstance(model, null, 0, 998, 1, 0)).run();
        if (cache.size() != 2 || cache.firstElement() != first || cache.lastElement() != last)
            throw new AssertionError("partial removal");
        ((Runnable)update.newInstance(model, List.of(first), 0, 2, 0, 0)).run();
        if (cache.size() != 1 || cache.firstElement() != first) throw new AssertionError("replace all");
    }

    // JDK-8047701
    static void chooserFilters() {
        JFileChooser chooser = new JFileChooser();
        var custom = new javax.swing.filechooser.FileNameExtensionFilter("Text", "txt");
        chooser.addChoosableFileFilter(custom);
        chooser.setFileFilter(chooser.getAcceptAllFileFilter());
        chooser.updateUI();
        var filters = chooser.getChoosableFileFilters();
        if (filters.length != 2 || filters[0] != chooser.getAcceptAllFileFilter()
                || filters[1] != custom || chooser.getFileFilter() != filters[0])
            throw new AssertionError("all files moved");
        chooser.setFileFilter(custom);
        chooser.updateUI();
        if (chooser.getFileFilter() != custom) throw new AssertionError("custom filter");
        chooser.setAcceptAllFileFilterUsed(false);
        chooser.updateUI();
        if (chooser.getChoosableFileFilters().length != 1 || chooser.getFileFilter() != custom)
            throw new AssertionError("disabled filter");
    }

    // JDK-4951355
    static void newFolder() throws Exception {
        File dir = Files.createTempDirectory("folder-test").toFile();
        FileSystemView fsv = FileSystemView.getFileSystemView();
        try {
            for (int i = 0; i < 102; i++) {
                File folder = fsv.createNewFolder(dir);
                if (!folder.isDirectory()) throw new AssertionError(folder);
            }
            if (dir.list().length != 102) throw new AssertionError("count");
        } finally {
            for (File f : dir.listFiles()) Files.delete(f.toPath());
            Files.delete(dir.toPath());
        }
    }

    // JDK-6313140
    static void emptyTree() {
        JTree tree = new JTree(new javax.swing.tree.DefaultTreeModel(null));
        AccessibleContext c = tree.getAccessibleContext();
        for (boolean visible : new boolean[]{true, false}) {
            tree.setRootVisible(visible);
            if (c.getAccessibleChildrenCount() != 0 || c.getAccessibleChild(0) != null)
                throw new AssertionError("phantom root");
        }
        tree.setModel(null);
        AccessibleSelection selection = c.getAccessibleSelection();
        if (selection.getAccessibleSelectionCount() != 0 || selection.getAccessibleSelection(0) != null
                || selection.isAccessibleChildSelected(0)) throw new AssertionError("null model");
    }

    // JDK-6386286
    static void splitDivider() {
        JSplitPane split = new JSplitPane(JSplitPane.HORIZONTAL_SPLIT, new JLabel(), new JLabel());
        split.setSize(200, 100);
        split.doLayout();
        AccessibleContext c = split.getAccessibleContext();
        if (c.getAccessibleChildrenCount() != 3) throw new AssertionError("missing divider");
        for (int i = 0; i < 3; i++) {
            AccessibleContext child = c.getAccessibleChild(i).getAccessibleContext();
            if (child.getAccessibleRole() == AccessibleRole.SEPARATOR
                    && child.getAccessibleParent() == split
                    && child.getAccessibleComponent().getBounds().width == split.getDividerSize()) return;
        }
        throw new AssertionError("divider bounds");
    }

    // JDK-7085385, JDK-6250409
    static void textChanges() throws Exception {
        for (JTextComponent field : new JTextComponent[]{new JTextField(), new JTextArea(), new JPasswordField()}) {
            boolean masked = field instanceof JPasswordField;
            if (masked) ((JPasswordField)field).setEchoChar('*');
            field.setText("abc");
            List<String> events = new ArrayList<>();
            AccessibleContext c = field.getAccessibleContext();
            c.addPropertyChangeListener(e -> {
                if (AccessibleContext.ACCESSIBLE_TEXT_PROPERTY.equals(e.getPropertyName()))
                    events.add(sequence(e.getOldValue()) + "/" + sequence(e.getNewValue()));
            });
            c.removePropertyChangeListener(e -> {});
            field.select(1, 2);
            field.replaceSelection("XY");
            field.select(0, 2);
            field.replaceSelection("");
            field.replaceSelection("猫");
            PlainDocument next = new PlainDocument();
            next.insertString(0, "new", null);
            field.setDocument(next);
            next.remove(2, 1);
            List<String> expected = masked
                    ? List.of("1-2:*/1-3:**", "0-2:**/", "/0-1:*", "2-3:*/")
                    : List.of("1-2:b/1-3:XY", "0-2:aX/", "/0-1:猫", "2-3:w/");
            if (!events.equals(expected)) throw new AssertionError(events);
            events.clear();
            next.setDocumentFilter(new DocumentFilter() {
                @Override
                public void replace(FilterBypass fb, int offset, int length, String text,
                                    AttributeSet attrs) throws BadLocationException {
                    fb.remove(offset, length);
                }
            });
            next.replace(0, 1, "drop", null);
            if (!events.equals(List.of(masked ? "0-1:*/" : "0-1:n/")))
                throw new AssertionError("filtered removal " + events);
        }
    }

    static String sequence(Object value) {
        if (value == null) return "";
        AccessibleTextSequence seq = (AccessibleTextSequence)value;
        return seq.startIndex + "-" + seq.endIndex + ":" + seq.text;
    }

    // JDK-5108757, JDK-6244702
    static void unallocatedViews() throws Exception {
        var doc = new javax.swing.text.html.HTMLDocument();
        var paragraph = new javax.swing.text.html.ParagraphView(doc.getParagraphElement(0));
        if (paragraph.isVisible() || paragraph.getMinimumSpan(View.X_AXIS) != 0)
            throw new AssertionError("unattached paragraph");
        var label = new JLabel("<html><table><tr><td>ab</td></tr></table></html>");
        View row = tableRow((View) label.getClientProperty("html"));
        if (row == null) throw new AssertionError("no table row");
        row.replace(0, 1, new View[]{new LabelView(row.getView(0).getElement())});
        var hit = row.getClass().getDeclaredMethod("findViewAtPoint", int.class, int.class, Rectangle.class);
        hit.setAccessible(true);
        if (hit.invoke(row, 1, 1, new Rectangle(0, 0, 100, 50)) != null)
            throw new AssertionError("hit in an unallocated cell");
    }

    static View tableRow(View view) {
        if (view.getClass().getName().equals("javax.swing.text.html.TableView$RowView")) return view;
        for (int i = 0; i < view.getViewCount(); i++) {
            View row = tableRow(view.getView(i));
            if (row != null) return row;
        }
        return null;
    }

    // JDK-6633264, JDK-6574372
    static void labelPaint() {
        var label = new JLabel("<html>abc</html>");
        label.setFont(new java.awt.Font("Dialog", 0, 12) {
            @Override public String getFamily() { return "Test'font"; }
        });
        View view = (View) label.getClientProperty("html");
        var image = new BufferedImage(80, 30, BufferedImage.TYPE_INT_ARGB);
        var g = image.createGraphics();
        try {
            view.paint(g, new Rectangle(0, 0, 80, 30));
        } finally {
            g.dispose();
        }
        for (int y = 0; y < 30; y++)
            for (int x = 0; x < 80; x++)
                if (image.getRGB(x, y) != 0) return;
        throw new AssertionError("blank HTML view without clip");
    }

    // JDK-6945392
    static boolean clickSubmit(View view) {
        if (view instanceof javax.swing.text.html.FormView form) {
            form.actionPerformed(null);
            return true;
        }
        for (int i = 0; i < view.getViewCount(); i++)
            if (clickSubmit(view.getView(i))) return true;
        return false;
    }

    static void labelSubmit() {
        var label = new JLabel("<html><form method='post' action='file:/unused'>"
                + "<input type='submit' value='Submit'></html>");
        if (!clickSubmit((View) label.getClientProperty("html")))
            throw new AssertionError("missing submit button");
    }

    // JDK-8302778. Drive a single batch without relying on the EDT timer.
    static void workerNotifications() throws Exception {
        var getter = SwingWorker.class.getDeclaredMethod("getDoSubmit");
        getter.setAccessible(true);
        Object queue = getter.invoke(null);
        var batch = queue.getClass().getDeclaredMethod("run", List.class);
        batch.setAccessible(true);
        var failure = new IllegalStateException("listener");
        var second = new IllegalArgumentException("other listener");
        var events = new ArrayList<String>();
        List<Runnable> actions = List.of(() -> { throw failure; }, () -> events.add("done"),
                () -> { throw second; }, () -> events.add("state"));
        try {
            batch.invoke(queue, actions);
            throw new AssertionError("lost listener exception");
        } catch (java.lang.reflect.InvocationTargetException ex) {
            if (ex.getCause() != failure || failure.getSuppressed().length != 1
                    || failure.getSuppressed()[0] != second) throw ex;
        }
        if (!events.equals(List.of("done", "state"))) throw new AssertionError(events);
    }

    // JDK-4488436, JDK-4934656
    static void motifTitle() throws Exception {
        LookAndFeel previous = UIManager.getLookAndFeel();
        try {
            UIManager.setLookAndFeel("com.sun.java.swing.plaf.motif.MotifLookAndFeel");
            var frame = new JInternalFrame("Title", true, true, true, true);
            try {
                var pane = ((javax.swing.plaf.basic.BasicInternalFrameUI)frame.getUI()).getNorthPane();
                pane.setSize(200, pane.getPreferredSize().height);
                frame.applyComponentOrientation(java.awt.ComponentOrientation.LEFT_TO_RIGHT);
                pane.doLayout();
                var original = new java.util.HashMap<java.awt.Component, Rectangle>();
                for (var child : pane.getComponents()) original.put(child, child.getBounds());
                frame.applyComponentOrientation(java.awt.ComponentOrientation.RIGHT_TO_LEFT);
                pane.doLayout();
                int tips = 0;
                for (var child : pane.getComponents()) {
                    var r = original.get(child);
                    if (child.getX() != pane.getWidth() - r.x - r.width || child.getWidth() != r.width)
                        throw new AssertionError("Motif title orientation");
                    String tip = ((JComponent)child).getToolTipText();
                    if (tip != null && tip.equals(UIManager.getString("InternalFrame.iconButtonToolTip")))
                        tips |= 1;
                    if (tip != null && tip.equals(UIManager.getString("InternalFrame.maxButtonToolTip")))
                        tips |= 2;
                }
                if (tips != 3) throw new AssertionError("Motif frame tooltips");
            } finally {
                frame.dispose();
            }
        } finally {
            UIManager.setLookAndFeel(previous);
        }
    }

    public static void main(String[] args) throws Exception {
        List<String> urls = new ArrayList<>();
        SwingUtilities.invokeAndWait(() -> {
            try {
                emptyTree();
                splitDivider();
                textChanges();
                directoryRemoval();
                chooserFilters();
                newFolder();
                htmlBounds();
                htmlSerialization();
                htmlPositions();
                htmlEdits();
                rtfEscapes();
                rtfParagraphs();
                rtfHighlight();
                rtfInsertion();
                rtfTrailingLines();
                lastCharacter();
                menuParent();
                labelRelations();
                newRows();
                modelBoundaries();
                defaultKit();
                listMarkers();
                markerRendering();
                propertyChanges();
                tabSize();
                listEditor();
                tableCoordinates();
                tableEditing();
                tableSelection();
                tableComparator();
                htmlControls();
                unnamedAncestor();
                tooltipSerialization();
                tableMargins();
                sharedSelection();
                tableCombo();
                comboEvents();
                insetChanges();
                htmlRuleNames();
                stylesheetImages();
                textAttributes();
                largeList();
                parentEntry();
                cancelPage();
                documentLocks();
                rowHeights();
                columnMoveEvents();
                fieldActions();
                unrelatedMove();
                headerCursor();
                treeEditorOrientation();
                fastColumnDrag(false);
                fastColumnDrag(true);
                lazyDefaults();
                removedDraggedColumn(false);
                removedDraggedColumn(true);
                strikeRTF();
                filteredRead();
                cancelPress();
                decodedHTML();
                groupedSelectors();
                htmlFontSize();
                htmlSizeUnits();
                submitURLs(urls);
                internalFrameManager();
                directoryTooltip();
                listColors();
                synthClasses();
                toolbarSizes();
                rendererProperties();
                tabAndFrameRemoval();
                scrollBarAlignment();
                clipboard();
                defaults();
                navigation();
                listeners();
                spinnerFields();
                spinnerControls();
                boundedDateSpinner();
                textFieldChanges();
                caretPolicy();
                sharedSorter();
                nullAttributes();
                treeScrollTimer();
                removedTreePaths();
                zoneLayout(true);
                zoneLayout(false);
                nullableHtmlFont();
                motifTitle();
                unallocatedViews();
                labelPaint();
                labelSubmit();
                workerNotifications();
            } catch (Exception e) {
                throw new RuntimeException(e);
            }
        });
        SwingUtilities.invokeAndWait(() -> checkURLs(urls));
        System.out.println("PASS Swing regressions");
    }
}
