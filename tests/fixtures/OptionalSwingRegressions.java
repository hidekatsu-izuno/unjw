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

    // JDK-4408424, JDK-6559105
    static void headerState() {
        JTable table = new JTable(1, 3);
        var header = table.getTableHeader();
        header.setSize(225, 24);
        table.setSize(225, 60);
        var child = header.getAccessibleContext().getAccessibleChild(1)
                .getAccessibleContext().getAccessibleComponent();
        Rectangle expected = header.getHeaderRect(1);
        if (!expected.equals(child.getBounds()) || !expected.getLocation().equals(child.getLocation())
                || !expected.getSize().equals(child.getSize()))
            throw new AssertionError("accessible column bounds");
        header.setCursor(java.awt.Cursor.getPredefinedCursor(java.awt.Cursor.HAND_CURSOR));
        header.dispatchEvent(new MouseEvent(header, MouseEvent.MOUSE_MOVED, 1, 0, 74, 8, 0, false));
        header.updateUI();
        if (header.getCursor().getType() != java.awt.Cursor.HAND_CURSOR)
            throw new AssertionError("stale resize cursor");
    }

    // JDK-4406598
    static void inheritedBackground() throws Exception {
        DefaultStyledDocument doc = new DefaultStyledDocument();
        Style base = doc.addStyle("base", null);
        Style child = doc.addStyle("child", base);
        StyleConstants.setBackground(base, java.awt.Color.BLUE);
        doc.insertString(0, "abc", child);
        var view = new LabelView(doc.getCharacterElement(0));
        if (!java.awt.Color.BLUE.equals(view.getBackground()))
            throw new AssertionError("inherited background " + view.getBackground());
    }

    // JDK-4988885
    static void copyBreaks() throws Exception {
        JEditorPane editor = new JEditorPane("text/html", "<p>prefix a<br>b<br><br>c suffix</p>");
        Document doc = editor.getDocument();
        String text = doc.getText(0, doc.getLength());
        editor.select(text.indexOf('a'), text.indexOf('c') + 1);
        Clipboard clip = new Clipboard("breaks");
        editor.getTransferHandler().exportToClipboard(editor, clip, TransferHandler.COPY);
        Object copy = clip.getData(DataFlavor.stringFlavor);
        if (!"a\nb\n\nc".equals(copy)) throw new AssertionError("BR " + copy);
    }

    // JDK-6534844, JDK-6962696
    static void nimbusLayout() throws Exception {
        var original = UIManager.getLookAndFeel();
        try {
            UIManager.setLookAndFeel(new javax.swing.plaf.nimbus.NimbusLookAndFeel());
            JToolBar bar = new JToolBar();
            JButton first = new JButton("1"), second = new JButton("2");
            bar.add(first);
            bar.add(second);
            var thumb = javax.swing.plaf.basic.BasicScrollBarUI.class.getDeclaredMethod("getThumbBounds");
            thumb.setAccessible(true);
            for (int axis : new int[]{JScrollBar.HORIZONTAL, JScrollBar.VERTICAL}) {
                JScrollBar sb = new JScrollBar(axis, 0, 100, 0, 100);
                sb.setSize(axis == JScrollBar.HORIZONTAL ? 1600 : 20,
                           axis == JScrollBar.HORIZONTAL ? 20 : 1600);
                sb.doLayout();
                if (!((Rectangle)thumb.invoke(sb.getUI())).isEmpty())
                    throw new AssertionError("unnecessary thumb");
                sb.setVisibleAmount(10);
                sb.doLayout();
                if (((Rectangle)thumb.invoke(sb.getUI())).isEmpty())
                    throw new AssertionError("missing thumb");
            }
            UIManager.setLookAndFeel(new javax.swing.plaf.metal.MetalLookAndFeel());
            SwingUtilities.updateComponentTreeUI(bar);
            bar.setOrientation(JToolBar.VERTICAL);
            bar.setSize(100, 200);
            bar.doLayout();
            if (second.getY() < first.getY() + first.getHeight())
                throw new AssertionError("toolbar orientation");
        } finally {
            UIManager.setLookAndFeel(original);
        }
    }

    // JDK-6206391
    static void closedOnce() throws Exception {
        for (int action = 0; action < 3; action++) {
            var frame = new JInternalFrame();
            int[] count = {0};
            frame.addInternalFrameListener(new javax.swing.event.InternalFrameAdapter() {
                public void internalFrameClosed(javax.swing.event.InternalFrameEvent e) {
                    count[0]++;
                }
            });
            if (action == 0) frame.dispose();
            if (action == 1) frame.setClosed(true);
            if (action == 2) frame.doDefaultCloseAction();
            frame.dispose();
            if (count[0] != 1) throw new AssertionError("closed " + action + "/" + count[0]);
            frame.setClosed(false);
            frame.dispose();
            if (count[0] != 2) throw new AssertionError("reopened " + action);
        }
    }

    // JDK-4876245
    static void cellAlign() throws Exception {
        JEditorPane pane = new JEditorPane("text/html", "<html><head><style>td.a {vertical-align:top}"
                + "td.b {vertical-align:bottom}</style></head><body><table><tr>"
                + "<td class='a'>A</td><td valign='top'>B</td><td class='b'>C</td>"
                + "<td valign='bottom'>D</td><td>x<br>y<br>z</td></tr></table></body></html>");
        pane.setSize(500, 300);
        String text = pane.getDocument().getText(0, pane.getDocument().getLength());
        double[] ys = new double[4];
        for (int i = 0; i < ys.length; i++)
            ys[i] = pane.modelToView2D(text.indexOf('A' + i)).getY();
        if (ys[0] != ys[1] || ys[2] != ys[3] || ys[0] >= ys[2])
            throw new AssertionError("cell alignment " + java.util.Arrays.toString(ys));
    }

    // JDK-6466044
    static void frameMargins() throws Exception {
        Class<?> type = Class.forName("javax.swing.text.html.FrameView");
        var ctor = type.getDeclaredConstructor(Element.class);
        var field = type.getDeclaredField("htmlPane");
        var margin = type.getDeclaredMethod("setMargin");
        ctor.setAccessible(true);
        field.setAccessible(true);
        margin.setAccessible(true);
        for (var attr : new HTML.Attribute[]{HTML.Attribute.MARGINWIDTH, HTML.Attribute.MARGINHEIGHT}) {
            var doc = new DefaultStyledDocument();
            var attrs = new SimpleAttributeSet();
            attrs.addAttribute(attr, "0");
            doc.insertString(0, "x", attrs);
            var frame = ctor.newInstance(doc.getCharacterElement(0));
            var pane = new JEditorPane();
            pane.setMargin(new java.awt.Insets(1, 2, 3, 4));
            field.set(frame, pane);
            margin.invoke(frame);
            var expected = attr == HTML.Attribute.MARGINWIDTH
                    ? new java.awt.Insets(1, 0, 3, 0) : new java.awt.Insets(0, 2, 0, 4);
            if (!expected.equals(pane.getMargin())) throw new AssertionError("margin " + pane.getMargin());
        }
    }

    // JDK-4937160
    static void motifClose() throws Exception {
        var original = UIManager.getLookAndFeel();
        try {
            UIManager.setLookAndFeel("com.sun.java.swing.plaf.motif.MotifLookAndFeel");
            JInternalFrame frame = new JInternalFrame("frame", true, true);
            var title = ((javax.swing.plaf.basic.BasicInternalFrameUI)frame.getUI()).getNorthPane();
            var button = java.util.Arrays.stream(title.getComponents())
                    .filter(c -> c.getClass().getName().endsWith("$SystemButton")).findFirst().orElseThrow();
            for (int key : new int[]{MouseEvent.BUTTON3, MouseEvent.BUTTON1}) {
                var press = new MouseEvent(button, MouseEvent.MOUSE_PRESSED, 1L, 0, 2, 2, 2, false, key);
                for (var listener : button.getMouseListeners())
                    if (listener.getClass().getName().contains("MotifInternalFrameTitlePane"))
                        listener.mousePressed(press);
                if (frame.isClosed() != (key == MouseEvent.BUTTON1))
                    throw new AssertionError("Motif button " + key);
            }
        } finally {
            UIManager.setLookAndFeel(original);
        }
    }

    // JDK-4861977
    static void scrolledDialog() {
        JDesktopPane desktop = new JDesktopPane();
        JViewport viewport = new JViewport();
        viewport.setSize(560, 320);
        viewport.setView(desktop);
        desktop.setSize(2000, 1500);
        viewport.setViewPosition(new Point(1200, 940));
        var dialog = new JOptionPane("message").createInternalFrame(desktop, "question");
        if (!desktop.getVisibleRect().contains(dialog.getBounds()))
            throw new AssertionError("dialog outside viewport " + dialog.getBounds());
        dialog.dispose();
    }

    // JDK-6487103
    static void tallTabs() {
        for (int side : new int[]{JTabbedPane.LEFT, JTabbedPane.RIGHT}) {
            var tabs = new JTabbedPane(side);
            tabs.setUI(new javax.swing.plaf.metal.MetalTabbedPaneUI());
            var icon = new ImageIcon(new BufferedImage(8, 120, 2));
            for (int i = 0; i < 3; i++) tabs.addTab("", icon, new JPanel());
            tabs.setSize(480, 160);
            tabs.doLayout();
            int x = tabs.getBoundsAt(0).x, y = tabs.getBoundsAt(1).x;
            if ((side == JTabbedPane.LEFT ? x - y : y - x) <= 0)
                throw new AssertionError("tab runs " + side + " " + x + " " + y);
        }
    }

    // JDK-4930166
    static void resizeBorder() {
        class Frame extends JInternalFrame {
            int requests;
            public void repaint(long t, int x, int y, int w, int h) { requests++; }
        }
        var frame = new Frame();
        frame.setSize(200, 100);
        frame.requests = 0;
        frame.setResizable(true);
        if (frame.requests == 0) throw new AssertionError("stale resize border");
    }

    // JDK-6525624
    static void fontFamily() {
        JTextPane pane = new JTextPane();
        var font = new java.awt.Font("Dialog.bold", java.awt.Font.BOLD, 15);
        pane.setFont(font);
        Style style = pane.getStyledDocument().getStyle(StyleContext.DEFAULT_STYLE);
        if (!font.getFamily().equals(StyleConstants.getFontFamily(style)))
            throw new AssertionError("font family " + StyleConstants.getFontFamily(style));
    }

    // JDK-8364394
    static void saveName() {
        for (int mode : new int[]{JFileChooser.FILES_ONLY, JFileChooser.FILES_AND_DIRECTORIES}) {
            JFileChooser chooser = new JFileChooser();
            chooser.setDialogType(JFileChooser.SAVE_DIALOG);
            var ui = (javax.swing.plaf.metal.MetalFileChooserUI)chooser.getUI();
            chooser.setFileSelectionMode(JFileChooser.DIRECTORIES_ONLY);
            ui.setFileName("new.txt");
            chooser.setFileSelectionMode(mode);
            if (!"new.txt".equals(ui.getFileName())) throw new AssertionError("lost name " + mode);
            chooser.setFileSelectionMode(JFileChooser.DIRECTORIES_ONLY);
            chooser.setFileSelectionMode(mode);
            if (!ui.getFileName().isEmpty()) throw new AssertionError("stale folder " + mode);
        }
    }

    static JComboBox<?> findFilters(java.awt.Container parent) {
        for (var child : parent.getComponents()) {
            if (child instanceof JComboBox<?> box && box.getItemCount() > 0
                    && box.getItemAt(0) instanceof javax.swing.filechooser.FileFilter) return box;
            if (child instanceof java.awt.Container container) {
                var found = findFilters(container);
                if (found != null) return found;
            }
        }
        return null;
    }

    // JDK-6921677
    static void filterKeys() throws Exception {
        var original = UIManager.getLookAndFeel();
        try {
            for (var laf : new LookAndFeel[]{new javax.swing.plaf.metal.MetalLookAndFeel(),
                                             new javax.swing.plaf.nimbus.NimbusLookAndFeel()}) {
                UIManager.setLookAndFeel(laf);
                JFileChooser chooser = new JFileChooser();
                var zip = new javax.swing.filechooser.FileNameExtensionFilter("Zip", "zip");
                var zoo = new javax.swing.filechooser.FileNameExtensionFilter("Zoo", "zoo");
                chooser.addChoosableFileFilter(zip);
                chooser.addChoosableFileFilter(zoo);
                var box = findFilters(chooser);
                for (var expected : new Object[]{zip, zoo, zip}) {
                    if (box == null || !box.selectWithKeyChar('z') || chooser.getFileFilter() != expected)
                        throw new AssertionError("filter key " + laf.getName());
                }
            }
        } finally {
            UIManager.setLookAndFeel(original);
        }
    }

    // JDK-6751900
    static void toolbarDelegate() throws Exception {
        var original = UIManager.getLookAndFeel();
        try {
            UIManager.setLookAndFeel(new javax.swing.plaf.nimbus.NimbusLookAndFeel());
            var bar = new JToolBar();
            var button = new JButton("tool");
            bar.add(button);
            bar.setUI(new javax.swing.plaf.basic.BasicToolBarUI());
            bar.setSize(200, 60);
            bar.doLayout();
            if (bar.getLayout() == null || button.getWidth() == 0)
                throw new AssertionError("missing toolbar layout");
        } finally {
            UIManager.setLookAndFeel(original);
        }
    }

    // JDK-8398684
    static void ordinaryMaps() {
        JButton button = new JButton();
        int condition = JComponent.WHEN_IN_FOCUSED_WINDOW;
        var userInput = new ComponentInputMap(button);
        var userActions = new ActionMap();
        button.getInputMap(condition).setParent(userInput);
        button.getActionMap().setParent(userActions);
        var input = new ComponentInputMap(button);
        var actions = new ActionMap();
        input.put(KeyStroke.getKeyStroke("ENTER"), "run");
        actions.put("run", new AbstractAction() {
            public void actionPerformed(java.awt.event.ActionEvent e) {}
        });
        SwingUtilities.replaceUIInputMap(button, condition, input);
        SwingUtilities.replaceUIActionMap(button, actions);
        if (SwingUtilities.getUIInputMap(button, condition) != input ||
                SwingUtilities.getUIActionMap(button) != actions)
            throw new AssertionError("missing UI maps");
        SwingUtilities.replaceUIInputMap(button, condition, null);
        SwingUtilities.replaceUIActionMap(button, null);
        if (button.getInputMap(condition).getParent() != userInput || userInput.getParent() != null ||
                button.getActionMap().getParent() != userActions || userActions.getParent() != null)
            throw new AssertionError("map removal");
    }

    // JDK-5099568
    static void disabledCaret() {
        JSpinner spinner = new JSpinner(new SpinnerNumberModel(12345, 0, 99999, 1));
        var field = ((JSpinner.DefaultEditor)spinner.getEditor()).getTextField();
        field.setSize(150, 25);
        spinner.setEnabled(false);
        field.setCaretPosition(0);
        var caret = (DefaultCaret)field.getCaret();
        MouseEvent press = new MouseEvent(field, MouseEvent.MOUSE_PRESSED, 1L,
                MouseEvent.BUTTON1_DOWN_MASK, 148, 12, 1, false, MouseEvent.BUTTON1);
        caret.mousePressed(press);
        caret.mouseDragged(new MouseEvent(field, MouseEvent.MOUSE_DRAGGED, 2L,
                MouseEvent.BUTTON1_DOWN_MASK, 147, 12, 0, false, MouseEvent.NOBUTTON));
        if (caret.getDot() != 0 || caret.getMark() != 0)
            throw new AssertionError("disabled spinner caret");
        spinner.setEnabled(true);
        caret.mousePressed(press);
        if (caret.getDot() == 0) throw new AssertionError("enabled spinner caret");
    }

    // JDK-6511135
    static void failedComboWrite() throws Exception {
        JComboBox<String> box = new JComboBox<>(new String[]{"one", "two"});
        box.setEditor(new javax.swing.plaf.basic.BasicComboBoxEditor());
        box.setSize(180, 30);
        box.doLayout();
        int children = box.getComponentCount();
        try (var out = new java.io.ObjectOutputStream(new java.io.ByteArrayOutputStream())) {
            out.writeObject(box);
            throw new AssertionError("editor unexpectedly serialized");
        } catch (java.io.NotSerializableException expected) {}
        if (children == 0 || children != box.getComponentCount())
            throw new AssertionError("lost combo delegate");
        var g = new BufferedImage(180, 30, 2).createGraphics();
        box.paint(g);
        g.dispose();
    }

    // JDK-6459120, JDK-4422795
    static void overlappingLayers() {
        var pane = new JLayeredPane();
        for (Integer layer : new Integer[]{JLayeredPane.FRAME_CONTENT_LAYER, JLayeredPane.DEFAULT_LAYER}) {
            var button = new JButton();
            button.setBounds(0, 0, 60, 40);
            pane.add(button, layer);
        }
        if (pane.isOptimizedDrawingEnabled()) throw new AssertionError("overlapping layers");
        var border = new javax.swing.plaf.metal.MetalBorders.TableHeaderBorder();
        if (!(border instanceof javax.swing.plaf.UIResource)
                || border.getBorderInsets(new JLabel()).right < 1)
            throw new AssertionError("header border");
    }

    // JDK-6719550, JDK-6780500
    static void nimbusButtons() throws Exception {
        var original = UIManager.getLookAndFeel();
        try {
            UIManager.setLookAndFeel(new javax.swing.plaf.nimbus.NimbusLookAndFeel());
            var html = new JButton("<html><u>test</u>");
            if (html.getBaseline(160, 40) < 0 || html.getBaseline(10, 10) != -1)
                throw new AssertionError("button baseline");
            var bar = new JToolBar();
            var button = new JButton("ToolBar Button");
            bar.add(button);
            SwingUtilities.updateComponentTreeUI(bar);
            button.setSize(220, 38);
            int[][] pixels = new int[2][];
            for (int i = 0; i < 2; i++) {
                button.setEnabled(i == 0);
                var image = new BufferedImage(220, 38, BufferedImage.TYPE_INT_ARGB);
                var g = image.createGraphics();
                button.paint(g);
                g.dispose();
                pixels[i] = image.getRGB(0, 0, 220, 38, null, 0, 220);
            }
            if (java.util.Arrays.equals(pixels[0], pixels[1]))
                throw new AssertionError("disabled toolbar button");
        } finally {
            UIManager.setLookAndFeel(original);
        }
    }

    static JTextPane htmlFixture(String source) {
        JTextPane pane = new JTextPane();
        pane.setEditorKit(new javax.swing.text.html.HTMLEditorKit());
        pane.setText(source);
        pane.setSize(540, 240);
        return pane;
    }

    static int htmlOffset(JTextComponent pane, String needle) throws BadLocationException {
        Document doc = pane.getDocument();
        int start = doc.getText(0, doc.getLength()).indexOf(needle);
        if (start < 0) throw new AssertionError("Missing " + needle);
        return start;
    }

    // JDK-6436038, JDK-6540255
    static void htmlParagraphAlignment() throws Exception {
        JTextPane pane = htmlFixture("<p style='text-align:right'>First</p><p align='right'>Second</p>");
        for (int round = 0; round < 2; round++) {
            for (String word : new String[]{"First", "Second"}) {
                pane.setCaretPosition(htmlOffset(pane, word));
                if (StyleConstants.getAlignment(pane.getParagraphAttributes()) != StyleConstants.ALIGN_RIGHT)
                    throw new AssertionError("Paragraph " + word + " on read " + round);
            }
            if (round == 0) pane = htmlFixture(pane.getText());
        }
        var changed = new SimpleAttributeSet();
        StyleConstants.setAlignment(changed, StyleConstants.ALIGN_CENTER);
        pane.setParagraphAttributes(changed, false);
        JTextPane saved = htmlFixture(pane.getText());
        saved.setCaretPosition(htmlOffset(saved, "Second"));
        if (StyleConstants.getAlignment(saved.getParagraphAttributes()) != StyleConstants.ALIGN_CENTER)
            throw new AssertionError("Stale paragraph alignment " + pane.getText());
    }

    static BufferedImage paintHtmlFixture(JTextComponent pane) {
        BufferedImage image = new BufferedImage(pane.getWidth(), pane.getHeight(), BufferedImage.TYPE_INT_RGB);
        Graphics2D g = image.createGraphics();
        try {
            g.setClip(0, 0, pane.getWidth(), pane.getHeight());
            g.setColor(java.awt.Color.WHITE);
            g.fillRect(0, 0, pane.getWidth(), pane.getHeight());
            pane.paint(g);
        } finally {
            g.dispose();
        }
        return image;
    }

    // JDK-6518339
    static void htmlRowspan() throws Exception {
        int baseline = 0;
        for (String color : new String[]{"", "bgcolor='red'"}) {
            JTextPane pane = htmlFixture("<table><tr bgcolor='yellow'><td>One</td><td rowspan='2'>Second col</td>"
                    + "<td>Third</td></tr><tr " + color + "><td>Two</td><td>Third</td></tr></table>");
            BufferedImage image = paintHtmlFixture(pane);
            int i = htmlOffset(pane, "Second col");
            Rectangle bounds = pane.modelToView2D(i).createUnion(pane.modelToView2D(i + 10)).getBounds();
            int ink = 0;
            for (int y = bounds.y; y < bounds.y + bounds.height; y++) {
                for (int x = bounds.x; x < bounds.x + bounds.width; x++) {
                    int rgb = image.getRGB(x, y);
                    if (((rgb >>> 16) & 255) < 100) ink++;
                    if ((rgb & 0xffffff) == 0xff0000) throw new AssertionError("Row background crossed cell");
                }
            }
            if (color.isEmpty()) baseline = ink;
            if (ink == 0 || ink != baseline) throw new AssertionError("Rowspan text " + ink + " vs " + baseline);
        }
    }

    // JDK-8180402
    static void htmlTableAlignment() throws Exception {
        double[] x = new double[3];
        String right = " style='text-align:right'";
        for (int i = 0; i < x.length; i++) {
            JTextPane pane = htmlFixture("<center><table border='1'" + (i == 1 ? right : "") + ">"
                    + "<tr><th>Wide column header</th></tr><tr><td" + (i == 2 ? right : "")
                    + ">X</td></tr></table></center>");
            paintHtmlFixture(pane);
            x[i] = pane.modelToView2D(htmlOffset(pane, "X")).getX();
        }
        if (x[2] - x[0] < 5 || Math.abs(x[1] - x[2]) > 2)
            throw new AssertionError("Table text positions " + java.util.Arrays.toString(x));
    }

    // JDK-6550721
    static void htmlRtlPre() {
        JEditorPane pane = new JEditorPane("text/html", "<html><body><pre>First    line\n  Second line</pre></body></html>");
        pane.applyComponentOrientation(java.awt.ComponentOrientation.RIGHT_TO_LEFT);
        pane.setEditable(false);
        pane.setBorder(null);
        pane.setForeground(java.awt.Color.BLACK);
        pane.setBackground(java.awt.Color.WHITE);
        pane.setSize(400, 180);
        BufferedImage image = paintHtmlFixture(pane);
        for (int y = 0; y < image.getHeight(); y++) {
            for (int x = 0; x < image.getWidth(); x++) {
                if ((image.getRGB(x, y) & 255) < 100) return;
            }
        }
        throw new AssertionError("Missing preformatted text in RTL pane");
    }

    // JDK-6194375
    static int bidiSecondLine(JTextArea area, boolean words, int width) throws Exception {
        area.setWrapStyleWord(words);
        area.setSize(width, 300);
        double top = area.modelToView2D(0).getY();
        for (int i = 1; i < area.getDocument().getLength(); i++) {
            if (area.modelToView2D(i).getY() > top) return i;
        }
        throw new AssertionError("No wrapped line at width " + width);
    }

    static void bidiAreaWrap() throws Exception {
        String text = "alef-\u0627- abcde fghij klmno pqrst uvwxy z\n\n";
        JTextArea area = new JTextArea(text);
        area.setFont(new java.awt.Font(java.awt.Font.MONOSPACED, java.awt.Font.PLAIN, 14));
        area.setLineWrap(true);
        for (int width = 75; width <= 145; width += 5) {
            int word = bidiSecondLine(area, true, width);
            int character = bidiSecondLine(area, false, width);
            if (character > word && Character.isWhitespace(text.charAt(word - 1))
                    && !Character.isWhitespace(text.charAt(character - 1))) return;
        }
        throw new AssertionError("Character wrapping still uses word breaks in bidirectional text");
    }

    // JDK-6194377
    static void bidiAreaTab() throws Exception {
        String text = "alef-\u0627-abcdefghijklmnopqrstuvwxyz";
        int previous = new JTextArea(text + "\n\n").getPreferredSize().width;
        for (String prefix : new String[]{"\t", "\t\t"}) {
            JTextArea area = new JTextArea(prefix + text + "\n\n");
            area.setSize(area.getPreferredSize());
            double end = area.modelToView2D(prefix.length() + text.length()).getX();
            if (area.getWidth() <= previous || end > area.getWidth())
                throw new AssertionError("Tab width " + area.getWidth() + ", text ends at " + end);
            previous = area.getWidth();
        }
    }

    // JDK-4760086
    static void maskHome() throws Exception {
        var mask = new MaskFormatter("(###) ###-####");
        var field = new JFormattedTextField(mask);
        field.setSize(240, 40);
        var graphics = new BufferedImage(240, 40, BufferedImage.TYPE_INT_RGB).createGraphics();
        try {
            field.paint(graphics);
        } finally {
            graphics.dispose();
        }
        field.setCaretPosition(5);
        String home = DefaultEditorKit.beginLineAction;
        var event = new java.awt.event.ActionEvent(field, java.awt.event.ActionEvent.ACTION_PERFORMED, home);
        field.getActionMap().get(home).actionPerformed(event);
        if (field.getCaretPosition() != 1) throw new AssertionError("Masked Home " + field.getCaretPosition());
        field.selectAll();
        if (!field.getText().equals(field.getSelectedText())) throw new AssertionError("Masked selectAll");
        mask.setAllowsInvalid(true);
        field.getActionMap().get(home).actionPerformed(event);
        if (field.getCaretPosition() != 0) throw new AssertionError("Unrestricted Home");
    }

    // JDK-6578038 and JDK-6514135
    static void styledInputChanges() throws Exception {
        var pane = new JTextPane();
        pane.setText("Hello World!");
        var old = pane.getStyledDocument();
        var bold = new SimpleAttributeSet();
        StyleConstants.setBold(bold, true);
        pane.setCaretPosition(3);
        old.setCharacterAttributes(0, old.getLength() + 1, bold, true);
        if (!StyleConstants.isBold(pane.getInputAttributes()))
            throw new AssertionError("Current run changed in place");
        pane.setCaretPosition(6);
        pane.replaceSelection("X");
        if (!StyleConstants.isBold(old.getCharacterElement(6).getAttributes()))
            throw new AssertionError("Inserted character lost bold");
        pane.setStyledDocument(new DefaultStyledDocument());
        if (StyleConstants.isBold(pane.getInputAttributes()))
            throw new AssertionError("Stale input attributes");
        old.setCharacterAttributes(0, old.getLength(), bold, true);
        pane.setText("plain");
        if (StyleConstants.isBold(pane.getStyledDocument().getCharacterElement(2).getAttributes()))
            throw new AssertionError("New document inherited bold");
    }

    // JDK-6625663, JDK-6592461
    static void tableSortedRepaint() {
        class Spy extends JTable {
            List<Rectangle> dirty;
            Spy(DefaultTableModel m) { super(m); }
            public void repaint(long tm, int x, int y, int w, int h) {
                if (dirty != null) dirty.add(new Rectangle(x, y, w, h));
                super.repaint(tm, x, y, w, h);
            }
        }
        DefaultTableModel model = new DefaultTableModel(
                new Object[][]{{"AMZN", "A"}, {"GOOG", "B"}, {"IBM", "C"}}, new String[]{"symbol", "id"});
        Spy table = new Spy(model);
        var sorter = new TableRowSorter<>(model);
        sorter.setSortsOnUpdates(true);
        table.setRowSorter(sorter);
        sorter.toggleSortOrder(0);
        table.setSize(300, 100);
        table.doLayout();
        table.dirty = new ArrayList<>();
        table.setValueAt("YHOO", 0, 0);
        if (!"GOOG".equals(table.getValueAt(0, 0)) || !"A".equals(table.getValueAt(2, 1)))
            throw new AssertionError("sorted view did not move");
        for (int row = 0; row < 3; row++) {
            for (int col = 0; col < 2; col++) {
                Rectangle r = table.getCellRect(row, col, false);
                if (table.dirty.stream().noneMatch(d -> d.contains(r.getCenterX(), r.getCenterY())))
                    throw new AssertionError("missing repaint " + row + "," + col + " " + table.dirty);
            }
        }
        sorter.setSortsOnUpdates(false);
        table.dirty.clear();
        model.setValueAt("changed", 1, 1);
        Rectangle r = table.getCellRect(0, 1, false);
        if (table.dirty.stream().noneMatch(d -> d.contains(r.getCenterX(), r.getCenterY())))
            throw new AssertionError("missing repaint without reordering");
    }

    // JDK-6236158
    static void tableMovedEditor() {
        for (boolean sorted : new boolean[]{false, true}) {
            DefaultTableModel m = new DefaultTableModel(
                    new Object[][]{{"B"}, {"A"}, {"C"}, {"D"}}, new String[]{"x"});
            JTable t = new JTable(m);
            if (sorted) {
                t.setAutoCreateRowSorter(true);
                t.getRowSorter().toggleSortOrder(0);
            }
            if (!t.editCellAt(t.convertRowIndexToView(1), 0)) throw new AssertionError("start move edit");
            ((JTextField)t.getEditorComponent()).setText("pending");
            m.fireTableRowsUpdated(0, 3);
            m.moveRow(2, 2, 3);
            if (!t.isEditing()) throw new AssertionError("unrelated row update cancelled edit");
            m.moveRow(0, 0, 2);
            if (t.isEditing() || !"A".equals(m.getValueAt(0, 0)) || !"D".equals(m.getValueAt(1, 0)))
                throw new AssertionError("stale editor on displaced row, sorted=" + sorted);
        }
    }

    // JDK-6333197
    static void tableCellDirection() {
        JTable t = new JTable(new DefaultTableModel(new Object[][]{{10, "abc"}}, new String[]{"n", "s"}) {
            public Class<?> getColumnClass(int c) { return c == 0 ? Integer.class : Object.class; }
        });
        for (var dir : new java.awt.ComponentOrientation[]{java.awt.ComponentOrientation.RIGHT_TO_LEFT,
                java.awt.ComponentOrientation.LEFT_TO_RIGHT}) {
            t.applyComponentOrientation(dir);
            for (int c = 0; c < 2; c++) {
                int alignment = c == 0 ? SwingConstants.TRAILING : SwingConstants.LEADING;
                JLabel label = (JLabel)t.prepareRenderer(t.getCellRenderer(0, c), 0, c);
                if (label.getComponentOrientation() != dir || label.getHorizontalAlignment() != alignment)
                    throw new AssertionError("table renderer orientation " + c);
                if (!t.editCellAt(0, c)) throw new AssertionError("start direction edit");
                JTextField field = (JTextField)t.getEditorComponent();
                if (field.getComponentOrientation() != dir || field.getHorizontalAlignment() != alignment)
                    throw new AssertionError("table editor orientation " + c);
                t.getCellEditor().cancelCellEditing();
            }
        }
    }

    // JDK-6348509
    static void tableDecimalEditor() {
        var category = java.util.Locale.Category.FORMAT;
        var old = java.util.Locale.getDefault(category);
        try {
            java.util.Locale.setDefault(category, java.util.Locale.GERMAN);
            Double exact = 1.2345678901234567e-18;
            JTable t = new JTable(new DefaultTableModel(new Object[][]{{1.5f, exact, "a,b"}},
                    new String[]{"float", "double", "text"}) {
                public Class<?> getColumnClass(int c) { return getValueAt(0, c).getClass(); }
            });
            if (!"1,5".equals(((JLabel)t.prepareRenderer(t.getCellRenderer(0, 0), 0, 0)).getText()))
                throw new AssertionError("decimal renderer");
            if (!t.editCellAt(0, 0)) throw new AssertionError("start decimal edit");
            JTextField field = (JTextField)t.getEditorComponent();
            if (!"1,5".equals(field.getText())) throw new AssertionError("decimal editor " + field.getText());
            field.setText("2,5x");
            if (t.getCellEditor().stopCellEditing()) throw new AssertionError("accepted invalid decimal");
            field.setText("2,5");
            if (!t.getCellEditor().stopCellEditing() || !Float.valueOf(2.5f).equals(t.getValueAt(0, 0)))
                throw new AssertionError("decimal comma commit");
            if (!t.editCellAt(0, 1) || !t.getCellEditor().stopCellEditing() || !exact.equals(t.getValueAt(0, 1)))
                throw new AssertionError("double precision lost");
            if (!t.editCellAt(0, 2) || !t.getCellEditor().stopCellEditing() || !"a,b".equals(t.getValueAt(0, 2)))
                throw new AssertionError("text changed during numeric conversion");
        } finally {
            java.util.Locale.setDefault(category, old);
        }
    }

    // JDK-4765334 and JDK-4674172
    static void reiconifyFrames() throws Exception {
        JDesktopPane desktop = new JDesktopPane();
        desktop.setDesktopManager(new DefaultDesktopManager());
        desktop.setSize(560, 320);
        JInternalFrame a = new JInternalFrame("A", true, true, true, true);
        JInternalFrame b = new JInternalFrame("B", true, true, true, true);
        for (JInternalFrame f : new JInternalFrame[]{a, b}) {
            f.setBounds(0, 0, 220, 120);
            desktop.add(f);
            f.setVisible(true);
            f.setIcon(true);
        }
        var first = a.getDesktopIcon();
        var second = b.getDesktopIcon();
        Rectangle old = first.getBounds();
        if (old.isEmpty() || second.getBounds().isEmpty() || old.intersects(second.getBounds()))
            throw new AssertionError("initial icon positions");
        a.setIcon(false);
        second.setLocation(old.getLocation());
        a.setIcon(true);
        if (first.getParent() != desktop || second.getParent() != desktop
                || first.getBounds().intersects(second.getBounds())
                || !second.getLocation().equals(old.getLocation())
                || !desktop.getBounds().contains(first.getBounds()))
            throw new AssertionError("occupied position reused");

        // A user's overlapping placement should keep the same order in its layer.
        JPanel palette = new JPanel();
        desktop.add(palette, JLayeredPane.PALETTE_LAYER);
        first.setLocation(second.getLocation());
        desktop.moveToFront(first);
        for (JInternalFrame f : new JInternalFrame[]{a, b}) {
            f.setIcon(false);
            f.setIcon(true);
            if (first.getParent() != desktop || second.getParent() != desktop
                    || !first.getLocation().equals(second.getLocation())
                    || desktop.getComponentZOrder(palette) >= desktop.getComponentZOrder(first)
                    || desktop.getComponentZOrder(first) >= desktop.getComponentZOrder(second))
                throw new AssertionError("overlapping icon order changed for " + f.getTitle());
        }
        first.setLocation(37, 45);
        a.setIcon(false);
        a.setIcon(true);
        if (!first.getLocation().equals(new Point(37, 45)))
            throw new AssertionError("free icon position lost");
    }

    // JDK-6741934
    static void formattedUndo() throws Exception {
        class Field extends JFormattedTextField {
            Field() throws ParseException {
                super(new MaskFormatter("(###)###-####"));
            }
            void focus(int id) {
                processFocusEvent(new java.awt.event.FocusEvent(this, id));
            }
        }
        var field = new Field();
        field.setFocusLostBehavior(JFormattedTextField.COMMIT);
        field.getCaret().setBlinkRate(0);
        field.setSize(240, 42);
        String empty = field.getText();
        var history = new javax.swing.undo.UndoManager();
        field.getDocument().addUndoableEditListener(history);
        try {
            field.focus(java.awt.event.FocusEvent.FOCUS_GAINED);
            if (history.canUndo()) throw new AssertionError("Focus created an edit");
            field.setCaretPosition(1);
            field.replaceSelection("1");
            String typed = field.getText();
            if (!typed.startsWith("(1")) throw new AssertionError("Missing first digit");
            field.focus(java.awt.event.FocusEvent.FOCUS_LOST);
            history.undo();
            if (history.canUndo() || !field.getText().equals(empty))
                throw new AssertionError("Undo left a partial mask: " + field.getText());
            history.redo();
            if (!field.getText().equals(typed)) throw new AssertionError("Redo lost mask");
            history.undo();
            field.focus(java.awt.event.FocusEvent.FOCUS_GAINED);
            field.setCaretPosition(1);
            field.replaceSelection("2");
            if (!field.getText().equals(typed.replace('1', '2')))
                throw new AssertionError("Could not edit after undo");
        } finally {
            field.getCaret().setVisible(false);
        }
    }

    // JDK-6355336
    static void maskInsertion() throws Exception {
        var mask = new MaskFormatter("****");
        mask.setOverwriteMode(false);
        var field = new JFormattedTextField(mask);
        field.setCaretPosition(0);
        field.replaceSelection("X");
        if (!"X   ".equals(field.getText())) throw new AssertionError("Empty mask insertion");
        field.setValue("abcd");
        field.setCaretPosition(1);
        field.replaceSelection("X");
        if (!"aXbc".equals(field.getText()) || field.getCaretPosition() != 2)
            throw new AssertionError("Full mask insertion: " + field.getText());
        mask.setOverwriteMode(true);
        field.setCaretPosition(1);
        field.replaceSelection("Y");
        if (!"aYbc".equals(field.getText())) throw new AssertionError("Overwrite");
        var digits = new MaskFormatter("##-##");
        digits.setOverwriteMode(false);
        digits.setPlaceholderCharacter('_');
        field = new JFormattedTextField(digits);
        field.setValue("12-34");
        field.setCaretPosition(1);
        field.replaceSelection("5");
        if (!"15-23".equals(field.getText()) || field.getCaretPosition() != 3)
            throw new AssertionError("Shift across literal: " + field.getText());
        field.select(1, 4);
        field.replaceSelection("6");
        if (!"16-3_".equals(field.getText())) throw new AssertionError("Replace selection");
        field.selectAll();
        field.replaceSelection("78-90");
        if (!"78-90".equals(field.getText())) throw new AssertionError("Paste with separator");
    }

    // JDK-5099610
    static void verticalWrapLastVisible() {
        class ClippedList extends JList<String> {
            Rectangle clip;
            ClippedList() {
                super(new String[]{"0","1","2","3","4","5","6","7","8","9"});
            }
            public Rectangle getVisibleRect() {
                return clip == null ? super.getVisibleRect() : new Rectangle(clip);
            }
        }
        var list = new ClippedList();
        list.setFixedCellWidth(40);
        list.setFixedCellHeight(20);
        list.setVisibleRowCount(4);
        list.setLayoutOrientation(JList.VERTICAL_WRAP);
        list.setSize(120, 80);
        for (var orientation : new java.awt.ComponentOrientation[]{
                java.awt.ComponentOrientation.LEFT_TO_RIGHT, java.awt.ComponentOrientation.RIGHT_TO_LEFT}) {
            list.setComponentOrientation(orientation);
            for (int width : new int[]{20, 60, 120}) {
                for (int x = 0; x <= 120 - width; x += 10) {
                    for (int y = 0; y <= 60; y += 10) {
                        list.clip = new Rectangle(x, y, width, 20);
                        int expected = -1;
                        for (int i = 0; i < list.getModel().getSize(); i++) {
                            if (list.clip.intersects(list.getCellBounds(i, i))) expected = i;
                        }
                        int actual = list.getLastVisibleIndex();
                        if (actual != expected)
                            throw new AssertionError(list.clip + " expected " + expected + ", got " + actual);
                    }
                }
            }
        }
    }

    // JDK-4673852
    static void breakBias() throws Exception {
        var pane = new JEditorPane("text/html", "<p>abcd</p>");
        pane.setSize(300, 140);
        var doc = (HTMLDocument)pane.getDocument();
        int pos = doc.getText(0, doc.getLength()).indexOf("cd");
        pane.setCaretPosition(pos);
        var kit = (javax.swing.text.html.HTMLEditorKit)pane.getEditorKit();
        kit.insertHTML(doc, pos, "<br>", 0, 0, HTML.Tag.BR);
        var caret = (DefaultCaret)pane.getCaret();
        if (caret.getDot() != pos + 1 || caret.getDotBias() != Position.Bias.Forward)
            throw new AssertionError("break bias " + caret.getDot() + " " + caret.getDotBias());
    }

    // JDK-6596621
    static void htmlAttributeReferences() throws Exception {
        var links = new ArrayList<String>();
        var parser = new javax.swing.text.html.parser.ParserDelegator();
        parser.parse(new StringReader("<a href='?a=1&Nu=2'>raw</a><a href='?a=1&amp;Nu=2'>escaped</a>"
                + "<a href='?a=1&Nu;=2'>entity</a>"), new javax.swing.text.html.HTMLEditorKit.ParserCallback() {
            public void handleStartTag(HTML.Tag t, MutableAttributeSet a, int pos) {
                if (t == HTML.Tag.A) links.add((String)a.getAttribute(HTML.Attribute.HREF));
            }
        }, true);
        if (!links.equals(List.of("?a=1&Nu=2", "?a=1&Nu=2", "?a=1\u039d=2")))
            throw new AssertionError("Reference preceding equals sign " + links);
    }

    // JDK-6524228
    static void preloadedStyledContent() throws Exception {
        GapContent content = new GapContent();
        content.insertString(0, "ABC");
        DefaultStyledDocument doc = new DefaultStyledDocument(content, new StyleContext());
        if (doc.getLength() != 3 || doc.getDefaultRootElement().getEndOffset() != 4
                || doc.getBidiRootElement().getEndOffset() != 4 || doc.getCharacterElement(2).getEndOffset() != 4)
            throw new AssertionError("Initial content outside element bounds");
        JTextPane expected = new JTextPane();
        expected.setText("ABC");
        if (new JTextPane(doc).getPreferredSize().width != expected.getPreferredSize().width)
            throw new AssertionError("Preloaded content width");
    }

    // JDK-4950344
    static void framesetWithoutImpliedBody() throws Exception {
        for (boolean fallback : new boolean[]{false, true}) {
            var tags = new ArrayList<HTML.Tag>();
            var parser = new javax.swing.text.html.parser.ParserDelegator();
            String source = "<html><head></head><frameset rows='50%,50%'><frame src='about:blank'>"
                    + "<frame src='about:blank'></frameset>" + (fallback ? "<body>Hello</body>" : "") + "</html>";
            parser.parse(new StringReader(source), new javax.swing.text.html.HTMLEditorKit.ParserCallback() {
                public void handleStartTag(HTML.Tag t, MutableAttributeSet a, int pos) {
                    if (t == HTML.Tag.BODY && a.isDefined(IMPLIED)) throw new AssertionError("Implied body");
                    tags.add(t);
                }
                public void handleSimpleTag(HTML.Tag t, MutableAttributeSet a, int pos) {
                    if (t == HTML.Tag.FRAME) tags.add(t);
                }
            }, true);
            var expected = new ArrayList<>(List.of(HTML.Tag.HTML, HTML.Tag.HEAD, HTML.Tag.FRAMESET,
                    HTML.Tag.FRAME, HTML.Tag.FRAME));
            if (fallback) expected.add(HTML.Tag.BODY);
            if (!tags.equals(expected)) throw new AssertionError("Frameset tags " + tags);
        }
    }

    // JDK-4484778
    static void htmlObjectParameters() throws Exception {
        var kit = new javax.swing.text.html.HTMLEditorKit();
        String source = "<html><body>An object<object classid='javax.swing.JLabel'>"
                + "<param name='text' value='MyText'><param name='name' value='A&amp;B'></object></body></html>";
        for (int round = 0; round < 2; round++) {
            var doc = (HTMLDocument)kit.createDefaultDocument();
            kit.read(new StringReader(source), doc, 0);
            var out = new java.io.StringWriter();
            kit.write(out, doc, 0, doc.getLength());
            source = out.toString().replaceAll("\\s+", " ");
            int start = source.indexOf("<object");
            int param = source.indexOf("<param", start);
            int second = source.indexOf("<param", param + 1);
            int end = source.indexOf("</object>", second);
            if (start < 0 || param < 0 || second < 0 || end < 0
                    || source.substring(start, param).contains("MyText")
                    || !source.substring(param, second).contains("MyText")
                    || !source.substring(second, end).contains("A&amp;B"))
                throw new AssertionError("Object parameters " + source);
        }
    }

    // JDK-8329849
    static void reflowHeight() throws Exception {
        JEditorPane p = new JEditorPane("text/html", "<div>prefix <strong style='font-size:30px'>bigtext1</strong> "
                + "<strong style='font-size:30px'>bigtext2</strong> suffix</div><p>Footer text</p>");
        p.setEditable(false);
        p.setCaret(null);
        String text = p.getDocument().getText(0, p.getDocument().getLength());
        boolean wrapped = false;
        for (int width = 650; width >= 175; width -= 3) {
            p.setSize(width, 300);
            var g = new BufferedImage(width, 300, 2).createGraphics();
            g.setClip(0, 0, width, 300);
            p.paint(g);
            g.dispose();
            var first = p.modelToView2D(text.indexOf("bigtext1"));
            var second = p.modelToView2D(text.indexOf("bigtext2"));
            if (second.getY() > first.getY()) {
                wrapped = true;
                if (p.modelToView2D(text.indexOf("Footer")).getY() < second.getMaxY())
                    throw new AssertionError("overlap after reflow " + width);
            }
        }
        if (!wrapped) throw new AssertionError("no wrap");
    }

    static void invokeHtmlAction(JTextPane pane, String key) {
        pane.getActionMap().get(key).actionPerformed(
                new java.awt.event.ActionEvent(pane, java.awt.event.ActionEvent.ACTION_PERFORMED, key));
    }

    // JDK-8288825
    static void wrappedHtmlBackspace() throws Exception {
        String[] pages = {"<div style='width:70px'>abcd efgh ijkl mnop qrst</div><p>ABC</p>",
                "<p>abcd efgh ijkl mnop qrst</p><span>ABC</span>",
                "<div>abcd efgh ijkl mnop qrst</div><p align='left' style='margin-top:0'>ABCD</p>"};
        for (int index = 0; index < pages.length; index++) {
            JTextPane pane = htmlFixture(pages[index]);
            pane.setSize(index == 0 ? 500 : 85, 300);
            pane.setCaretPosition(pane.getDocument().getLength());
            paintHtmlFixture(pane);
            for (int i = 0; i < 10; i++) {
                int expected = pane.getCaretPosition() - 1;
                invokeHtmlAction(pane, DefaultEditorKit.deletePrevCharAction);
                paintHtmlFixture(pane);
                if (pane.getDocument().getLength() != expected || pane.getCaretPosition() != expected
                        || pane.modelToView2D(expected) == null)
                    throw new AssertionError("Wrapped HTML after deletion " + index + "/" + i);
            }
        }
    }

    // JDK-6721081
    static void pasteTrailingBreaks() throws Exception {
        JEditorPane out = new JEditorPane(), in = new JEditorPane();
        out.setContentType("text/html");
        in.setContentType("text/html");
        Clipboard clip = new Clipboard("HTML lines");
        String[] words = {"Alpha", "Bravo", "Charlie", "Delta"};
        for (String word : words) {
            in.setText("<b>" + word + "</b> sent: <font size='2' color='black'>Hello!</font><br>");
            in.select(1, in.getDocument().getLength());
            in.getTransferHandler().exportToClipboard(in, clip, TransferHandler.MOVE);
            if (!out.getTransferHandler().importData(out, clip.getContents(null)))
                throw new AssertionError("Failed HTML import");
            out.setCaretPosition(out.getDocument().getLength());
        }
        out.setSize(480, 300);
        paintHtmlFixture(out);
        double prev = -1, spacing = 0;
        for (String word : words) {
            double y = out.modelToView2D(htmlOffset(out, word)).getY();
            if (prev >= 0) {
                if (y <= prev || spacing > 0 && Math.abs(y - prev - spacing) > 1)
                    throw new AssertionError("Inconsistent spacing at " + word + " " + spacing + "/" + (y-prev));
                spacing = y - prev;
            }
            prev = y;
        }
    }

    // JDK-6623965
    static void impliedParagraphBreak() throws Exception {
        JTextPane pane = htmlFixture("any text without paragraph <ul><li>any text inside a list</ul>");
        int pos = htmlOffset(pane, "paragraph") + "paragraph".length();
        pane.setCaretPosition(pos);
        invokeHtmlAction(pane, DefaultEditorKit.insertBreakAction);
        Document doc = pane.getDocument();
        String expected = doc.getText(0, doc.getLength());
        Document saved = htmlFixture(pane.getText()).getDocument();
        if (!expected.contains("paragraph\n\n") || !expected.equals(saved.getText(0, saved.getLength())))
            throw new AssertionError("Lost implied paragraph break " + pane.getText());
    }

    // JDK-5096555
    static void paragraphInPre() throws Exception {
        JTextPane pane = htmlFixture("111<pre>AAA<br>BBB<p>CCC</p>DDD<br>EEE</pre>222");
        pane.setForeground(java.awt.Color.BLACK);
        pane.setBackground(java.awt.Color.WHITE);
        BufferedImage im = paintHtmlFixture(pane);
        int prev = -1;
        for (String word : new String[]{"111","AAA","BBB","CCC","DDD","EEE","222"}) {
            int i = htmlOffset(pane, word);
            Rectangle b = pane.modelToView2D(i).createUnion(pane.modelToView2D(i+2)).getBounds();
            boolean ink = false;
            for (int y = b.y; y < b.y+b.height; y++)
                for (int x = b.x; x < b.x+b.width; x++)
                    if ((im.getRGB(x,y) & 255) < 128) ink = true;
            if (!ink || b.y <= prev) throw new AssertionError("PRE word " + word + " " + b);
            prev = b.y;
        }
    }

    // JDK-6296811
    static void htmlBackgroundHints() {
        String[] attrs = {"bgcolor='#00ff00'", "bgcolor='#00ff00' class='nav'",
                          "style='background-color:#ff0000' bgcolor='#00ff00' class='nav'"};
        int[] expected = {0x00ff00, 0x00008b, 0xff0000};
        for (int i = 0; i < attrs.length; i++) {
            JTextPane pane = htmlFixture("<html><head><style>.nav {background-color:#00008b;}</style></head>"
                    + "<body><table><tr><td " + attrs[i] + ">Tree</td></tr></table></body></html>");
            pane.setEditable(false);
            pane.setSize(260,100);
            BufferedImage im = paintHtmlFixture(pane);
            int count = 0;
            for (int y = 0; y < im.getHeight(); y++) for (int x = 0; x < im.getWidth(); x++)
                if ((im.getRGB(x, y) & 0xffffff) == expected[i]) count++;
            if (count < 10) throw new AssertionError("Background precedence " + attrs[i]);
        }
    }

    // JDK-6259279
    static void htmlObjectSpaces() throws Exception {
        for (String param : new String[]{"", "<param name='text' value='Go'>"}) {
            JTextPane pane = htmlFixture("Left   <object classid='javax.swing.JLabel'>" + param + "</object>   Right");
            HTMLDocument doc = (HTMLDocument)pane.getDocument();
            Element obj = doc.getCharacterElement(htmlOffset(pane, "Left") + 5);
            if (obj.getAttributes().getAttribute(StyleConstants.NameAttribute) != HTML.Tag.OBJECT
                    || obj.getEndOffset() + 1 != htmlOffset(pane, "Right")
                    || !" ".equals(doc.getText(obj.getEndOffset(), 1)))
                throw new AssertionError("Missing whitespace past OBJECT " + param);
        }
    }

    // JDK-4788058
    static void moveStyledIcon() throws Exception {
        JTextPane pane = new JTextPane();
        var icon = new ImageIcon(new BufferedImage(12, 12, BufferedImage.TYPE_INT_ARGB));
        pane.insertIcon(icon);
        pane.replaceSelection("Move");
        pane.select(0, 1);
        Clipboard board = new Clipboard("icon");
        TransferHandler handler = pane.getTransferHandler();
        handler.exportToClipboard(pane, board, TransferHandler.MOVE);
        var data = board.getContents(null);
        if (!" ".equals(data.getTransferData(DataFlavor.stringFlavor)))
            throw new AssertionError("Plain-text icon fallback changed");
        pane.setCaretPosition(pane.getDocument().getLength());
        if (!handler.importData(pane, data) || !"Move ".equals(pane.getText()) ||
                StyleConstants.getIcon(pane.getStyledDocument().getCharacterElement(4).getAttributes()) != icon)
            throw new AssertionError("Lost icon on local transfer");
    }

    // JDK-4817463
    static void adjacentEmbeddedComponents() throws Exception {
        JTextPane pane = new JTextPane();
        pane.setSize(400, 120);
        var doc = pane.getStyledDocument();
        var labels = new JLabel[]{new JLabel("first"), new JLabel("second")};
        var g = new BufferedImage(400, 120, BufferedImage.TYPE_INT_RGB).createGraphics();
        try {
            pane.paint(g);
            doc.insertString(0, "abcde", null);
            for (int i = 0; i < 2; i++) {
                int pos = doc.getLength();
                doc.insertString(pos, i == 0 ? "f" : "g", null);
                var attrs = new SimpleAttributeSet();
                StyleConstants.setComponent(attrs, labels[i]);
                doc.setCharacterAttributes(pos, 1, attrs, true);
                pane.doLayout();
                pane.paint(g);
            }
            for (JLabel label : labels) {
                if (!SwingUtilities.isDescendingFrom(label, pane) || label.getWidth() <= 0)
                    throw new AssertionError("Missing adjacent component " + label.getText());
            }
        } finally {
            g.dispose();
        }
    }

    // JDK-6491856 and JDK-6223727
    static void firstWrappedSize() throws Exception {
        for (int columns : new int[]{0, 10}) {
            JTextArea area = new JTextArea();
            area.setLineWrap(true);
            area.setWrapStyleWord(true);
            area.setEditable(columns == 0);
            area.setColumns(columns);
            area.setText(columns == 0
                    ? "Some Very Long Text that may require some wrapping to be done over more than one line"
                    : "The quick brown fox jumps over the lazy dog");
            var parent = new JPanel(new java.awt.BorderLayout());
            parent.add(area);
            var first = parent.getPreferredSize();
            parent.setSize(first);
            parent.doLayout();
            var bottom = area.modelToView2D(area.getDocument().getLength()).getMaxY();
            if (bottom > area.getHeight() || !first.equals(parent.getPreferredSize()))
                throw new AssertionError("Initial wrapped size " + first + ", text ends at " + bottom);
        }
    }

    // JDK-5007686
    static void plainEditorFontSize() {
        JEditorPane pane = new JEditorPane("text/plain", "Text width after size change");
        var original = pane.getFont();
        int initial = -1, previous = -1;
        for (int value : new int[]{18, 0, 6, 12, 18}) {
            pane.setFont(original.deriveFont((float)value));
            var size = pane.getPreferredSize();
            if (initial < 0) initial = size.width;
            else if (value > 0 && size.width <= previous)
                throw new AssertionError("Width did not grow at " + value + ": " + size);
            previous = size.width;
            pane.setSize(size);
            pane.doLayout();
        }
        if (previous != initial) throw new AssertionError("Font restored with stale width");
    }

    // JDK-6384834
    static void htmlLinkHighlights() throws Exception {
        var p = new JTextPane();
        p.setContentType("text/html");
        p.setEditable(false);
        p.setText("<a href='a'>One</a> text <a href='b'>Two</a> <a href='c'>Three</a>");
        p.setCaretPosition(0);
        p.setSize(400, 180);
        var h = p.getHighlighter();
        var user = h.addHighlight(1, 2, DefaultHighlighter.DefaultPainter);
        for (String key : new String[]{"next-link-action", "next-link-action", "previous-link-action"}) {
            p.getActionMap().get(key).actionPerformed(new java.awt.event.ActionEvent(p, 1, key));
            if (h.getHighlights().length != 2) throw new AssertionError("Link focus highlight count");
        }
        var kit = p.getEditorKit();
        var next = kit.createDefaultDocument();
        kit.read(new StringReader("<html><body><a href='d'>Next</a></body></html>"), next, 0);
        p.setDocument(next);
        if (h.getHighlights().length != 1 || h.getHighlights()[0] != user)
            throw new AssertionError("Only the navigation highlight should be removed");
        p.setCaretPosition(0);
        p.getActionMap().get("next-link-action").actionPerformed(new java.awt.event.ActionEvent(p, 1, ""));
        if (h.getHighlights().length != 2) throw new AssertionError("New document link not highlighted");
    }

    // JDK-5036141
    static void caretAfterInterruptedDrag() {
        JTextArea area = new JTextArea("one two");
        area.setSize(120, 50);
        int[] count = {0};
        area.addCaretListener(e -> count[0]++);
        for (var l : area.getMouseListeners()) {
            if (l instanceof javax.swing.event.CaretEvent)
                l.mousePressed(new MouseEvent(area, MouseEvent.MOUSE_PRESSED, 0, 0, 0, 0, 1, false, 1));
        }
        area.setCaretPosition(1);
        if (count[0] != 0) throw new AssertionError("Premature drag notification");
        for (var l : area.getFocusListeners())
            l.focusLost(new java.awt.event.FocusEvent(area, java.awt.event.FocusEvent.FOCUS_LOST));
        int before = count[0];
        area.setCaretPosition(4);
        if (count[0] != before + 1) throw new AssertionError("Caret notifications still suppressed");
    }

    static void editorEdges() throws Exception {
        // JDK-6307514
        JTextField field = new JTextField("Test\ud840\udc00");
        JPanel panel = new JPanel(new java.awt.BorderLayout());
        panel.add(field, java.awt.BorderLayout.NORTH);
        panel.setSize(300, 200);
        panel.doLayout();
        if (field.getHeight() < field.getFontMetrics(field.getFont()).getHeight())
            throw new AssertionError("Empty complex-text field");
        // JDK-6355566
        JTextArea area = new JTextArea("Hello world\u3400");
        area.setLocale(java.util.Locale.US);
        if (Utilities.getWordStart(area, 11) != 11 || Utilities.getWordEnd(area, 7) != 11)
            throw new AssertionError("Extension A word boundary");
        // JDK-8239907
        JEditorPane message = new JEditorPane("text/html", "<body bgcolor='#112233'>Message</body>");
        message.setEditable(false);
        message.setBorder(BorderFactory.createEmptyBorder());
        message.setSize(160, 40);
        if (paintHtmlFixture(message).getRGB(159, 8) != 0xff112233)
            throw new AssertionError("Read-only HTML background edge");
    }

    // JDK-6734172
    static void editableComboHeight() {
        var combo = new JComboBox<>(new String[]{"first", "second"});
        var field = new JTextField();
        field.setPreferredSize(new java.awt.Dimension(110, 45));
        combo.setEditor(new javax.swing.plaf.basic.BasicComboBoxEditor() {
            { editor = field; }
        });
        int closed = combo.getPreferredSize().height;
        combo.setEditable(true);
        int editing = combo.getPreferredSize().height;
        combo.addItem("third");
        if (editing < 45 || combo.getPreferredSize().height != editing)
            throw new AssertionError("editable combo height " + editing + " -> " + combo.getPreferredSize());
        combo.setEditable(false);
        if (combo.getPreferredSize().height != closed)
            throw new AssertionError("retained editor height");
    }

    // JDK-6727838
    static void formattedTableHeight() {
        JTable table = new JTable(new Object[][]{{"Wgjpq"}}, new Object[]{"Text"});
        JFormattedTextField field = new JFormattedTextField();
        var normal = field.getInsets();
        int height = field.getFontMetrics(field.getFont()).getHeight();
        table.setRowHeight(height + table.getRowMargin() + 1);
        table.getColumnModel().getColumn(0).setCellEditor(new DefaultCellEditor(field));
        table.setSize(240, 90);
        table.doLayout();
        if (!table.editCellAt(0, 0)) throw new AssertionError("missing formatted editor");
        var padding = field.getInsets();
        if (field.getHeight() - padding.top - padding.bottom < height)
            throw new AssertionError("cropped formatted editor " + padding);
        table.removeEditor();
        if (!normal.equals(field.getInsets())) throw new AssertionError("changed standalone padding");
    }

    static void moreSwingSizes() throws Exception {
        LookAndFeel original = UIManager.getLookAndFeel();
        try {
            UIManager.setLookAndFeel(new javax.swing.plaf.metal.MetalLookAndFeel());
            editableComboHeight();
            allocatedTabRuns();
            accessibleLabelColors();
            // JDK-6739759
            var switched = new JToolBar();
            switched.add(new JButton("Test"));
            UIManager.setLookAndFeel(new javax.swing.plaf.nimbus.NimbusLookAndFeel());
            SwingUtilities.updateComponentTreeUI(switched);
            var fresh = new JToolBar();
            fresh.add(new JButton("Test"));
            if (!fresh.getPreferredSize().equals(switched.getPreferredSize()))
                throw new AssertionError("toolbar size after UI switch " + switched.getPreferredSize()
                        + " vs " + fresh.getPreferredSize());
            editableComboHeight();
            formattedTableHeight();
            toolbarHandleInsets();
            checkboxIconFocus();
            scrollTabArea();
            synthTableForeground();
        } finally {
            UIManager.setLookAndFeel(original);
        }
    }

    // JDK-6817004, JDK-6681947
    static void allocatedTabRuns() {
        for (int edge : new int[]{JTabbedPane.TOP, JTabbedPane.LEFT}) {
            JTabbedPane tabs = new JTabbedPane(edge);
            tabs.setSize(900, 500);
            int extent = 0;
            for (int count = 1; count <= 6; count++) {
                JPanel page = new JPanel();
                page.setPreferredSize(new java.awt.Dimension(50, 30));
                tabs.addTab("Tab " + count, page);
                tabs.doLayout();
                var size = tabs.getPreferredSize();
                int value = edge == JTabbedPane.TOP ? size.height : size.width;
                if (count == 1) extent = value;
                if (tabs.getTabRunCount() != 1 || value != extent)
                    throw new AssertionError("single tab run extent " + extent + " -> " + value);
            }
            tabs.setSize(100, 70);
            tabs.doLayout();
            var size = tabs.getPreferredSize();
            if ((edge == JTabbedPane.TOP ? size.height : size.width) <= extent)
                throw new AssertionError("wrapped tabs need more space");
        }
    }

    // JDK-6741939
    static void toolbarHandleInsets() {
        var bar = new JToolBar();
        bar.setLayout(new BoxLayout(bar, BoxLayout.LINE_AXIS));
        var button = bar.add(new JButton("first"));
        int width = UIManager.getIcon("ToolBar.handleIcon").getIconWidth();
        for (var direction : new java.awt.ComponentOrientation[]{
                java.awt.ComponentOrientation.LEFT_TO_RIGHT, java.awt.ComponentOrientation.RIGHT_TO_LEFT}) {
            bar.applyComponentOrientation(direction);
            bar.setSize(bar.getPreferredSize());
            bar.doLayout();
            int gap = direction.isLeftToRight() ? button.getX()
                    : bar.getWidth() - button.getX() - button.getWidth();
            if (gap < width) throw new AssertionError("button overlaps handle " + gap);
        }
    }

    // JDK-4164177
    static void accessibleLabelColors() {
        var label = new JLabel("Color");
        label.setForeground(java.awt.Color.BLACK);
        label.setBackground(java.awt.Color.WHITE);
        List<Object> changes = new ArrayList<>();
        label.getAccessibleContext().addPropertyChangeListener(e -> {
            if (AccessibleContext.ACCESSIBLE_VISIBLE_DATA_PROPERTY.equals(e.getPropertyName()))
                changes.add(e.getNewValue());
        });
        label.setForeground(java.awt.Color.RED);
        label.setBackground(java.awt.Color.GREEN);
        label.setBackground(java.awt.Color.GREEN);
        if (!changes.equals(List.of(java.awt.Color.RED, java.awt.Color.GREEN)))
            throw new AssertionError("color changes " + changes);
    }

    // JDK-8281581
    static void checkboxIconFocus() {
        class Box extends JCheckBox {
            boolean focused;
            public boolean isFocusOwner() { return focused; }
            public boolean hasFocus() { return focused; }
            int[] pixels(boolean focus) {
                focused = focus;
                var image = new BufferedImage(100, 40, BufferedImage.TYPE_INT_ARGB);
                var g = image.createGraphics();
                try {
                    paint(g);
                    return image.getRGB(0, 0, 100, 40, null, 0, 100);
                } finally {
                    g.dispose();
                }
            }
        }
        Box box = new Box();
        box.setIcon(new ImageIcon(new BufferedImage(16, 16, BufferedImage.TYPE_INT_RGB)));
        box.setSize(100, 40);
        box.setFocusPainted(true);
        if (java.util.Arrays.equals(box.pixels(true), box.pixels(false)))
            throw new AssertionError("no focus feedback for a custom checkbox");
        box.setFocusPainted(false);
        if (!java.util.Arrays.equals(box.pixels(true), box.pixels(false)))
            throw new AssertionError("ignored focusPainted");
    }

    // JDK-6778814
    static void scrollTabArea() throws Exception {
        var laf = new javax.swing.plaf.synth.SynthLookAndFeel();
        UIManager.setLookAndFeel(laf);
        var saved = javax.swing.plaf.synth.SynthLookAndFeel.getStyleFactory();
        class Painter extends javax.swing.plaf.synth.SynthPainter {
            int height;
            public void paintTabbedPaneTabAreaBackground(javax.swing.plaf.synth.SynthContext context,
                    java.awt.Graphics g, int x, int y, int w, int h, int orientation) {
                height = h;
            }
        }
        Painter painter = new Painter();
        var style = new javax.swing.plaf.synth.SynthStyle() {
            protected java.awt.Color getColorForState(javax.swing.plaf.synth.SynthContext c,
                    javax.swing.plaf.synth.ColorType type) { return java.awt.Color.BLACK; }
            protected java.awt.Font getFontForState(javax.swing.plaf.synth.SynthContext c) {
                return new java.awt.Font("Dialog", 0, 14);
            }
            public javax.swing.plaf.synth.SynthPainter getPainter(javax.swing.plaf.synth.SynthContext c) {
                return painter;
            }
        };
        try {
            javax.swing.plaf.synth.SynthLookAndFeel.setStyleFactory(new javax.swing.plaf.synth.SynthStyleFactory() {
                public javax.swing.plaf.synth.SynthStyle getStyle(JComponent c,
                        javax.swing.plaf.synth.Region region) { return style; }
            });
            JTabbedPane tabs = new JTabbedPane(JTabbedPane.TOP, JTabbedPane.SCROLL_TAB_LAYOUT);
            tabs.addTab("Title", new JLabel("test"));
            tabs.setSize(360, 180);
            tabs.doLayout();
            for (var child : tabs.getComponents()) child.doLayout();
            var g = new BufferedImage(360, 180, BufferedImage.TYPE_INT_RGB).createGraphics();
            try {
                g.setClip(0, 0, 360, 180);
                tabs.paint(g);
            } finally { g.dispose(); }
            if (painter.height <= 0 || painter.height != tabs.getComponentAt(0).getY())
                throw new AssertionError("tab area height " + painter.height);
        } finally {
            javax.swing.plaf.synth.SynthLookAndFeel.setStyleFactory(saved);
        }
    }

    // JDK-6259078
    static void synthTableForeground() throws Exception {
        var laf = new javax.swing.plaf.synth.SynthLookAndFeel();
        String xml = """
            <synth>
              <style id="all"><font name="Dialog" size="15"/><state>
                <color value="WHITE" type="BACKGROUND"/>
                <color value="BLACK" type="FOREGROUND"/>
                <color value="YELLOW" type="TEXT_FOREGROUND"/>
              </state></style>
              <bind style="all" type="REGION" key=".*"/>
              <style id="tab"><state>
                <color value="CYAN" type="FOREGROUND"/>
              </state></style>
              <bind style="tab" type="REGION" key="Table"/>
            </synth>
            """;
        laf.load(new java.io.ByteArrayInputStream(xml.getBytes(java.nio.charset.StandardCharsets.UTF_8)),
                OptionalSwingRegressions.class);
        UIManager.setLookAndFeel(laf);
        JTable table = new JTable(new Object[][]{{"Apple"}}, new String[]{"Fruit"});
        table.setRowHeight(30);
        table.setShowGrid(false);
        table.setSize(180, 30);
        table.doLayout();
        var img = new BufferedImage(180, 30, BufferedImage.TYPE_INT_RGB);
        var g = img.createGraphics();
        try {
            g.setClip(0, 0, 180, 30);
            table.paint(g);
        } finally { g.dispose(); }
        for (int y = 2; y < 28; y++) for (int x = 2; x < 175; x++)
            if (img.getRGB(x, y) == java.awt.Color.CYAN.getRGB()) return;
        throw new AssertionError("lost table foreground");
    }

    // JDK-7065220
    static void localeIndependentHtmlNames() throws Exception {
        java.util.Locale old = java.util.Locale.getDefault();
        java.util.Locale oldFormat = java.util.Locale.getDefault(java.util.Locale.Category.FORMAT);
        java.util.Locale oldDisplay = java.util.Locale.getDefault(java.util.Locale.Category.DISPLAY);
        try {
            java.util.Locale.setDefault(java.util.Locale.forLanguageTag("tr-TR"));
            StringBuilder text = new StringBuilder();
            new javax.swing.text.html.parser.ParserDelegator().parse(
                    new StringReader("<html><body>&IACUTE;&iacute;&Iacute;</body></html>"),
                    new javax.swing.text.html.HTMLEditorKit.ParserCallback() {
                        public void handleText(char[] data, int pos) { text.append(data); }
                    }, true);
            if (!"\u00ed\u00ed\u00cd".equals(text.toString()))
                throw new AssertionError("HTML entity case " + text);
            if (!"index".equals(javax.swing.text.html.parser.DTD.getDTD("INDEX").name))
                throw new AssertionError("Locale-dependent DTD name");
        } finally {
            java.util.Locale.setDefault(old);
            java.util.Locale.setDefault(java.util.Locale.Category.FORMAT, oldFormat);
            java.util.Locale.setDefault(java.util.Locale.Category.DISPLAY, oldDisplay);
        }
    }

    // JDK-6331724
    static void headingAfterAnchor() throws Exception {
        for (String heading : new String[]{"h1","h3","h6"}) {
            int[] x = new int[3];
            String[] separators = {"\n<a name='anchor'>\n", "</p>\n<a name='anchor'>\n", "\n"};
            for (int i = 0; i < separators.length; i++) {
                var pane = htmlFixture("<html><body><p>Besides regular commands, Tree view supports Drag&amp;Drop - "
                        + "you may change the task's owner by dragging it over another task. " + separators[i]
                        + " <" + heading + ">Heading</" + heading + "></body></html>");
                pane.setSize(500,500);
                paintHtmlFixture(pane);
                x[i] = pane.modelToView2D(htmlOffset(pane, "Heading")).getBounds().x;
                if (i == 0 && !pane.getText().contains("name=\"anchor\""))
                    throw new AssertionError("Named anchor lost " + pane.getText());
            }
            if (x[0] != x[1] || x[0] != x[2])
                throw new AssertionError("Heading position " + heading + " " + java.util.Arrays.toString(x));
        }
    }

    // Preserve preformatted tab positions when sizing RTL and LTR rows.
    static void preformattedSpanTabs() {
        int reference = -1;
        for (String line : new String[]{" \t\t\t\t\tt", " \t\t\t\t<span bgcolor='#aaccff'>\tt</span>",
                                        " \t\t\t\t\t<span bgcolor='#aaccff'>t</span>"}) {
            JLabel label = new JLabel("<html><pre>" + line + "</pre></html>");
            label.setFont(new java.awt.Font(java.awt.Font.MONOSPACED, java.awt.Font.PLAIN, 16));
            label.setForeground(java.awt.Color.BLACK);
            label.setSize(800, 90);
            var image = new BufferedImage(800, 90, BufferedImage.TYPE_INT_RGB);
            Graphics2D g = image.createGraphics();
            try {
                g.setColor(java.awt.Color.WHITE);
                g.fillRect(0, 0, 800, 90);
                g.setClip(0, 0, 800, 90);
                label.paint(g);
            } finally {
                g.dispose();
            }
            int first = 800;
            for (int y = 0; y < 90; y++) for (int x = 0; x < first; x++)
                if ((image.getRGB(x,y) & 0xffffff) < 0x404040) first = x;
            if (first == 800 || reference >= 0 && first != reference)
                throw new AssertionError("PRE tab stop " + first + " vs " + reference);
            reference = first;
        }
    }

    // JDK-6776500, JDK-6260936
    static void referencedStyleAndCheckbox() throws Exception {
        var laf = new javax.swing.plaf.synth.SynthLookAndFeel();
        String xml = """
            <synth>
              <style id="all">
                <font name="Dialog" size="12"/>
                <object id="red" class="java.awt.Color"><int>255</int><int>0</int><int>0</int></object>
                <object id="blue" class="java.awt.Color"><int>0</int><int>0</int><int>255</int></object>
                <state>
                  <color value="GRAY" type="BACKGROUND"/>
                  <color value="BLACK" type="FOREGROUND"/>
                </state>
              </style>
              <bind style="all" type="region" key=".*"/>
              <style id="field"><state value="ENABLED"><color type="TEXT_FOREGROUND" idref="red"/></state></style>
              <bind style="field" type="region" key="TextField"/>
              <style id="named"><state value="ENABLED"><color type="TEXT_FOREGROUND" idref="blue"/></state></style>
              <bind style="named" type="name" key="specific"/>
              <style id="table">
                <state><color value="WHITE" type="BACKGROUND TEXT_BACKGROUND"/></state>
                <state value="SELECTED"><color value="YELLOW" type="BACKGROUND TEXT_BACKGROUND"/></state>
              </style>
              <bind style="table" type="REGION" key="Table"/>
              <style id="checkbox"><opaque value="true"/></style>
              <bind style="checkbox" type="REGION" key="CheckBox"/>
            </synth>
            """;
        laf.load(new java.io.ByteArrayInputStream(xml.getBytes(java.nio.charset.StandardCharsets.UTF_8)),
                OptionalSwingRegressions.class);
        UIManager.setLookAndFeel(laf);
        var field = new JTextField("ABC");
        if (!java.awt.Color.RED.equals(field.getForeground())) throw new AssertionError("missing region color");
        field.setName("specific");
        if (!java.awt.Color.BLUE.equals(field.getForeground())) throw new AssertionError("ignored named color");
        field.setForeground(java.awt.Color.GREEN);
        field.setName("other");
        if (!java.awt.Color.GREEN.equals(field.getForeground())) throw new AssertionError("lost user color");

        JTable table = new JTable(new DefaultTableModel(new Object[][]{{true}, {false}}, new String[]{"Flag"}) {
            public Class<?> getColumnClass(int col) { return Boolean.class; }
        });
        var renderer = table.getCellRenderer(0, 0);
        for (boolean selected : new boolean[]{false, true}) {
            int expected = (selected ? table.getSelectionBackground() : table.getBackground()).getRGB();
            for (int row = 0; row < 2; row++) {
                var box = (JCheckBox) renderer.getTableCellRendererComponent(table, table.getValueAt(row, 0),
                        selected, false, row, 0);
                box.setSize(100, 30);
                var img = new BufferedImage(100, 30, BufferedImage.TYPE_INT_ARGB);
                var g = img.createGraphics();
                try { box.paint(g); } finally { g.dispose(); }
                if (box.isSelected() != (row == 0) || img.getRGB(8, 15) != expected)
                    throw new AssertionError("checkbox background " + selected + "/" + row);
            }
        }
    }

    // JDK-8298149
    static void disabledNimbusColors() throws Exception {
        LookAndFeel original = UIManager.getLookAndFeel();
        String radio = "RadioButton[Disabled].textForeground";
        String check = "CheckBox[Disabled].textForeground";
        Object oldRadio = UIManager.put(radio, java.awt.Color.MAGENTA);
        Object oldCheck = UIManager.put(check, java.awt.Color.MAGENTA);
        try {
            UIManager.setLookAndFeel(new javax.swing.plaf.nimbus.NimbusLookAndFeel());
            for (var b : new AbstractButton[]{new JRadioButton("Test"), new JCheckBox("Test")}) {
                b.setEnabled(false);
                var context = ((javax.swing.plaf.synth.SynthUI)b.getUI()).getContext(b);
                var color = context.getStyle().getColor(context, javax.swing.plaf.synth.ColorType.TEXT_FOREGROUND);
                if (!java.awt.Color.MAGENTA.equals(color))
                    throw new AssertionError("disabled " + b.getUIClassID() + " text " + color);
            }
        } finally {
            UIManager.put(radio, oldRadio);
            UIManager.put(check, oldCheck);
            UIManager.setLookAndFeel(original);
        }
    }

    static void extraLafChecks() throws Exception {
        LookAndFeel original = UIManager.getLookAndFeel();
        try {
            referencedStyleAndCheckbox();
        } finally {
            UIManager.setLookAndFeel(original);
        }
        disabledNimbusColors();
    }

    // JDK-4675772
    static void distinctUiLoaders() {
        UIDefaults defaults = new UIDefaults();
        String name = javax.swing.plaf.basic.BasicButtonUI.class.getName();
        defaults.put("ButtonUI", name);
        ClassLoader missing = new ClassLoader(null) {
            @Override
            public Class<?> loadClass(String requested) throws ClassNotFoundException {
                if (requested.equals(name)) throw new ClassNotFoundException(name);
                return super.loadClass(requested);
            }
        };
        if (defaults.getUIClass("ButtonUI") == null ||
                defaults.getUIClass("ButtonUI", missing) != null)
            throw new AssertionError("UI cached across class loaders");
    }

    // JDK-6689945
    static void fieldExtent() throws Exception {
        var mask = new javax.swing.text.MaskFormatter("##:##:##:##");
        mask.setPlaceholderCharacter('0');
        var field = new JFormattedTextField(mask);
        field.setText("00:00:00:00");
        field.setSize(field.getPreferredSize());
        paintHtmlFixture(field);
        var range = field.getHorizontalVisibility();
        if (range.getExtent() != range.getMaximum() - range.getMinimum())
            throw new AssertionError("Unexpected scrolling at preferred width");
        field.setSize(field.getWidth() - 8, field.getHeight());
        paintHtmlFixture(field);
        if (range.getExtent() >= range.getMaximum())
            throw new AssertionError("Cannot scroll narrow field");
    }

    // JDK-4848179
    static void emptyBranch() throws Exception {
        PlainDocument doc = new PlainDocument();
        doc.insertString(0, "line", null);
        Element root = doc.getDefaultRootElement();
        BoxView box = new BoxView(root, View.Y_AXIS);
        Element[] children = {root.getElement(0)};
        var event = doc.new DefaultDocumentEvent(0, 4, javax.swing.event.DocumentEvent.EventType.INSERT);
        event.addEdit(new AbstractDocument.ElementEdit(root, 0, new Element[0], children));
        event.end();
        box.insertUpdate(event, null, PlainView::new);
        if (box.getViewCount() != 1) throw new AssertionError("Missing first child");
    }

    // JDK-8319880
    static void stopDragTimer() throws Exception {
        class Field extends JTextField {
            public Point getLocationOnScreen() { return new Point(); }
            public boolean isShowing() { return true; }
            void drag() {
                setAutoscrolls(true);
                setSize(100, 20);
                processMouseMotionEvent(new MouseEvent(this, MouseEvent.MOUSE_DRAGGED,
                        0, MouseEvent.BUTTON1_DOWN_MASK, 150, 10, 0, false));
            }
            void loseFocus() {
                processFocusEvent(new java.awt.event.FocusEvent(this, java.awt.event.FocusEvent.FOCUS_LOST, true));
            }
        }
        Field field = new Field();
        var running = Class.forName("javax.swing.Autoscroller").getDeclaredMethod("isRunning", JComponent.class);
        running.setAccessible(true);
        try {
            field.drag();
            if (!Boolean.TRUE.equals(running.invoke(null, field))) throw new AssertionError("Drag not started");
            field.loseFocus();
            if (Boolean.TRUE.equals(running.invoke(null, field))) throw new AssertionError("Drag after focus loss");
        } finally {
            field.setAutoscrolls(false);
        }
    }

    // JDK-6927431
    static void deleteCombiningMarks() {
        for (String text : new String[]{"ba\u0308c", "\u0e02\u0e01\u0e34\u0e03", "a\ud83d\ude00b"}) {
            for (boolean back : new boolean[]{false, true}) {
                JTextArea area = new JTextArea(text);
                area.setCaretPosition(back ? 3 : 1);
                String key = back ? DefaultEditorKit.deletePrevCharAction : DefaultEditorKit.deleteNextCharAction;
                area.getActionMap().get(key).actionPerformed(new java.awt.event.ActionEvent(area, 0, key));
                if (!(text.substring(0, 1) + text.substring(3)).equals(area.getText()))
                    throw new AssertionError(key + " " + area.getText());
            }
        }
    }

    // JDK-6726342. The editor must survive layout, including width updates
    // for earlier columns, without committing the text or losing selection.
    static void tableEditorDuringResize() {
        JTable table = new JTable(2, 3);
        table.setSize(300, 100);
        table.doLayout();
        if (!table.editCellAt(1, 1)) throw new AssertionError("edit failed");
        var field = (JTextField)table.getEditorComponent();
        field.setText("draft");
        field.select(1, 4);
        for (int width : new int[]{420, 230}) {
            table.setSize(width, 100);
            table.doLayout();
            if (!table.isEditing() || field != table.getEditorComponent()
                    || table.getValueAt(1, 1) != null
                    || !"raf".equals(field.getSelectedText())
                    || !field.getBounds().equals(table.getCellRect(1, 1, false))) {
                throw new AssertionError("automatic column resize ended or moved editing");
            }
        }
        var column = table.getColumnModel().getColumn(1);
        column.setWidth(column.getWidth() + 10);
        if (table.isEditing() || !"draft".equals(table.getValueAt(1, 1)))
            throw new AssertionError("explicit column change must still commit");
    }

    // JDK-6423444. Simulate a modifier release delivered to the table while
    // an editor is installed. A new keystroke still transfers focus.
    static void tableEditorModifierRelease() {
        class Field extends JTextField {
            int requests;
            public void requestFocus() { requests++; }
        }
        class Table extends JTable {
            Table() { super(1, 1); }
            public boolean isFocusOwner() { return true; }
            void key(int type, int code) {
                var e = new java.awt.event.KeyEvent(this, type, 0, 0, code,
                        java.awt.event.KeyEvent.CHAR_UNDEFINED);
                processKeyBinding(KeyStroke.getKeyStrokeForEvent(e), e,
                        WHEN_ANCESTOR_OF_FOCUSED_COMPONENT, type == java.awt.event.KeyEvent.KEY_PRESSED);
            }
        }
        var t = new Table();
        var field = new Field();
        t.setSurrendersFocusOnKeystroke(true);
        t.setDefaultEditor(Object.class, new DefaultCellEditor(field));
        if (!t.editCellAt(0, 0)) throw new AssertionError("edit failed");
        field.requests = 0;
        t.key(java.awt.event.KeyEvent.KEY_RELEASED, java.awt.event.KeyEvent.VK_CONTROL);
        if (field.requests != 0) throw new AssertionError("Ctrl release stole focus");
        t.key(java.awt.event.KeyEvent.KEY_PRESSED, java.awt.event.KeyEvent.VK_X);
        if (field.requests == 0) throw new AssertionError("missing editor focus");
    }

    static boolean insideHtmlCell(HTMLDocument doc, int pos) {
        for (Element e = doc.getCharacterElement(pos); e != null; e = e.getParentElement()) {
            Object tag = e.getAttributes().getAttribute(StyleConstants.NameAttribute);
            if (tag == HTML.Tag.TD || tag == HTML.Tag.TH) return true;
        }
        return false;
    }

    // JDK-4521993, JDK-4697750
    static void htmlCellEditing() throws Exception {
        JTextPane src = htmlFixture("<p><b>PASTE</b></p>");
        Clipboard clip = new Clipboard("HTML table");
        src.select(htmlOffset(src, "PASTE"), src.getDocument().getLength());
        src.getTransferHandler().exportToClipboard(src, clip, TransferHandler.COPY);
        for (String tag : new String[]{"td", "th"}) {
            JTextPane pane = htmlFixture("<p>before</p><table><tr><" + tag + "><p> </p></" + tag
                    + "></tr></table><p>after</p>");
            HTMLDocument doc = (HTMLDocument) pane.getDocument();
            int pos = 0;
            while (pos < doc.getLength() && !insideHtmlCell(doc, pos)) pos++;
            if (pos == doc.getLength()) throw new AssertionError("No empty cell");
            pane.setCaretPosition(pos);
            if (!pane.getTransferHandler().importData(pane, clip.getContents(null)))
                throw new AssertionError("HTML paste rejected");
            int pasted = htmlOffset(pane, "PASTE");
            if (!insideHtmlCell(doc, pasted) || insideHtmlCell(doc, htmlOffset(pane, "after"))
                    || doc.getCharacterElement(pasted).getAttributes().getAttribute(HTML.Tag.B) == null)
                throw new AssertionError("Formatted paste outside " + tag + ": " + pane.getText());
        }

        JTextPane pane = htmlFixture("<table><tr><td>test</td></tr></table><p>second line</p>");
        HTMLDocument doc = (HTMLDocument) pane.getDocument();
        int start = htmlOffset(pane, "second line");
        pane.setCaretPosition(start);
        invokeHtmlAction(pane, DefaultEditorKit.deletePrevCharAction);
        if (pane.getCaretPosition() != start - 1 || !insideHtmlCell(doc, start - 1)
                || htmlOffset(pane, "second line") != start || htmlOffset(pane, "test") != start - 5)
            throw new AssertionError("Backspace crossed table without entering cell");
        invokeHtmlAction(pane, DefaultEditorKit.deletePrevCharAction);
        if (!insideHtmlCell(doc, pane.getCaretPosition()) || htmlOffset(pane, "tes\nsecond") != start - 5)
            throw new AssertionError("Lost cell boundary after Backspace");
    }

    // JDK-5064930
    static void htmlBlockCaret() throws Exception {
        String page = "<p>test<br>line 2</p><hr><p>paragraph2</p>"
                + "<ul><li>item 1</li><li>item 2</li><li>item 3</li></ul><p></p>";
        for (String line : new String[]{"line 2", "paragraph2", "item 2"}) {
            for (String action : new String[]{DefaultEditorKit.deleteNextCharAction,
                                               DefaultEditorKit.deletePrevCharAction, "remove"}) {
                JTextPane pane = htmlFixture(page);
                paintHtmlFixture(pane);
                Document d = pane.getDocument();
                String before = d.getText(0, d.getLength());
                int cut = htmlOffset(pane, line) + line.length();
                pane.setCaretPosition(cut + 1);
                if ("remove".equals(action)) d.remove(cut, 1);
                else {
                    if (DefaultEditorKit.deleteNextCharAction.equals(action)) pane.select(cut, cut + 1);
                    invokeHtmlAction(pane, action);
                }
                paintHtmlFixture(pane);
                String expected = before.substring(0, cut) + before.substring(cut + 1);
                if (before.charAt(cut) != '\n' || !expected.equals(d.getText(0, d.getLength()))
                        || pane.getCaretPosition() != cut
                        || pane.modelToView2D(cut).getY() != pane.modelToView2D(cut - 1).getY())
                    throw new AssertionError("Caret at deleted HTML break " + line + " " + action);
            }
        }
    }

    // JDK-5037834
    static void wrappedRadioText() {
        JRadioButton button = new JRadioButton();
        button.setOpaque(true);
        button.setBackground(java.awt.Color.WHITE);
        button.setSize(185, 130);
        for (boolean enabled : new boolean[]{true, false, true}) {
            button.setEnabled(enabled);
            button.setText("<html><body><font color='" + (enabled ? "#000000" : "#666666")
                    + "'>Some very long text that requires wrapping onto different lines.</font></body></html>");
            int[] pixels = null;
            for (int i = 0; i < 2; i++) {
                var im = new BufferedImage(185, 130, BufferedImage.TYPE_INT_RGB);
                Graphics2D g = im.createGraphics();
                try {
                    g.setClip(0, 0, 185, 130);
                    button.paint(g);
                } finally {
                    g.dispose();
                }
                int[] current = im.getRGB(32, 0, 153, 130, null, 0, 153);
                if (i == 1 && !java.util.Arrays.equals(pixels, current))
                    throw new AssertionError("Wrapped radio text moved on second paint");
                pixels = current;
            }
        }
    }

    // JDK-6359526
    static void emptyHtmlBackground() throws Exception {
        var bytes = new java.io.ByteArrayOutputStream();
        javax.imageio.ImageIO.write(new BufferedImage(2, 2, BufferedImage.TYPE_INT_RGB), "png", bytes);
        for (String value : new String[]{"", "   ", "tile.png"}) {
            var reads = new java.util.concurrent.atomic.AtomicInteger();
            var base = new java.net.URL(null, "memory:/page.html", new java.net.URLStreamHandler() {
                protected java.net.URLConnection openConnection(java.net.URL url) {
                    return new java.net.URLConnection(url) {
                        public void connect() { connected = true; }
                        public java.io.InputStream getInputStream() {
                            reads.incrementAndGet();
                            return new java.io.ByteArrayInputStream(bytes.toByteArray());
                        }
                        public String getContentType() { return "image/png"; }
                    };
                }
            });
            var pane = htmlFixture("");
            ((HTMLDocument) pane.getDocument()).setBase(base);
            pane.setText("<html><body><div background='" + value + "'>Hi</div></body></html>");
            paintHtmlFixture(pane);
            if (value.isBlank() != (reads.get() == 0))
                throw new AssertionError("Background '" + value + "' reads " + reads);
        }
    }

    // JDK-6532370, JDK-6442817
    static void htmlTableDamage() throws Exception {
        for (boolean border : new boolean[]{true, false}) {
            JTextPane pane = htmlFixture(border
                    ? "<table border=1><tr><td>1</td><td>2</td><td>3</td></tr><tr><td>4</td><td>5</td><td>6</td></tr></table>"
                    : "<table><tr><td><p><font size=7>AAA</font></p></td></tr></table>");
            pane.getCaret().setVisible(false);
            pane.setCaretPosition(htmlOffset(pane, border ? "3" : "AAA") + (border ? 1 : 3));
            paintHtmlFixture(pane);
            BufferedImage partial = paintHtmlFixture(pane);
            class Damage extends RepaintManager {
                Rectangle region;
                public void addDirtyRegion(JComponent c, int x, int y, int w, int h) {
                    if (c != pane || w <= 0 || h <= 0) return;
                    Rectangle r = new Rectangle(x, y, w, h).intersection(new Rectangle(c.getSize()));
                    if (!r.isEmpty()) region = region == null ? r : region.union(r);
                }
            }
            var old = RepaintManager.currentManager(pane);
            var damage = new Damage();
            RepaintManager.setCurrentManager(damage);
            try {
                for (int i = 0; i < 3; i++) {
                    damage.region = null;
                    pane.replaceSelection(border ? "W" : "A");
                    if (damage.region == null) throw new AssertionError("No table repaint");
                    Graphics2D g = partial.createGraphics();
                    try {
                        g.setClip(damage.region);
                        pane.paint(g);
                    } finally {
                        g.dispose();
                    }
                    BufferedImage full = paintHtmlFixture(pane);
                    for (int y = 0; y < full.getHeight(); y++) for (int x = 0; x < full.getWidth(); x++)
                        if (partial.getRGB(x, y) != full.getRGB(x, y))
                            throw new AssertionError("HTML table damage missed " + x + "," + y);
                    partial = full;
                }
            } finally {
                RepaintManager.setCurrentManager(old);
            }
        }
    }

    // JDK-8075084. A modal adjustment callback can dispatch mouseReleased
    // before the outer mousePressed handler returns.
    static void scrollArrowNestedRelease() {
        class UI extends javax.swing.plaf.basic.BasicScrollBarUI {
            void button(int id) {
                var e = new MouseEvent(incrButton, id, 0L, 0, 1, 1, 1, false, MouseEvent.BUTTON1);
                if (id == MouseEvent.MOUSE_PRESSED) buttonListener.mousePressed(e);
                else buttonListener.mouseReleased(e);
            }
            boolean active() { return scrollTimer.isRunning(); }
        }
        JScrollBar b = new JScrollBar();
        UI ui = new UI();
        b.setUI(ui);
        b.setSize(20, 250);
        b.doLayout();
        java.awt.event.AdjustmentListener release = e -> ui.button(MouseEvent.MOUSE_RELEASED);
        b.addAdjustmentListener(release);
        try {
            ui.button(MouseEvent.MOUSE_PRESSED);
            if (ui.active() || b.getValue() != 1)
                throw new AssertionError("arrow repeat restarted after nested release");
            b.removeAdjustmentListener(release);
            ui.button(MouseEvent.MOUSE_PRESSED);
            if (!ui.active() || b.getValue() != 2)
                throw new AssertionError("normal arrow press did not repeat");
        } finally {
            ui.button(MouseEvent.MOUSE_RELEASED);
        }
        if (ui.active()) throw new AssertionError("arrow release did not stop timer");
    }

    // JDK-6506725. Keep bottom alignment for an automatically placed icon
    // while keeping an icon moved close to the top inside the desktop.
    static void desktopIconOnShrink() throws Exception {
        var desktop = new JDesktopPane();
        desktop.setSize(600, 500);
        var a = new JInternalFrame("A", true, true, true, true);
        var b = new JInternalFrame("B", true, true, true, true);
        for (var frame : new JInternalFrame[]{a, b}) {
            desktop.add(frame);
            frame.setSize(150, 110);
            frame.setVisible(true);
            frame.setIcon(true);
        }
        var moved = a.getDesktopIcon();
        var aligned = b.getDesktopIcon();
        moved.setLocation(35, 40);
        int bottom = desktop.getHeight() - aligned.getY();
        for (int h : new int[]{300, 100, 500}) {
            desktop.setSize(600, h);
            desktop.dispatchEvent(new java.awt.event.ComponentEvent(desktop,
                    java.awt.event.ComponentEvent.COMPONENT_RESIZED));
            if (moved.getX() != 35 || !desktop.getBounds().contains(moved.getBounds())
                    || h - aligned.getY() != bottom)
                throw new AssertionError("icon outside desktop " + moved.getBounds() + "/" + aligned.getBounds());
        }
        a.dispose();
        b.dispose();
    }

    // JDK-8309460. Compare a sequence of partial repaints at a fractional
    // scale with fresh full repaints. Painting only the union leaves a line.
    static void fractionalThumbRepaint() {
        class Bar extends JScrollBar {
            Rectangle dirty;
            public void repaint(long tm, int x, int y, int w, int h) {
                var r = new Rectangle(x, y, w, h);
                dirty = dirty == null ? r : dirty.union(r);
            }
            void render(BufferedImage image, Rectangle clip) {
                var g = image.createGraphics();
                try {
                    g.scale(2.3, 2.3);
                    g.setClip(clip);
                    paint(g);
                } finally {
                    g.dispose();
                }
            }
        }
        for (int orientation : new int[]{JScrollBar.HORIZONTAL, JScrollBar.VERTICAL}) {
            Bar b = new Bar();
            b.setOrientation(orientation);
            if (orientation == JScrollBar.VERTICAL) {
                b.setUI(new javax.swing.plaf.basic.BasicScrollBarUI());
                b.setSize(20, 250);
            } else {
                b.setUI(new javax.swing.plaf.metal.MetalScrollBarUI());
                b.setSize(260, 18);
            }
            b.doLayout();
            var partial = new BufferedImage(b.getWidth()*3, b.getHeight()*3, BufferedImage.TYPE_INT_ARGB);
            var full = new BufferedImage(partial.getWidth(), partial.getHeight(), BufferedImage.TYPE_INT_ARGB);
            b.render(partial, b.getBounds());
            int[] pixels = ((java.awt.image.DataBufferInt)partial.getRaster().getDataBuffer()).getData();
            int[] reference = ((java.awt.image.DataBufferInt)full.getRaster().getDataBuffer()).getData();
            for (int value = 1; value < 50; value++) {
                b.dirty = null;
                b.setValue(value);
                if (b.dirty == null) throw new AssertionError("missing thumb repaint");
                b.render(partial, b.dirty);
                b.render(full, b.getBounds());
                if (!java.util.Arrays.equals(pixels, reference))
                    throw new AssertionError("stale thumb edge " + orientation + "/" + value);
            }
        }
    }

    // JDK-6569904
    static void firstLineIndentWidth() throws Exception {
        int expectedHeight = 0, baseWidth = 0;
        for (int indent : new int[]{0,36}) {
            var p = new JEditorPane("text/html", "");
            var attrs = new SimpleAttributeSet();
            StyleConstants.setFirstLineIndent(attrs, indent);
            p.getDocument().insertString(0, "Sample Text\nSample Text", attrs);
            var size = p.getPreferredSize();
            p.setSize(size);
            var image = new BufferedImage(size.width, size.height, BufferedImage.TYPE_INT_RGB);
            var g = image.createGraphics();
            try { p.paint(g); } finally { g.dispose(); }
            int lineHeight = (int)p.modelToView2D(0).getHeight();
            if (indent == 0) {
                baseWidth = size.width;
                expectedHeight = lineHeight;
            } else if (size.width < baseWidth + indent || lineHeight != expectedHeight ||
                    p.modelToView2D(0).getY() != p.modelToView2D(10).getY()) {
                throw new AssertionError("first line indent " + size + " height " + lineHeight);
            }
        }
    }

    // JDK-4280944
    static void lastSmallTextLine() throws Exception {
        for (String suffix : new String[]{"", "\n"}) {
            var pane = new JTextPane();
            pane.setSize(300, 190);
            pane.setText("this\nis\nsome\ntext" + suffix);
            var doc = pane.getStyledDocument();
            var attrs = new SimpleAttributeSet();
            StyleConstants.setFontSize(attrs, 8);
            doc.setCharacterAttributes(0, doc.getLength(), attrs, false);
            var image = new BufferedImage(300, 190, BufferedImage.TYPE_INT_RGB);
            var g = image.createGraphics();
            try { pane.paint(g); } finally { g.dispose(); }
            int first = (int)pane.modelToView2D(0).getHeight();
            var root = doc.getDefaultRootElement();
            int last = (int)pane.modelToView2D(root.getElement(3).getStartOffset()).getHeight();
            if (first <= 0 || first != last || pane.modelToView2D(doc.getLength()).getHeight() <= 0)
                throw new AssertionError("last line heights " + first + "/" + last);
        }
    }

    // JDK-4629935
    static void bidiFieldArrows() throws Exception {
        for (String text : new String[]{"ابت 10", "ابت 10 20", "ابت 10 abc", "ابت 10abc",
                "10 ابت 20", "ابت 10 ثجح", "-3ابت"}) {
            for (var direction : new java.awt.ComponentOrientation[]{
                    java.awt.ComponentOrientation.LEFT_TO_RIGHT, java.awt.ComponentOrientation.RIGHT_TO_LEFT}) {
                var f = new JTextField();
                f.setSize(300,60);
                f.setFont(new java.awt.Font("Dialog", 0, 12));
                f.setComponentOrientation(direction);
                f.setText(text);
                var image = new BufferedImage(300, 60, BufferedImage.TYPE_INT_RGB);
                var g = image.createGraphics();
                try { f.paint(g); } finally { g.dispose(); }
                for (int arrow : new int[]{SwingConstants.EAST, SwingConstants.WEST}) {
                    for (int i = 0; i <= text.length(); i++) {
                        Position.Bias bias = Position.Bias.Forward;
                        Position.Bias[] next = new Position.Bias[1];
                        var seen = new java.util.HashSet<String>();
                        int pos = i;
                        while (true) {
                            if (pos > text.length() || !seen.add(pos + "/" + bias))
                                throw new AssertionError("bidi movement cycle " + text + " at " + pos);
                            int step = f.getUI().getNextVisualPositionFrom(f, pos, bias, arrow, next);
                            if (step < 0 || (step == pos && next[0] == bias)) break;
                            pos = step;
                            bias = next[0];
                        }
                    }
                }
            }
        }
    }

    // JDK-6772691, JDK-6714320
    static void nimbusTabFonts() throws Exception {
        var old = UIManager.getLookAndFeel();
        try {
            for (boolean mini : new boolean[]{true, false}) {
                UIManager.setLookAndFeel(new javax.swing.plaf.nimbus.NimbusLookAndFeel());
                if (!mini) UIManager.getLookAndFeelDefaults().put("TabbedPane.font",
                        new javax.swing.plaf.FontUIResource("Dialog", java.awt.Font.PLAIN, 23));
                JTabbedPane tabs = new JTabbedPane();
                for (int i = 0; i < 3; i++) tabs.addTab("Test text", new JPanel());
                int normal = tabs.getFont().getSize();
                if (mini) tabs.putClientProperty("JComponent.sizeVariant", "mini");
                tabs.setSize(680, 160);
                tabs.doLayout();
                var region = javax.swing.plaf.synth.Region.TABBED_PANE_TAB;
                var style = javax.swing.plaf.synth.SynthLookAndFeel.getStyle(tabs, region);
                for (int state : new int[]{javax.swing.plaf.synth.SynthConstants.ENABLED,
                        javax.swing.plaf.synth.SynthConstants.ENABLED | javax.swing.plaf.synth.SynthConstants.SELECTED,
                        javax.swing.plaf.synth.SynthConstants.ENABLED | javax.swing.plaf.synth.SynthConstants.MOUSE_OVER}) {
                    var ctx = new javax.swing.plaf.synth.SynthContext(tabs, region, style, state);
                    var font = style.getFont(ctx);
                    int expected = mini ? (int) Math.round(normal * javax.swing.plaf.nimbus.NimbusStyle.MINI_SCALE) : 23;
                    if (font.getSize() != expected || tabs.getBoundsAt(1).width
                            < tabs.getFontMetrics(font).stringWidth("Test text"))
                        throw new AssertionError("Tab font state " + state + " " + font + " expected " + expected);
                    var custom = new java.awt.Font("Dialog", java.awt.Font.BOLD, 19);
                    tabs.setFont(custom);
                    if (!custom.equals(style.getFont(ctx))) throw new AssertionError("Explicit tab font lost");
                    tabs.setFont(new javax.swing.plaf.FontUIResource("Dialog", java.awt.Font.PLAIN, normal));
                }
            }
        } finally {
            UIManager.setLookAndFeel(old);
        }
    }

    // JDK-6723524
    static void nimbusCustomCheckRenderer() throws Exception {
        var old = UIManager.getLookAndFeel();
        try {
            UIManager.setLookAndFeel(new javax.swing.plaf.nimbus.NimbusLookAndFeel());
            class Box extends JCheckBox implements javax.swing.table.TableCellRenderer {
                public java.awt.Component getTableCellRendererComponent(JTable t, Object value, boolean selected,
                        boolean focus, int row, int col) {
                    setOpaque(true);
                    setBackground(selected ? t.getSelectionBackground() : t.getBackground());
                    setHorizontalAlignment(CENTER);
                    setSelected(Boolean.TRUE.equals(value));
                    return this;
                }
            }
            var t = new JTable(new Object[][]{{true}, {false}}, new String[]{"Flag"});
            t.getColumnModel().getColumn(0).setCellRenderer(new Box());
            t.setShowGrid(false);
            t.setRowHeight(32);
            t.setSize(180, 64);
            t.doLayout();
            for (boolean selected : new boolean[]{false, true}) {
                if (selected) t.selectAll();
                var image = new BufferedImage(180, 64, BufferedImage.TYPE_INT_ARGB);
                var g = image.createGraphics();
                try {
                    g.setClip(0, 0, 180, 64);
                    t.paint(g);
                } finally {
                    g.dispose();
                }
                int color = (selected ? t.getSelectionBackground() : t.getBackground()).getRGB();
                if (image.getRGB(7, 15) != color || (selected && image.getRGB(7, 47) != color))
                    throw new AssertionError("Nimbus check box renderer selection " + selected);
            }
        } finally {
            UIManager.setLookAndFeel(old);
        }
    }

    // JDK-6594096, JDK-6624114
    static void nimbusInternalFrames() throws Exception {
        var old = UIManager.getLookAndFeel();
        try {
            UIManager.setLookAndFeel(new javax.swing.plaf.nimbus.NimbusLookAndFeel());
            class Frame extends JInternalFrame {
                boolean active;
                public boolean isSelected() { return active; }
                void activate(boolean selected) {
                    active = selected;
                    firePropertyChange(IS_SELECTED_PROPERTY, !selected, selected);
                }
                BufferedImage render() {
                    setSize(250, 150);
                    doLayout();
                    var image = new BufferedImage(250, 150, BufferedImage.TYPE_INT_ARGB);
                    var g = image.createGraphics();
                    try {
                        g.setClip(0, 0, 250, 150);
                        paint(g);
                    } finally {
                        g.dispose();
                    }
                    return image;
                }
            }
            var frame = new Frame();
            var first = frame.render();
            frame.activate(true);
            frame.render();
            frame.activate(false);
            var second = frame.render();
            for (int y = 0; y < 150; y++) for (int x = 0; x < 250; x++)
                if ((x < 8 || x >= 242) && (y < 8 || y >= 142) && first.getRGB(x, y) != second.getRGB(x, y))
                    throw new AssertionError("Inactive frame corner changed " + x + "," + y);

            var desktop = new JDesktopPane();
            desktop.setSize(500, 360);
            JInternalFrame window = new JInternalFrame("Menu", true, true, true, true);
            desktop.add(window);
            window.setSize(300, 200);
            window.setVisible(true);
            var icon = window.getDesktopIcon();
            JPopupMenu previous = icon.getComponentPopupMenu();
            if (previous == null) throw new AssertionError("Missing Nimbus icon menu");
            UIManager.setLookAndFeel("com.sun.java.swing.plaf.motif.MotifLookAndFeel");
            SwingUtilities.updateComponentTreeUI(desktop);
            window.setIcon(true);
            JPopupMenu menu = icon.getComponentPopupMenu();
            if (menu == previous || (menu != null && menu.getPreferredSize().height <= 0))
                throw new AssertionError("Stale desktop icon popup");
        } finally {
            UIManager.setLookAndFeel(old);
        }
    }

    // JDK-8235173
    static void restoredRendererTextHints() throws Exception {
        var old = UIManager.getLookAndFeel();
        try {
            UIManager.setLookAndFeel(new javax.swing.plaf.nimbus.NimbusLookAndFeel());
            UIManager.getLookAndFeelDefaults().put(RenderingHints.KEY_TEXT_ANTIALIASING,
                    RenderingHints.VALUE_TEXT_ANTIALIAS_ON);
            JTable table = new JTable(1, 2);
            UIManager.setLookAndFeel("com.sun.java.swing.plaf.motif.MotifLookAndFeel");
            SwingUtilities.updateComponentTreeUI(table);
            JTable fresh = new JTable(1, 2);
            for (Class<?> type : new Class<?>[]{Object.class, Double.class, Boolean.class}) {
                var restored = (JComponent) table.getDefaultRenderer(type);
                var expected = (JComponent) fresh.getDefaultRenderer(type);
                if (restored.getUI().getClass() != expected.getUI().getClass()
                        || restored.getClientProperty(RenderingHints.KEY_TEXT_ANTIALIASING)
                        != expected.getClientProperty(RenderingHints.KEY_TEXT_ANTIALIASING))
                    throw new AssertionError("Renderer kept old UI or text hint " + type);
            }
        } finally {
            UIManager.setLookAndFeel(old);
        }
    }

    // JDK-6787890. A trailing space can move the whole second word to
    // the next line. The first line must keep its right-to-left layout.
    static void rtlTrailingSpace() throws Exception {
        String word = "\u0627\u0633\u062f\u0641\u062c";
        int wrapped = 0;
        var image = new java.awt.image.BufferedImage(260, 240, java.awt.image.BufferedImage.TYPE_INT_RGB);
        var g = image.createGraphics();
        try {
            for (int width = 65; width <= 250; width += 2) {
                JTextPane p = new JTextPane();
                p.setFont(new java.awt.Font("Tahoma", java.awt.Font.PLAIN, 24));
                p.setAutoscrolls(false);
                p.setComponentOrientation(java.awt.ComponentOrientation.RIGHT_TO_LEFT);
                p.setSize(width, 240);
                for (char c : (word + " " + word).toCharArray()) p.replaceSelection(String.valueOf(c));
                p.paint(g);
                if (p.modelToView2D(6).getY() != p.modelToView2D(0).getY()) continue;
                p.replaceSelection(" ");
                p.paint(g);
                if (p.modelToView2D(6).getY() <= p.modelToView2D(0).getY()) continue;
                wrapped++;
                double last = Double.POSITIVE_INFINITY;
                for (int i = 0; i < word.length(); i++) {
                    var r = p.modelToView2D(i);
                    int hit = p.viewToModel2D(new java.awt.geom.Point2D.Double(r.getX(), r.getCenterY()));
                    if (r.getX() > last || hit < 0 ||
                            (hit != i && Math.abs(p.modelToView2D(hit).getX() - r.getX()) > 2))
                        throw new AssertionError("RTL break width=" + width + " offset=" + i + " hit=" + hit);
                    last = r.getX();
                }
                if (wrapped == 2) break;
            }
        } finally {
            g.dispose();
        }
        if (wrapped == 0) throw new AssertionError("no trailing space wrap");
    }

    // JDK-8065535, JDK-6468247
    static void embeddedPopupFocus() {
        var menu = new JPopupMenu();
        var editor = new JTextArea("text", 5, 15);
        menu.add(new JScrollPane(editor));
        if (editor.getFocusCycleRootAncestor() != menu)
            throw new AssertionError("focus traversal leaves popup");
        var key = KeyStroke.getKeyStroke(java.awt.event.KeyEvent.VK_ESCAPE, 0);
        int scope = JComponent.WHEN_ANCESTOR_OF_FOCUSED_COMPONENT;
        Object command = menu.getInputMap(scope).get(key);
        if (command == null || menu.getActionMap().get(command) == null)
            throw new AssertionError("popup does not handle Escape for embedded editor");
        menu.getInputMap(scope).put(key, "custom");
        menu.updateUI();
        if (!"custom".equals(menu.getInputMap(scope).get(key)))
            throw new AssertionError("replaced user key binding");
    }

    // JDK-6540252. A transformed face, like a dynamically loaded one,
    // cannot be reconstructed from just its name, style and size.
    static void htmlFontSource() {
        JLabel label = new JLabel("<html>hello</html>");
        var font = new java.awt.Font("Dialog", java.awt.Font.PLAIN, 12).deriveFont(
                java.awt.geom.AffineTransform.getScaleInstance(1.25, 1));
        label.setFont(font);
        View view = (View) label.getClientProperty(javax.swing.plaf.basic.BasicHTML.propertyKey);
        var sheet = ((HTMLDocument) view.getDocument()).getStyleSheet();
        var actual = sheet.getFont(font.getFamily(), font.getStyle(), font.getSize());
        if (!font.getTransform().equals(actual.getTransform()))
            throw new AssertionError("HTML font recreated by family name");
    }

    // JDK-4761612. At the end of the first visual line, navigation
    // to the next row should follow the paragraph, not the first run.
    static void bidiRowBoundary() throws Exception {
        for (boolean ltr : new boolean[]{true, false}) {
            JTextPane pane = new JTextPane();
            pane.setComponentOrientation(ltr ? java.awt.ComponentOrientation.LEFT_TO_RIGHT
                    : java.awt.ComponentOrientation.RIGHT_TO_LEFT);
            for (String prefix : new String[]{"", "first\n"}) {
                String content = prefix + (ltr ? "אבג end" : "abc סוף");
                pane.setText(content);
                pane.setSize(230, 110);
                var ui = pane.getUI();
                int start = prefix.length();
                var line = ui.modelToView2D(pane, start, Position.Bias.Forward);
                var point = new Point(ltr ? 0 : 229, (int)line.getCenterY());
                Position.Bias[] bias = {Position.Bias.Forward};
                int pos = ui.viewToModel2D(pane, point, bias);
                if (pos != start) throw new AssertionError("leading margin " + ltr + "/" + pos);
                var caret = (javax.swing.text.DefaultCaret)pane.getCaret();
                caret.setDot(pos, bias[0]);
                if (start == 0 && caret.getDotBias() != Position.Bias.Backward)
                    throw new AssertionError("lost margin bias");
                pane.replaceSelection(ltr ? "X" : "א");
                if (!pane.getText().startsWith(prefix + (ltr ? "Xאבג" : "אabc")))
                    throw new AssertionError("insertion at paragraph start");
            }
        }

        for (boolean ltr : new boolean[]{true, false}) {
            var pane = new JTextPane();
            pane.setComponentOrientation(ltr ? java.awt.ComponentOrientation.LEFT_TO_RIGHT
                    : java.awt.ComponentOrientation.RIGHT_TO_LEFT);
            pane.setText(ltr ? "אבג דהו זחט יכל מנס עפק שתב גדו הדס כדו יזח"
                    : "abc def ghi jkl mno pqr stu vwx xyz yes");
            pane.setSize(90, 300);
            var image = new BufferedImage(90, 300, BufferedImage.TYPE_INT_RGB);
            var graphics = image.createGraphics();
            try { pane.paint(graphics); } finally { graphics.dispose(); }
            var ui = pane.getUI();
            int arrow = ltr ? SwingConstants.EAST : SwingConstants.WEST;
            Position.Bias[] bias = {Position.Bias.Forward};
            int pos = 1;
            double y = ui.modelToView2D(pane, pos, bias[0]).getY();
            double delta = 0;
            for (int i = 0; i < pane.getDocument().getLength() && delta == 0; i++) {
                pos = ui.getNextVisualPositionFrom(pane, pos, bias[0], arrow, bias);
                if (pos < 0) break;
                delta = ui.modelToView2D(pane, pos, bias[0]).getY() - y;
            }
            if (delta <= 0) throw new AssertionError("wrapped row direction " + ltr + "/" + delta);
        }
    }

    // JDK-7158975. Reproduce the preferred-size request made by pack()
    // before the UI's own listener has received the insert event.
    static void packDuringRtlEdit() {
        var field = new JTextField("עברית");
        field.setSize(200, 40);
        field.getPreferredSize();
        var image = new BufferedImage(200, 40, BufferedImage.TYPE_INT_RGB);
        var g = image.createGraphics();
        try { field.paint(g); } finally { g.dispose(); }
        int[] calls = {0};
        field.getDocument().addDocumentListener(new javax.swing.event.DocumentListener() {
            public void insertUpdate(javax.swing.event.DocumentEvent e) {
                if (field.getPreferredSize().width <= 0) throw new AssertionError("preferred width");
                calls[0]++;
            }
            public void removeUpdate(javax.swing.event.DocumentEvent e) {}
            public void changedUpdate(javax.swing.event.DocumentEvent e) {}
        });
        field.selectAll();
        field.replaceSelection("x");
        if (calls[0] != 1 || !"x".equals(field.getText()))
            throw new AssertionError("RTL replacement");
    }

    // JDK-6506086. Recovery must not repeatedly insert omitted OPTION tags.
    static void malformedSelect() throws Exception {
        for (String tag : new String[]{"html", "tr", "td"}) {
            var text = new StringBuilder();
            new javax.swing.text.html.parser.ParserDelegator().parse(
                    new StringReader("<select><" + tag + ">x</select><p>after</p>"),
                    new javax.swing.text.html.HTMLEditorKit.ParserCallback() {
                        public void handleText(char[] chars, int pos) { text.append(chars); }
                    }, true);
            if (!text.toString().contains("after"))
                throw new AssertionError("content after malformed select " + tag);
        }
    }

    static BufferedImage labelInk(JComponent component) {
        component.setForeground(java.awt.Color.BLACK);
        component.setBackground(java.awt.Color.WHITE);
        component.setBorder(null);
        component.setSize(410, 60);
        if (component instanceof JTextComponent text) {
            text.getCaret().setBlinkRate(0);
            text.getCaret().setVisible(false);
        }
        BufferedImage image = new BufferedImage(410, 60, BufferedImage.TYPE_INT_RGB);
        Graphics2D g = image.createGraphics();
        g.setColor(java.awt.Color.WHITE);
        g.fillRect(0, 0, 410, 60);
        g.setClip(0, 0, 410, 60);
        component.paint(g);
        g.dispose();
        int x0 = 410, y0 = 60, x1 = -1, y1 = -1;
        for (int y = 0; y < 60; y++) for (int x = 0; x < 410; x++) {
            if ((image.getRGB(x, y) & 255) >= 128) continue;
            x0 = Math.min(x, x0);
            y0 = Math.min(y, y0);
            x1 = Math.max(x, x1);
            y1 = Math.max(y, y1);
        }
        if (x1 < x0) throw new AssertionError("no text");
        return image.getSubimage(x0, y0, x1 - x0 + 1, y1 - y0 + 1);
    }

    static void sameLabelInk(BufferedImage a, BufferedImage b) {
        if (a.getWidth() != b.getWidth() || a.getHeight() != b.getHeight())
            throw new AssertionError("different text bounds");
        for (int y = 0; y < a.getHeight(); y++) for (int x = 0; x < a.getWidth(); x++) {
            if (((a.getRGB(x, y) & 255) < 128) != ((b.getRGB(x, y) & 255) < 128))
                throw new AssertionError("different character order");
        }
    }

    static void directionalLabels() throws Exception {
        // JDK-8040663, JDK-6435886
        for (boolean rtl : new boolean[]{false, true}) {
            String sample = rtl ? "abcپح" : "عربي Arabic";
            JButton button = new JButton(sample);
            button.setContentAreaFilled(false);
            button.setFocusPainted(false);
            JLabel label = new JLabel(sample);
            JTextField field = new JTextField(sample);
            for (JComponent component : new JComponent[]{field, button, label}) {
                component.setFont(new java.awt.Font("Dialog", java.awt.Font.PLAIN, 30));
                component.setComponentOrientation(rtl ? java.awt.ComponentOrientation.RIGHT_TO_LEFT
                        : java.awt.ComponentOrientation.LEFT_TO_RIGHT);
            }
            BufferedImage expected = labelInk(field);
            sameLabelInk(expected, labelInk(label));
            sameLabelInk(expected, labelInk(button));
        }
        // JDK-6415003
        JTextPane pane = new JTextPane();
        StyledDocument doc = pane.getStyledDocument();
        doc.putProperty("i18n", true);
        pane.setText("[Customer}");
        SimpleAttributeSet attributes = new SimpleAttributeSet();
        attributes.addAttribute(java.awt.font.TextAttribute.RUN_DIRECTION, Boolean.TRUE);
        doc.setParagraphAttributes(0, doc.getLength(), attributes, false);
        BufferedImage rtl = labelInk(pane);
        pane.setText("{Customer]");
        attributes.addAttribute(java.awt.font.TextAttribute.RUN_DIRECTION, Boolean.FALSE);
        doc.setParagraphAttributes(0, doc.getLength(), attributes, false);
        sameLabelInk(rtl, labelInk(pane));

        // JDK-6289690
        JComboBox<String> combo = new JComboBox<>(new String[]{"سطر طويل جدا ".repeat(6), "قصير"});
        combo.applyComponentOrientation(java.awt.ComponentOrientation.RIGHT_TO_LEFT);
        var popup = (javax.swing.plaf.basic.BasicComboPopup) combo.getUI().getAccessibleChild(combo, 0);
        JList<?> list = popup.getList();
        var scroll = (JScrollPane)SwingUtilities.getAncestorOfClass(JScrollPane.class, list);
        scroll.setSize(80, 90);
        scroll.doLayout();
        scroll.getViewport().doLayout();
        if (list.getWidth() != scroll.getViewport().getWidth())
            throw new AssertionError("RTL items clipped outside popup");
    }

    // JDK-6290973
    static void tablePageSymmetry() {
        for (int extent : new int[]{7, 32, 33, 63, 94, 145, 162}) {
            JTable t = new JTable(100, 3);
            t.setRowHeight(16);
            JScrollPane pane = new JScrollPane(t);
            pane.getViewport().setSize(240, extent);
            t.setSize(240, 1600);
            t.changeSelection(20, 1, false, false);
            for (String key : new String[]{"scrollDownChangeSelection", "scrollUpChangeSelection"}) {
                t.getActionMap().get(key).actionPerformed(new java.awt.event.ActionEvent(t, 0, key));
                int expected = key.startsWith("scrollDown") ? 20 + Math.max(1, extent / 16) : 20;
                if (t.getSelectedRow() != expected)
                    throw new AssertionError("page extent " + extent + " selected " + t.getSelectedRow());
            }
        }
    }

    // JDK-6458460
    static void tableVacatedColumnBorder() {
        JTable t = new JTable(3, 4);
        t.setSize(400, 60);
        new JScrollPane(t);
        t.doLayout();
        t.setShowGrid(true);
        t.setGridColor(java.awt.Color.MAGENTA);
        var header = t.getTableHeader();
        header.setDraggedColumn(t.getColumnModel().getColumn(1));
        for (int dx : new int[]{-20, 20}) {
            header.setDraggedDistance(dx);
            BufferedImage image = new BufferedImage(400, 60, BufferedImage.TYPE_INT_RGB);
            Graphics2D g = image.createGraphics();
            try { t.paint(g); } finally { g.dispose(); }
            int edge = dx < 0 ? 199 : 99;
            if (image.getRGB(edge, 7) != java.awt.Color.MAGENTA.getRGB()
                    || image.getRGB(199 + dx, 7) != java.awt.Color.MAGENTA.getRGB())
                throw new AssertionError("missing grid line after dragging column by " + dx);
        }
    }

    // JDK-5078557
    static void reloadComboCell() {
        JComboBox<String> box = new JComboBox<>();
        JTable t = new JTable(1, 1);
        t.setDefaultEditor(Object.class, new DefaultCellEditor(box));
        box.addPopupMenuListener(new javax.swing.event.PopupMenuListener() {
            public void popupMenuWillBecomeVisible(javax.swing.event.PopupMenuEvent e) {
                box.removeAllItems();
                box.addItem("first");
                box.addItem("second");
            }
            public void popupMenuWillBecomeInvisible(javax.swing.event.PopupMenuEvent e) {}
            public void popupMenuCanceled(javax.swing.event.PopupMenuEvent e) {}
        });
        if (!t.editCellAt(0, 0)) throw new AssertionError("no editing");
        box.firePopupMenuWillBecomeVisible();
        if (!t.isEditing() || box.getParent() != t || t.getValueAt(0, 0) != null)
            throw new AssertionError("popup preparation committed selection");
        box.setSelectedIndex(1);
        if (t.isEditing() || !"second".equals(t.getValueAt(0, 0)))
            throw new AssertionError("user selection did not commit");
    }

    // JDK-6566185
    static void reusedMenuInvoker() {
        JMenu menu = new JMenu("File");
        menu.add("Open");
        JPopupMenu popup = menu.getPopupMenu();
        JLabel elsewhere = new JLabel("Label");
        popup.setInvoker(elsewhere);
        if (popup.getInvoker() != elsewhere) throw new AssertionError("context invoker");
        menu.menuSelectionChanged(true);
        if (popup.getInvoker() != menu) throw new AssertionError("menu did not reclaim its popup");
        menu.menuSelectionChanged(false);
    }

    // JDK-6584893
    static void tableDragBeyondLastColumn() {
        JTable t = new JTable(100, 3);
        t.setAutoResizeMode(JTable.AUTO_RESIZE_OFF);
        var header = t.getTableHeader();
        for (int i = 0; i < 3; i++) {
            var column = t.getColumnModel().getColumn(i);
            column.setPreferredWidth(100);
            column.setWidth(100);
        }
        t.setDefaultRenderer(Object.class, (table, value, selected, focus, row, column) -> {
            JLabel l = new JLabel();
            l.setOpaque(true);
            l.setBackground(column == 2 ? java.awt.Color.RED : java.awt.Color.WHITE);
            return l;
        });
        JScrollPane pane = new JScrollPane(t);
        pane.setColumnHeaderView(header);
        pane.setSize(450, 180);
        pane.doLayout();
        JViewport viewport = pane.getViewport();
        viewport.doLayout();
        pane.getColumnHeader().doLayout();
        t.doLayout();
        header.doLayout();
        header.setDraggedColumn(t.getColumnModel().getColumn(2));
        header.setDraggedDistance(40);
        var image = new BufferedImage(450, 180, BufferedImage.TYPE_INT_RGB);
        var g = image.createGraphics();
        try { viewport.paint(g); } finally { g.dispose(); }
        if (image.getRGB(320, 8) != java.awt.Color.RED.getRGB())
            throw new AssertionError("dragged cells clipped");
        header.setDraggedColumn(null);
        if (t.getWidth() != 300)
            throw new AssertionError("table did not return to preferred width");
    }

    // JDK-4346879
    static void hiddenFrameMenu() {
        var frame = new JInternalFrame();
        var bar = new JMenuBar();
        var menu = new JMenu("File");
        bar.add(menu);
        frame.setJMenuBar(bar);
        frame.setVisible(true);
        var manager = MenuSelectionManager.defaultManager();
        try {
            manager.setSelectedPath(new MenuElement[] {bar, menu});
            frame.setVisible(false);
            if (manager.getSelectedPath().length != 0)
                throw new AssertionError("menu of hidden internal frame is still active");
            var outside = new JMenuBar();
            frame.setVisible(true);
            manager.setSelectedPath(new MenuElement[] {outside});
            frame.setVisible(false);
            if (manager.getSelectedPath().length != 1)
                throw new AssertionError("unrelated menu closed");
        } finally {
            manager.clearSelectedPath();
        }
    }

    // JDK-4403550
    static void visibleFieldRelayout() {
        class Parent extends JPanel {
            int revalidations;
            public void revalidate() { super.revalidate(); revalidations++; }
        }
        Parent parent = new Parent();
        JTextField field = new JTextField("text");
        parent.add(field);
        field.setVisible(false);
        parent.revalidations = 0;
        field.setVisible(true);
        if (parent.revalidations == 0) throw new AssertionError("field parent layout stale");
    }

    // JDK-5107371
    static void selectedFrameUIKeys() {
        var frame = new JInternalFrame() {
            public boolean isSelected() { return true; }
        };
        frame.updateUI();
        var ui = (javax.swing.plaf.basic.BasicInternalFrameUI) frame.getUI();
        if (!ui.isKeyBindingActive())
            throw new AssertionError("reinstalled internal frame UI lost keyboard shortcuts");
    }

    static void scrollingFieldCaret() {
        var field = new JTextField("WWWWWWWWWWWWWWWWWWWWWWW", 10);
        field.setSize(field.getPreferredSize());
        field.setCaretPosition(field.getDocument().getLength());
        field.setCaretColor(java.awt.Color.RED);
        field.getCaret().setBlinkRate(0);
        field.getCaret().setVisible(true);
        var image = new BufferedImage(field.getWidth(), field.getHeight(), BufferedImage.TYPE_INT_RGB);
        var g = image.createGraphics();
        try {
            field.paint(g);
            field.setScrollOffset(Integer.MAX_VALUE / 2);
            field.paint(g);
        } finally {
            g.dispose();
            field.getCaret().setVisible(false);
        }
        if (field.getScrollOffset() == 0) throw new AssertionError("field did not scroll");
        for (int x = 0; x < image.getWidth(); x++)
            for (int y = 0; y < image.getHeight(); y++)
                if (image.getRGB(x, y) == java.awt.Color.RED.getRGB()) return;
        throw new AssertionError("caret at end clipped");
    }

    // JDK-6529277, JDK-4192122
    static void metalTightFocus() throws Exception {
        var old = UIManager.getLookAndFeel();
        try {
            UIManager.setLookAndFeel(new javax.swing.plaf.metal.MetalLookAndFeel());
            boolean[] focus = {false};
            for (AbstractButton button : new AbstractButton[]{
                    new JCheckBox("Fertigung:") {
                        public boolean hasFocus() { return focus[0]; }
                        public boolean isFocusOwner() { return focus[0]; }
                    },
                    new JButton("Button") {
                        public boolean hasFocus() { return focus[0]; }
                        public boolean isFocusOwner() { return focus[0]; }
                    }}) {
                button.setBorder(BorderFactory.createEmptyBorder());
                button.setMargin(new java.awt.Insets(0, 0, 0, 0));
                button.setHorizontalTextPosition(SwingConstants.LEADING);
                button.setFocusPainted(true);
                var size = button.getPreferredSize();
                int w = size.width, h = size.height;
                button.setSize(size);
                BufferedImage[] images = new BufferedImage[2];
                for (int i = 0; i < 2; i++) {
                    focus[0] = i != 0;
                    images[i] = new BufferedImage(w, h, BufferedImage.TYPE_INT_ARGB);
                    var g = images[i].createGraphics();
                    try {
                        g.setClip(0, 0, w, h);
                        button.paint(g);
                    } finally {
                        g.dispose();
                    }
                }
                for (int y : new int[]{0, h - 1}) {
                    int changed = 0;
                    for (int x = 0; x < w; x++)
                        if (images[0].getRGB(x, y) != images[1].getRGB(x, y)) changed++;
                    if (changed < 5) throw new AssertionError("Missing focus edge " + button.getText() + " " + y);
                }
            }
        } finally {
            UIManager.setLookAndFeel(old);
        }
    }

    // JDK-6477798
    static void metalToolbarOffset() {
        class DragUI extends javax.swing.plaf.metal.MetalToolBarUI {
            Point offset;
            protected void setDragOffset(Point point) { offset = point; }
        }
        for (int axis : new int[]{JToolBar.HORIZONTAL, JToolBar.VERTICAL}) {
            JToolBar bar = new JToolBar(axis);
            DragUI ui = new DragUI();
            bar.setUI(ui);
            bar.add(new JButton("Test"));
            bar.setSize(300, 300);
            boolean horizontal = axis == JToolBar.HORIZONTAL;
            var press = new MouseEvent(bar, MouseEvent.MOUSE_PRESSED, 0, 0,
                    horizontal ? 5 : 270, horizontal ? 270 : 5, 1, false, MouseEvent.BUTTON1);
            for (var listener : bar.getMouseListeners()) listener.mousePressed(press);
            if (ui.offset == null || !new Rectangle(bar.getPreferredSize()).contains(ui.offset))
                throw new AssertionError("Pointer outside toolbar drag window " + ui.offset);
        }
    }

    // JDK-5107627
    static void comboCellPressOrder() {
        JTable table = new JTable(8, 1);
        table.setUI(new javax.swing.plaf.basic.BasicTableUI());
        table.setRowHeight(80);
        table.setAutoscrolls(true);
        JViewport vp = new JViewport();
        vp.setView(table);
        vp.setSize(200, 165);
        vp.doLayout();
        table.doLayout();
        Rectangle cell = table.getCellRect(2, 0, false);
        if (table.getVisibleRect().contains(cell)) throw new AssertionError("Expected a partial row");
        boolean[] received = {false};
        var box = new JComboBox<>(new String[]{"Red", "Green"}) {
            protected void processMouseEvent(MouseEvent e) {
                if (e.getID() == MouseEvent.MOUSE_PRESSED) {
                    if (!table.getVisibleRect().contains(cell))
                        throw new AssertionError("Popup opened before scrolling");
                    received[0] = true;
                }
            }
        };
        table.getColumnModel().getColumn(0).setCellEditor(new DefaultCellEditor(box) {
            public boolean shouldSelectCell(java.util.EventObject e) {
                // Simulate the scroll performed during selection without
                // depending on a window system for the shortcut mask.
                table.scrollRectToVisible(cell);
                return false;
            }
        });
        var event = new MouseEvent(table, MouseEvent.MOUSE_PRESSED, 0, MouseEvent.BUTTON1_DOWN_MASK,
                12, cell.y + 1, 1, false, MouseEvent.BUTTON1);
        for (var listener : table.getMouseListeners()) listener.mousePressed(event);
        if (!received[0]) throw new AssertionError("No press in combo editor");
    }

    // JDK-4222732
    static void titledTableInsets() {
        JTable table = new JTable(2, 2);
        table.setRowHeight(1, 27);
        var original = table.getPreferredSize();
        table.setBorder(BorderFactory.createTitledBorder("Legend"));
        table.setSize(300, 110);
        table.doLayout();
        var border = table.getInsets();
        if (table.getCellRect(0, 0, false).y < border.top
                || table.rowAtPoint(new Point(20, border.top - 1)) != -1
                || table.rowAtPoint(new Point(20, border.top)) != 0
                || table.rowAtPoint(new Point(20, border.top + table.getRowHeight())) != 1
                || table.getPreferredSize().height != original.height + border.top + border.bottom)
            throw new AssertionError("title overlaps table");
        table.setBorder(BorderFactory.createEmptyBorder(7, 4, 12, 19));
        for (boolean rtl : new boolean[] {false, true}) {
            table.applyComponentOrientation(rtl ? java.awt.ComponentOrientation.RIGHT_TO_LEFT
                                                : java.awt.ComponentOrientation.LEFT_TO_RIGHT);
            var header = table.getTableHeader();
            header.applyComponentOrientation(table.getComponentOrientation());
            table.doLayout();
            if (table.getColumnModel().getTotalColumnWidth() != 277
                    || table.getPreferredSize().width != original.width + 23
                    || header.getPreferredSize().width != table.getPreferredSize().width)
                throw new AssertionError("incorrect width including table border");
            for (int i = 0; i < 2; i++) {
                Rectangle cell = table.getCellRect(1, i, true);
                if (cell.x < 4 || cell.x + cell.width > 281
                        || header.getHeaderRect(i).x != cell.x
                        || header.columnAtPoint(cell.getLocation()) != i
                        || table.columnAtPoint(cell.getLocation()) != i)
                    throw new AssertionError("column not aligned " + cell);
            }
            if (table.columnAtPoint(new Point(1, 20)) != -1 ||
                    table.columnAtPoint(new Point(299, 20)) != -1)
                throw new AssertionError("table border hits column");
        }
    }

    // JDK-4821584
    static void defaultsViews() {
        UIDefaults defaults = UIManager.getDefaults();
        UIDefaults layer = UIManager.getLookAndFeelDefaults();
        var keys = defaults.keySet();
        var values = defaults.values();
        var entries = defaults.entrySet();
        Object key = new Object();
        Object first = new Object(), second = new Object();
        try {
            layer.put(key, first);
            defaults.put(key, second);
            if (!keys.contains(key) || !values.contains(second) || values.contains(first))
                throw new AssertionError("layer precedence");
            int count = 0;
            for (var entry : entries) {
                if (entry.getKey() == key) {
                    if (entry.setValue(first) != second || defaults.get(key) != first)
                        throw new AssertionError("entry update");
                    count++;
                }
            }
            if (count != 1 || !keys.remove(key) || defaults.containsKey(key))
                throw new AssertionError("backed defaults");
            String yes = "OptionPane.yesButtonText";
            if (defaults.get(yes) == null || !keys.contains(yes)
                    || !defaults.get(yes).equals(new java.util.HashMap<>(defaults).get(yes)))
                throw new AssertionError("bundle text omitted");
        } finally {
            defaults.remove(key);
        }
    }

    // JDK-6817939
    static void closeComboBeforeAction() {
        class Box extends JComboBox<Object> {
            boolean hidden;
            Box() { super(new Object[]{"A", "B"}); }
            public void setPopupVisible(boolean visible) {
                hidden = !visible;
                super.setPopupVisible(visible);
            }
        }
        class Popup extends javax.swing.plaf.basic.BasicComboPopup {
            Popup(Box combo) { super(combo); }
            void choose() {
                list.setSelectedIndex(1);
                listMouseListener.mouseReleased(new MouseEvent(list, MouseEvent.MOUSE_RELEASED,
                        1, 0, 8, 8, 1, false, MouseEvent.BUTTON1));
            }
        }
        Box combo = new Box();
        Popup popup = new Popup(combo);
        combo.hidden = false;
        int[] actions = {0};
        combo.addActionListener(e -> {
            ++actions[0];
            if (!combo.hidden) throw new AssertionError("combo popup still open during action");
        });
        popup.choose();
        if (actions[0] != 1 || combo.getSelectedIndex() != 1)
            throw new AssertionError("combo selection lost");
    }

    // JDK-8348041
    static void popupOpeningRelease() {
        JMenu child = new JMenu("sub menu");
        JPopupMenu popup = new JPopupMenu();
        popup.add(child);
        child.setSize(100, 20);
        var manager = MenuSelectionManager.defaultManager();
        try {
            manager.setSelectedPath(new MenuElement[]{popup, child});
            for (int button : new int[]{MouseEvent.BUTTON3, MouseEvent.BUTTON1}) {
                child.dispatchEvent(new MouseEvent(child, MouseEvent.MOUSE_RELEASED,
                        1, 0, 4, 6, 1, false, button));
                if (manager.getSelectedPath().length != (button == MouseEvent.BUTTON3 ? 2 : 0))
                    throw new AssertionError("unexpected path after button " + button);
            }
        } finally {
            manager.clearSelectedPath();
        }
    }

    // JDK-8019279
    static void htmlLabelHeightAfterResize() {
        var label = new JLabel("<html>" + "The quick brown fox jumps over the lazy dog. ".repeat(18));
        label.setBorder(BorderFactory.createLineBorder(java.awt.Color.RED));
        int naturalWidth = label.getPreferredSize().width;
        var image = new BufferedImage(540, 700, BufferedImage.TYPE_INT_RGB);
        Runnable paint = () -> {
            var g = image.createGraphics();
            try { label.paint(g); } finally { g.dispose(); }
        };
        label.setSize(200, 700);
        paint.run();
        int narrow = label.getPreferredSize().height;
        label.setSize(540, 700);
        int beforePaint = label.getPreferredSize().height;
        paint.run();
        if (beforePaint >= narrow || beforePaint != label.getPreferredSize().height
                || label.getPreferredSize().width != naturalWidth)
            throw new AssertionError("stale HTML label height " + narrow + "/" + beforePaint);
    }

    // JDK-6660840
    static void nimbusSystemMenu() throws Exception {
        var old = UIManager.getLookAndFeel();
        var factory = PopupFactory.getSharedInstance();
        try {
            UIManager.setLookAndFeel(new javax.swing.plaf.nimbus.NimbusLookAndFeel());
            int[] menuRight = {-1};
            PopupFactory.setSharedInstance(new PopupFactory() {
                public Popup getPopup(java.awt.Component owner, java.awt.Component contents, int x, int y) {
                    menuRight[0] = x + contents.getPreferredSize().width;
                    return new Popup() {
                        public void show() {}
                        public void hide() {}
                    };
                }
            });
            var frame = new JInternalFrame("RTL", true, true, true, true) {
                public Point getLocationOnScreen() { return new Point(0, 0); }
            };
            frame.applyComponentOrientation(java.awt.ComponentOrientation.RIGHT_TO_LEFT);
            frame.setSize(400, 250);
            frame.doLayout();
            var title = ((javax.swing.plaf.basic.BasicInternalFrameUI) frame.getUI()).getNorthPane();
            title.doLayout();
            for (var button : title.getComponents()) {
                if (!"InternalFrameTitlePane.menuButton".equals(button.getName())) continue;
                var press = new MouseEvent(button, MouseEvent.MOUSE_PRESSED, 0, 0, 1, 1, 1, false);
                for (var listener : button.getMouseListeners()) listener.mousePressed(press);
                int right = SwingUtilities.convertPoint(button, button.getWidth(), 0, frame).x;
                if (menuRight[0] != right)
                    throw new AssertionError("RTL menu right " + menuRight[0] + " vs " + right);
                return;
            }
            throw new AssertionError("Missing internal frame menu button");
        } finally {
            MenuSelectionManager.defaultManager().clearSelectedPath();
            PopupFactory.setSharedInstance(factory);
            UIManager.setLookAndFeel(old);
        }
    }

    // JDK-6474775
    static void internalFrameTitleCrossing() {
        JInternalFrame frame = new JInternalFrame("Title");
        var ui = new javax.swing.plaf.basic.BasicInternalFrameUI(frame);
        frame.setUI(ui);
        frame.setSize(320, 150);
        frame.doLayout();
        JComponent title = ui.getNorthPane();
        Point expected = SwingUtilities.convertPoint(title, 10, 5, frame);
        var events = new ArrayList<MouseEvent>();
        frame.addMouseListener(new java.awt.event.MouseAdapter() {
            public void mouseEntered(MouseEvent e) { events.add(e); }
            public void mouseExited(MouseEvent e) { events.add(e); }
        });
        for (int id : new int[] {MouseEvent.MOUSE_ENTERED, MouseEvent.MOUSE_EXITED}) {
            title.dispatchEvent(new MouseEvent(title, id, 0, 0, 10, 5, 10, 5, 0,
                    false, MouseEvent.NOBUTTON));
        }
        if (events.size() != 2 || events.get(0).getID() != MouseEvent.MOUSE_ENTERED
                || events.get(1).getID() != MouseEvent.MOUSE_EXITED) {
            throw new AssertionError("JDK-6474775 title crossing " + events);
        }
        for (MouseEvent event : events) {
            if (event.getSource() != frame || !expected.equals(event.getPoint())) {
                throw new AssertionError("JDK-6474775 frame coordinates " + event);
            }
        }
    }

    // JDK-5070399
    static void internalDialogHiddenOwner() throws Exception {
        var owner = new JDesktopPane();
        owner.setVisible(false);
        var dialog = new JInternalFrame() {
            public boolean isShowing() {
                return isVisible() && getParent() != null && getParent().isVisible();
            }
        };
        owner.add(dialog);
        var show = JOptionPane.class.getDeclaredMethod("showInternalDialog", JInternalFrame.class);
        show.setAccessible(true);
        show.invoke(null, dialog);
        if (!owner.isVisible() || !dialog.isSelected()) {
            throw new AssertionError("JDK-5070399 dialog not selected after revealing owner");
        }
        dialog.dispose();
    }

    // JDK-4478121, JDK-4368107
    static void tableEditorDescenders() {
        checkEditorInk("gjpqy ggjpy", 160);
        checkEditorInk("هذا يوم لطيف זה יום נעים", 320);
        checkEditorInk("تفاح أحمر كبير BIG RED APPLES", 320);
    }

    static void checkEditorInk(String text, int width) {
        var table = new JTable(new String[][]{{text}}, new String[]{"Text"});
        table.setSize(width, table.getRowHeight());
        table.doLayout();
        if (!table.editCellAt(0, 0)) throw new AssertionError("editor unavailable");
        var field = (JTextField)table.getEditorComponent();
        field.setForeground(java.awt.Color.RED);
        field.setBackground(java.awt.Color.WHITE);
        field.select(0, 0);
        int[] ink = new int[2];
        for (int n = 0; n < 2; n++) {
            if (n == 1) field.setSize(field.getWidth(), field.getHeight() + 18);
            field.doLayout();
            var image = new BufferedImage(field.getWidth(), field.getHeight(), BufferedImage.TYPE_INT_RGB);
            var g = image.createGraphics();
            try { field.paint(g); } finally { g.dispose(); }
            for (int y = 0; y < image.getHeight(); y++) {
                for (int x = 3; x < image.getWidth() - 2; x++) {
                    java.awt.Color color = new java.awt.Color(image.getRGB(x, y));
                    if (color.getRed() > color.getGreen() + 32) ink[n]++;
                }
            }
        }
        if (ink[0] == 0 || ink[0] != ink[1])
            throw new AssertionError("clipped text in editor " + ink[0] + "/" + ink[1]);
    }

    // JDK-6532380
    static void tableResizeCursorOverBody() {
        JTable table = new JTable(3, 2);
        table.setSize(200, 48);
        table.doLayout();
        var header = table.getTableHeader();
        header.setSize(200, 20);
        var cursor = java.awt.Cursor.getPredefinedCursor(java.awt.Cursor.HAND_CURSOR);
        table.setCursor(cursor);
        header.dispatchEvent(new MouseEvent(header, MouseEvent.MOUSE_PRESSED,
                1, MouseEvent.BUTTON1_DOWN_MASK, 99, 8, 1, false, MouseEvent.BUTTON1));
        if (header.getResizingColumn() == null || table.getCursor().getType() != java.awt.Cursor.E_RESIZE_CURSOR)
            throw new AssertionError("resize cursor missing over rows");
        header.dispatchEvent(new MouseEvent(header, MouseEvent.MOUSE_RELEASED,
                2, 0, 114, 55, 1, false, MouseEvent.BUTTON1));
        if (table.getCursor() != cursor) throw new AssertionError("table cursor lost");
    }

    // JDK-6501651. Check the span actually used by the print view.
    static void printTextAdvances() throws Exception {
        var pane = new JTextPane();
        var spans = new float[2];
        pane.setEditorKit(new StyledEditorKit() {
            @Override
            public ViewFactory getViewFactory() {
                ViewFactory base = super.getViewFactory();
                return elem -> {
                    if (!AbstractDocument.ContentElementName.equals(elem.getName()))
                        return base.create(elem);
                    return new LabelView(elem) {
                        @Override
                        public void paint(java.awt.Graphics graphics, java.awt.Shape shape) {
                            int start = getStartOffset();
                            int end = Math.min(getEndOffset(), getDocument().getLength());
                            if (end > start) {
                                var context = ((Graphics2D) graphics).getFontRenderContext();
                                spans[0] = getPartialSpan(start, end);
                                spans[1] = new java.awt.font.TextLayout(getText(start, end).toString(),
                                        getFont(), context).getAdvance();
                            }
                            super.paint(graphics, shape);
                        }
                    };
                };
            }
        });
        pane.getDocument().putProperty("i18n", Boolean.TRUE);
        pane.setText("iiiiiiiiiiiiiiiiiiimmmmmmmmm");
        var graphics = new BufferedImage(1224, 1584, BufferedImage.TYPE_INT_RGB).createGraphics();
        try {
            graphics.scale(2, 2);
            graphics.setRenderingHint(RenderingHints.KEY_FRACTIONALMETRICS, RenderingHints.VALUE_FRACTIONALMETRICS_ON);
            pane.getPrintable(null, null).print(graphics, new java.awt.print.PageFormat(), 0);
        } finally { graphics.dispose(); }
        if (spans[1] <= 0 || Math.abs(spans[0] - spans[1]) > 0.05)
            throw new AssertionError("print text advances " + spans[0] + "/" + spans[1]);
    }

    // JDK-8172336
    static void longPlainParagraph() throws Exception {
        JEditorPane pane = new JEditorPane();
        Document doc = pane.getDocument();
        doc.putProperty("i18n", Boolean.TRUE);
        pane.setSize(480, 320);
        List<Integer> inserts = new ArrayList<>();
        doc.addDocumentListener(new javax.swing.event.DocumentListener() {
            public void insertUpdate(javax.swing.event.DocumentEvent e) { inserts.add(e.getLength()); }
            public void removeUpdate(javax.swing.event.DocumentEvent e) {}
            public void changedUpdate(javax.swing.event.DocumentEvent e) {}
        });
        String text = "abcdefgh".repeat(2048) + "xyz";
        for (String value : new String[]{text, text.replace('h', ' '), text + "\nend\n"}) {
            inserts.clear();
            pane.setText(value);
            if (!inserts.equals(List.of(value.length())) || !pane.getText().equals(value)) {
                throw new AssertionError("JDK-8172336 insert sizes " + inserts);
            }
        }
        for (String eol : new String[]{"\r\n", "\r", "\n"}) {
            String value = "x".repeat(4095) + eol + "end" + eol;
            pane.setText(value);
            if (!eol.equals(doc.getProperty(DefaultEditorKit.EndOfLineStringProperty))
                    || !pane.getText().equals(value)
                    || !doc.getText(0, doc.getLength()).equals(value.replace(eol, "\n"))) {
                throw new AssertionError("JDK-8172336 newline conversion");
            }
        }
        pane.setText("");
        if (doc.getLength() != 0) throw new AssertionError("JDK-8172336 empty input");
        pane.setText("x");
        pane.setText(null);
        if (doc.getLength() != 0) throw new AssertionError("JDK-8172336 null input");

        ((PlainDocument) doc).setDocumentFilter(new DocumentFilter() {
            public void insertString(FilterBypass fb, int offset, String s, AttributeSet attributes)
                    throws BadLocationException {
                fb.insertString(offset, s.substring(0, 1), attributes);
            }
        });
        pane.setText(text);
        if (!pane.getText().equals("aaaax")) throw new AssertionError("JDK-8172336 filter");
        pane.setDocument(new PlainDocument() {
            public void insertString(int offset, String s, AttributeSet attributes)
                    throws BadLocationException {
                super.insertString(offset, s.substring(0, 1), attributes);
            }
        });
        pane.setText(text);
        if (!pane.getText().equals("aaaax")) throw new AssertionError("JDK-8172336 custom document");
        pane.setEditorKit(new DefaultEditorKit() {
            public void read(java.io.Reader in, Document dst, int pos) throws BadLocationException {
                dst.insertString(pos, "custom", null);
            }
        });
        pane.setText(text);
        if (!pane.getText().equals("custom")) throw new AssertionError("JDK-8172336 custom editor kit");
    }

    // JDK-5097047. The direction-aware painter must shape glyphs at
    // the actual scale, as a TextLayout created for the target does.
    static void scaledGlyphPositions() throws Exception {
        var pane = new JEditorPane();
        pane.setEditorKit(new StyledEditorKit());
        pane.getDocument().putProperty("i18n", Boolean.TRUE);
        var attrs = new SimpleAttributeSet();
        StyleConstants.setFontFamily(attrs, "Tahoma");
        StyleConstants.setFontSize(attrs, 12);
        pane.getDocument().insertString(0, "Shellbook", attrs);
        pane.setSize(180, 60);
        var canvas = new BufferedImage(180, 60, BufferedImage.TYPE_INT_RGB);
        var g = canvas.createGraphics();
        try { pane.paint(g); } finally { g.dispose(); }
        View v = pane.getUI().getRootView(pane);
        while (v.getViewCount() > 0) v = v.getView(0);
        var glyph = (GlyphView) v;
        var painter = glyph.getGlyphPainter();
        var actual = new BufferedImage(270, 90, BufferedImage.TYPE_INT_RGB);
        var expected = new BufferedImage(270, 90, BufferedImage.TYPE_INT_RGB);
        g = actual.createGraphics();
        var ref = expected.createGraphics();
        try {
            g.scale(1.5, 1.5);
            ref.scale(1.5, 1.5);
            painter.paint(glyph, g, new Rectangle(0, 0, 180, 60), 0, glyph.getEndOffset());
            var layout = new java.awt.font.TextLayout("Shellbook", glyph.getFont(), ref.getFontRenderContext());
            layout.draw(ref, 0, painter.getHeight(glyph) - painter.getDescent(glyph));
        } finally { g.dispose(); ref.dispose(); }
        for (int y = 0; y < actual.getHeight(); y++)
            for (int x = 0; x < actual.getWidth(); x++)
                if (actual.getRGB(x, y) != expected.getRGB(x, y))
                    throw new AssertionError("scaled glyph at " + x + "/" + y);
    }

    // JDK-6458091. A print shell has no native peers. Both the checkbox
    // and its check mark must still appear on the printed page.
    static void printHtmlCheckbox() throws Exception {
        int[][] pixels = new int[2][];
        for (int i = 0; i < 2; i++) {
            JEditorPane pane = new JEditorPane("text/html",
                    "<form><input type='checkbox'" + (i == 0 ? "" : " checked") + ">Mark</form>");
            pane.setEditable(false);
            pane.setSize(300, 100);
            var page = new java.awt.print.Paper();
            page.setSize(300, 100);
            page.setImageableArea(0, 0, 300, 100);
            var format = new java.awt.print.PageFormat();
            format.setPaper(page);
            var image = new BufferedImage(300, 100, BufferedImage.TYPE_INT_RGB);
            var g = image.createGraphics();
            try {
                g.setColor(java.awt.Color.WHITE);
                g.fillRect(0, 0, 300, 100);
                g.setClip(0, 0, 300, 100);
                if (pane.getPrintable(null, null).print(g, format, 0) != java.awt.print.Printable.PAGE_EXISTS)
                    throw new AssertionError("missing HTML page");
            } finally {
                g.dispose();
            }
            pixels[i] = image.getRGB(0, 0, 300, 100, null, 0, 300);
        }
        if (java.util.Arrays.equals(pixels[0], pixels[1]))
            throw new AssertionError("missing printed check mark");
    }

    // JDK-8013765. Deliver image dimensions after scrolling to the
    // fragment, then let the EDT process the resulting layout.
    static void delayedAnchorImage() throws Exception {
        class DelayedImage extends BufferedImage {
            java.awt.image.ImageObserver observer;
            boolean loaded;
            DelayedImage() { super(32, 140, TYPE_INT_RGB); }
            public int getHeight(java.awt.image.ImageObserver o) {
                if (o != null) observer = o;
                return loaded ? 140 : -1;
            }
        }
        for (boolean moved : new boolean[]{false, true}) {
            JEditorPane[] panes = new JEditorPane[1];
            int[] initial = new int[1];
            SwingUtilities.invokeAndWait(() -> {
                try {
                    var pane = panes[0] = new JEditorPane();
                    pane.setContentType("text/html");
                    pane.setEditable(false);
                    var doc = (HTMLDocument) pane.getDocument();
                    var page = java.net.URI.create("file:/anchor.html#dest").toURL();
                    var image = new DelayedImage();
                    var cache = new java.util.Hashtable<java.net.URL, java.awt.Image>();
                    cache.put(java.net.URI.create("file:/image.png").toURL(), image);
                    doc.putProperty("imageCache", cache);
                    doc.putProperty(Document.StreamDescriptionProperty, page);
                    pane.getEditorKit().read(new StringReader("<html><body><img src='file:/image.png'>"
                            + "<br>before".repeat(20) + "<p><a name='dest'>TARGET</a></p>"
                            + "after<br>".repeat(30) + "</body></html>"), doc, 0);
                    var viewport = new JViewport();
                    viewport.setSize(340, 200);
                    viewport.setView(pane);
                    pane.setSize(340, 200);
                    viewport.doLayout();
                    pane.scrollToReference("dest");
                    initial[0] = viewport.getViewPosition().y;
                    if (moved) viewport.setViewPosition(new Point(0, initial[0] - 20));
                    if (initial[0] < 20 || image.observer == null) throw new AssertionError("anchor setup");
                    image.loaded = true;
                    image.observer.imageUpdate(image, java.awt.image.ImageObserver.HEIGHT, 0, 0, 32, 140);
                    viewport.doLayout();
                } catch (Exception e) { throw new AssertionError(e); }
            });
            SwingUtilities.invokeAndWait(() -> {
                var pane = panes[0];
                try {
                    int target = (int) pane.modelToView2D(pane.getCaretPosition()).getY();
                    int actual = ((JViewport) pane.getParent()).getViewPosition().y;
                    if (target <= initial[0] || actual != (moved ? initial[0] - 20 : target))
                        throw new AssertionError("anchor " + initial[0] + "/" + target + "/" + actual);
                } catch (BadLocationException e) { throw new AssertionError(e); }
            });
        }
    }


    // JDK-6594760
    static void nimbusMenuDescender() throws Exception {
        var old = UIManager.getLookAndFeel();
        try {
            UIManager.setLookAndFeel(new javax.swing.plaf.nimbus.NimbusLookAndFeel());
            JMenuItem item = new JMenuItem("J");
            item.setFont(new java.awt.Font("DejaVu Sans", java.awt.Font.PLAIN, 12));
            item.setSize(100, item.getPreferredSize().height);
            int h = item.getHeight();
            BufferedImage[] images = new BufferedImage[3];
            for (int i = 0; i < images.length; i++) {
                item.setText(i == 0 ? " " : "J");
                if (i == 2) item.setMnemonic('J');
                images[i] = new BufferedImage(100, h, BufferedImage.TYPE_INT_ARGB);
                var g = images[i].createGraphics();
                try {
                    g.setClip(0, 0, 100, h);
                    item.paint(g);
                } finally {
                    g.dispose();
                }
            }
            int bottom = -1, underline = h;
            for (int y = 0; y < h; y++) {
                for (int x = 0; x < 100; x++) {
                    int glyph = images[1].getRGB(x, y);
                    if (images[0].getRGB(x, y) != glyph) bottom = y;
                    if (images[2].getRGB(x, y) != glyph) underline = Math.min(underline, y);
                }
            }
            if (bottom < 0 || underline == h || underline <= bottom) {
                throw new AssertionError("JDK-6594760 glyph bottom " + bottom + ", underline " + underline);
            }
        } finally {
            UIManager.setLookAndFeel(old);
        }
    }

    // JDK-8327785
    static void layerBorder() {
        int[] count = {0};
        JPanel child = new JPanel();
        child.setOpaque(false);
        child.setBorder(new javax.swing.border.EmptyBorder(1, 1, 1, 1) {
            public void paintBorder(java.awt.Component c, java.awt.Graphics g,
                                    int x, int y, int w, int h) {
                count[0]++;
            }
        });
        JLayer<JPanel> layer = new JLayer<>(child);
        layer.setSize(100, 100);
        layer.doLayout();
        var g = new BufferedImage(100, 100, 2).createGraphics();
        layer.paint(g);
        g.dispose();
        if (count[0] != 1) throw new AssertionError("border count " + count[0]);
    }

    // JDK-8391317
    static void splitOrientation() {
        for (boolean single : new boolean[]{false, true}) {
            JPanel left = new JPanel(), right = single ? null : new JPanel();
            JSplitPane pane = new JSplitPane(JSplitPane.HORIZONTAL_SPLIT, left, right);
            int[] removals = {0};
            pane.addContainerListener(new java.awt.event.ContainerAdapter() {
                public void componentRemoved(java.awt.event.ContainerEvent e) { removals[0]++; }
            });
            pane.setComponentOrientation(java.awt.ComponentOrientation.LEFT_TO_RIGHT);
            if (removals[0] != 0 || pane.getLeftComponent() != left || pane.getRightComponent() != right)
                throw new AssertionError("initial direction " + removals[0]);
            pane.setComponentOrientation(java.awt.ComponentOrientation.RIGHT_TO_LEFT);
            if (pane.getLeftComponent() != right || pane.getRightComponent() != left)
                throw new AssertionError("right to left");
            pane.setComponentOrientation(java.awt.ComponentOrientation.LEFT_TO_RIGHT);
            if (pane.getLeftComponent() != left || pane.getRightComponent() != right)
                throw new AssertionError("left to right");
        }
    }

    // JDK-6874158
    static void tabBase() {
        var icon = new ImageIcon(new BufferedImage(10, 48, 2));
        JTabbedPane changed = new JTabbedPane(), original = new JTabbedPane();
        original.addTab("Tab", icon, new JPanel());
        changed.addTab("Tab", new JPanel());
        changed.getBaseline(300, 200);
        changed.setIconAt(0, icon);
        if (changed.getBaseline(300, 200) != original.getBaseline(300, 200))
            throw new AssertionError("old baseline");
    }

    // JDK-6560948, JDK-6415721
    static void hangingIndent() throws Exception {
        for (String text : new String[]{"ab", "A long line with a hanging indent"}) {
            JTextPane pane = new JTextPane();
            pane.setBorder(null);
            pane.setOpaque(false);
            pane.setFont(new java.awt.Font("Dialog", 0, 16));
            pane.setForeground(new java.awt.Color(0, 0, 0, 100));
            pane.setText(text);
            var attrs = new SimpleAttributeSet();
            StyleConstants.setFirstLineIndent(attrs, -50);
            StyleConstants.setLeftIndent(attrs, 60);
            pane.getStyledDocument().setParagraphAttributes(0, text.length(), attrs, false);
            pane.setSize(400, 80);
            for (int width : new int[] {400, 45}) {
                var image = new BufferedImage(400, 80, BufferedImage.TYPE_INT_ARGB);
                Graphics2D g = image.createGraphics();
                g.setClip(0, 0, width, 80);
                pane.paint(g);
                g.dispose();
                int max = 0;
                for (int x = 0; x < 45; x++) for (int y = 0; y < 60; y++)
                    max = Math.max(max, image.getRGB(x, y) >>> 24);
                if (max == 0 || max > 100)
                    throw new AssertionError("indent " + text + " clip " + width + " alpha " + max);
            }
        }
    }

    // JDK-8165128, JDK-6572822
    static void sortAnchor(int operation) {
        DefaultTableModel model = new DefaultTableModel(new Object[][]{{"a"},{"b"},{"c"},{"d"}},
                new String[]{"value"});
        JTable table = new JTable(model);
        TableRowSorter<DefaultTableModel> sorter = new TableRowSorter<>(model);
        sorter.setSortsOnUpdates(true);
        table.setRowSorter(sorter);
        if (operation == 0) sorter.toggleSortOrder(0);
        table.setRowSelectionInterval(1, 2);
        switch (operation) {
            case 0 -> model.fireTableRowsUpdated(1, 1);
            case 1 -> model.insertRow(0, new Object[]{"first"});
            case 2 -> model.removeRow(0);
            case 3 -> sorter.setRowFilter(RowFilter.regexFilter("[bc]"));
        }
        int anchor = switch (operation) {case 0 -> 1; case 1 -> 2; default -> 0;};
        var selection = table.getSelectionModel();
        if (!selection.isSelectedIndex(anchor) || !selection.isSelectedIndex(anchor + 1)
                || selection.getAnchorSelectionIndex() != anchor || selection.getLeadSelectionIndex() != anchor + 1)
            throw new AssertionError("sort anchor " + operation);
    }

    // JDK-6521138
    static void replaceHeader() {
        JTable table = new JTable(2, 2);
        JScrollPane scroll = new JScrollPane(table);
        scroll.setColumnHeaderView(table.getTableHeader());
        var next = new javax.swing.table.JTableHeader(table.getColumnModel());
        table.setTableHeader(next);
        if (scroll.getColumnHeader().getView() != next) throw new AssertionError("old header");
        table.setTableHeader(null);
        if (scroll.getColumnHeader().getView() != null) throw new AssertionError("header not cleared");
        JLabel custom = new JLabel("Custom");
        scroll.setColumnHeaderView(custom);
        table.setTableHeader(next);
        if (scroll.getColumnHeader().getView() != custom) throw new AssertionError("custom header");
    }

    // JDK-6290972, JDK-6717787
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

    // JDK-8358551
    static void accessibleMenuPath() {
        JMenuBar bar = new JMenuBar();
        JMenu parent = bar.add(new JMenu("parent"));
        JMenu sub = new JMenu("sub");
        JMenu leaf = new JMenu("leaf");
        parent.add(sub);
        sub.add(leaf);
        MenuSelectionManager manager = MenuSelectionManager.defaultManager();
        try {
            AccessibleSelection selection = parent.getAccessibleContext().getAccessibleSelection();
            sub.getAccessibleContext().getAccessibleSelection().addAccessibleSelection(0);
            if (selection.getAccessibleSelectionCount() != 1 || selection.getAccessibleSelection(0) != sub)
                throw new AssertionError("sub menu");
            selection.removeAccessibleSelection(0);
            if (selection.getAccessibleSelectionCount() != 0 || selection.isAccessibleChildSelected(0)
                    || !java.util.Arrays.equals(manager.getSelectedPath(),
                            new MenuElement[]{bar, parent, parent.getPopupMenu()}))
                throw new AssertionError("incorrect menu path after removal");
            selection.addAccessibleSelection(0);
            selection.clearAccessibleSelection();
            if (!java.util.Arrays.equals(manager.getSelectedPath(),
                    new MenuElement[]{bar, parent, parent.getPopupMenu()}))
                throw new AssertionError("incorrect menu path after clear");
        } finally {
            manager.clearSelectedPath();
        }
    }

    // JDK-6618963
    static void menuConstraints() {
        JMenu menu = new JMenu();
        JLabel a = new JLabel("a"), b = new JLabel("b"), c = new JLabel("c");
        menu.add(a, (Object)null);
        menu.add("name", b);
        menu.add(c, null, 1);
        if (!java.util.Arrays.equals(menu.getMenuComponents(), new java.awt.Component[]{a,c,b})
                || menu.getComponentCount() != 0)
            throw new AssertionError("menu constraints");
    }

    // JDK-6459788
    static void rendererColors() {
        var renderer = new javax.swing.table.DefaultTableCellRenderer();
        var table = new JTable(1, 1);
        renderer.setForeground(java.awt.Color.MAGENTA);
        renderer.setBackground(java.awt.Color.ORANGE);
        renderer.getTableCellRendererComponent(table, "row", true, false, 0, 0);
        renderer.updateUI();
        renderer.getTableCellRendererComponent(table, "row", false, false, 0, 0);
        if (!java.awt.Color.MAGENTA.equals(renderer.getForeground())
                || !java.awt.Color.ORANGE.equals(renderer.getBackground()))
            throw new AssertionError("renderer colors");
    }

    // JDK-8214190
    static void buttonVariants() {
        JButton button = new JButton();
        var small = new BufferedImage(8, 8, 2);
        var big = new BufferedImage(16, 16, 2);
        var other = new BufferedImage(16, 16, 2);
        button.setDisabledIcon(new ImageIcon(new java.awt.image.BaseMultiResolutionImage(small, big)));
        button.setEnabled(false);
        int frame = java.awt.image.ImageObserver.FRAMEBITS;
        if (!button.imageUpdate(big, frame, 0, 0, 16, 16)
                || !button.imageUpdate(small, frame, 0, 0, 8, 8)
                || button.imageUpdate(other, frame, 0, 0, 16, 16))
            throw new AssertionError("image variant");
    }

    // JDK-8288887
    static void tabButtonInsets() {
        for (int edge : new int[]{JTabbedPane.TOP, JTabbedPane.BOTTOM}) {
            JTabbedPane pane = new JTabbedPane(edge, JTabbedPane.SCROLL_TAB_LAYOUT);
            pane.setUI(new javax.swing.plaf.basic.BasicTabbedPaneUI());
            pane.setBorder(BorderFactory.createEmptyBorder(2, 20, 2, 3));
            for (int i = 0; i < 8; i++) pane.addTab("Page " + i, new JPanel());
            pane.setSize(200, 100);
            pane.doLayout();
            int end = 0;
            for (var child : pane.getComponents()) {
                if (child instanceof JButton && child.isVisible())
                    end = Math.max(end, child.getX() + child.getWidth());
            }
            if (end != 197) throw new AssertionError("tab button edge " + end);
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

    // JDK-5011207
    static class CaseRename {
        static class Entry extends File {
            final boolean collision;
            Entry(File root, String name, boolean collision) {
                super(root,name);
                this.collision = collision;
            }
            public boolean exists() { return true; }
            public boolean isDirectory() { return false; }
            public boolean isFile() { return true; }
            public String getCanonicalPath() { return collision ? getPath() : getPath().toLowerCase(java.util.Locale.ROOT); }
            public boolean equals(Object other) {return other instanceof Entry && getPath().equalsIgnoreCase(((Entry)other).getPath());}
            public int hashCode() {return getPath().toLowerCase(java.util.Locale.ROOT).hashCode();}
            public boolean renameTo(File dest) { renamed = dest.getName(); return true; }
        }
        static String renamed;
        static JTable find(java.awt.Container c) {
            for(java.awt.Component child:c.getComponents()){
                if(child instanceof JTable) return (JTable)child;
                if(child instanceof java.awt.Container) { JTable table=find((java.awt.Container)child); if(table!=null)return table; }
            }
            return null;
        }
        static void check(boolean collision)throws Exception {
            File root=new File(".").getCanonicalFile();
            Entry old=new Entry(root,"old.txt",false);
            FileSystemView view=new FileSystemView(){
                public File createNewFolder(File f){throw new UnsupportedOperationException();}
                public File getDefaultDirectory(){return root;}
                public File[] getFiles(File dir,boolean hidden){return new File[]{old};}
                public File createFileObject(File dir,String name){
                    if("OLD.txt".equals(name))return new Entry(root,name,collision);
                    return super.createFileObject(dir,name);
                }
            };
            JTable[] table=new JTable[1];
            SwingUtilities.invokeAndWait(()->{
                JFileChooser fc=new JFileChooser(root,view);
                fc.getActionMap().get("viewTypeDetails").actionPerformed(new java.awt.event.ActionEvent(fc,0,""));
                table[0]=find(fc);
            });
            for(int i=0;i<100;i++){
                boolean[] ready={false};
                SwingUtilities.invokeAndWait(()->ready[0]=table[0].getRowCount()>0);
                if(ready[0])break;
                Thread.sleep(20);
            }
            SwingUtilities.invokeAndWait(()->{
                renamed=null;
                Object entry=table[0].getModel().getValueAt(0,0);
                if(entry!=old)throw new AssertionError(entry);
                try{table[0].getModel().setValueAt("OLD.txt",0,0);}
                catch (java.awt.HeadlessException exists) { if (!collision) throw exists; }
                if (collision ? renamed != null : !"OLD.txt".equals(renamed)) throw new AssertionError("Rename conflict");
            });
        }
    }

    // JDK-5011212. Model a case-insensitive directory on any platform.
    static void fileNameCase() throws Exception {
        File root = new File(".").getCanonicalFile();
        class Entry extends File {
            Entry(String name) { super(root, name); }
            public boolean equals(Object o) {
                return o instanceof Entry && getPath().equalsIgnoreCase(((File)o).getPath());
            }
            public int hashCode() { return getPath().toLowerCase(java.util.Locale.ROOT).hashCode(); }
        }
        class Directory extends FileSystemView {
            volatile String name;
            public File createNewFolder(File f) { throw new UnsupportedOperationException(); }
            public File getDefaultDirectory() { return root; }
            public File[] getFiles(File dir, boolean hidden) {
                return name == null ? new File[0] : new File[]{new Entry(name)};
            }
        }
        Directory directory = new Directory();
        var model = new javax.swing.plaf.basic.BasicDirectoryModel[1];
        SwingUtilities.invokeAndWait(() -> {
            JFileChooser chooser = new JFileChooser(root, directory);
            model[0] = new javax.swing.plaf.basic.BasicDirectoryModel(chooser);
        });
        for (String name : List.of("lower.txt", "LOWER.txt")) {
            var done = new java.util.concurrent.CountDownLatch(1);
            java.beans.PropertyChangeListener listener = e -> {
                if ("busy".equals(e.getPropertyName()) && Boolean.FALSE.equals(e.getNewValue())) done.countDown();
            };
            SwingUtilities.invokeAndWait(() -> {
                directory.name = name;
                model[0].addPropertyChangeListener(listener);
                model[0].validateFileCache();
            });
            if (!done.await(5, java.util.concurrent.TimeUnit.SECONDS)) throw new AssertionError("Scan timeout");
            SwingUtilities.invokeAndWait(() -> {
                model[0].removePropertyChangeListener(listener);
                if (model[0].getSize() != 1 || !name.equals(((File)model[0].getElementAt(0)).getName()))
                    throw new AssertionError("Stale filename after scan " + name);
            });
        }
    }

    // JDK-6724193. The public root view may be laid out directly while a
    // background parser is appending to the same HTML document.
    static void asyncHtmlLayout() throws Exception {
        var doc = new HTMLDocument();
        doc.setAsynchronousLoadPriority(Thread.NORM_PRIORITY);
        var root = new javax.swing.text.View[1];
        SwingUtilities.invokeAndWait(() -> {
            JEditorPane pane = new JEditorPane();
            pane.setContentType("text/html");
            pane.setDocument(doc);
            root[0] = pane.getUI().getRootView(pane);
        });
        var kit = new javax.swing.text.html.HTMLEditorKit();
        var started = new java.util.concurrent.CountDownLatch(1);
        var loader = new java.util.concurrent.FutureTask<Void>(() -> {
            String html = "<html><body>" + "<p>Item <a href='#a'>longer label</a></p>".repeat(120)
                    + "</body></html>";
            started.countDown();
            kit.read(new StringReader(html), doc, 0);
            return null;
        });
        Thread thread = new Thread(loader, "HTML test loader");
        thread.setDaemon(true);
        thread.start();
        started.await();
        for (int i = 0; i < 50; i++) {
            int width = 120 + 35 * (i % 5);
            SwingUtilities.invokeAndWait(() -> {
                root[0].setSize(width, Short.MAX_VALUE);
                root[0].getPreferredSpan(javax.swing.text.View.Y_AXIS);
            });
            if (loader.isDone()) break;
        }
        loader.get(10, java.util.concurrent.TimeUnit.SECONDS);
        if (doc.getLength() < 120) throw new AssertionError("incomplete page");
    }

    // JDK-6523423. The runner starts this case with a UTF-16 default.
    static void importAsciiStyleSheet() throws Exception {
        var css = Files.createTempFile("sheet", ".css");
        try {
            Files.writeString(css, "body { color: #334455; }", java.nio.charset.StandardCharsets.US_ASCII);
            var sheet = new javax.swing.text.html.StyleSheet();
            sheet.importStyleSheet(css.toUri().toURL());
            if (sheet.getStyle("body") == null) throw new AssertionError("missing ASCII CSS rule");
        } finally {
            Files.deleteIfExists(css);
        }
    }

    public static void main(String[] args) throws Exception {
        if (args.length == 1 && args[0].equals("ascii-css")) {
            importAsciiStyleSheet();
            return;
        }
        asyncHtmlLayout();
        fileNameCase();
        CaseRename.check(false);
        CaseRename.check(true);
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
                for (int operation = 0; operation < 4; operation++) sortAnchor(operation);
                inheritedBackground();
                copyBreaks();
                nimbusLayout();
                closedOnce();
                cellAlign();
                frameMargins();
                motifClose();
                scrolledDialog();
                tallTabs();
                resizeBorder();
                fontFamily();
                saveName();
                filterKeys();
                toolbarDelegate();
                ordinaryMaps();
                disabledCaret();
                failedComboWrite();
                overlappingLayers();
                nimbusButtons();
                htmlParagraphAlignment();
                htmlRowspan();
                htmlTableAlignment();
                htmlRtlPre();
                bidiAreaWrap();
                bidiAreaTab();
                maskHome();
                styledInputChanges();
                tableSortedRepaint();
                tableMovedEditor();
                tableCellDirection();
                tableDecimalEditor();
                reiconifyFrames();
                formattedUndo();
                maskInsertion();
                verticalWrapLastVisible();
                breakBias();
                htmlAttributeReferences();
                preloadedStyledContent();
                framesetWithoutImpliedBody();
                htmlObjectParameters();
                reflowHeight();
                wrappedHtmlBackspace();
                pasteTrailingBreaks();
                impliedParagraphBreak();
                paragraphInPre();
                htmlBackgroundHints();
                htmlObjectSpaces();
                moveStyledIcon();
                adjacentEmbeddedComponents();
                firstWrappedSize();
                plainEditorFontSize();
                htmlLinkHighlights();
                caretAfterInterruptedDrag();
                editorEdges();
                moreSwingSizes();
                localeIndependentHtmlNames();
                headingAfterAnchor();
                preformattedSpanTabs();
                extraLafChecks();
                distinctUiLoaders();
                fieldExtent();
                emptyBranch();
                stopDragTimer();
                deleteCombiningMarks();
                tableEditorDuringResize();
                tableEditorModifierRelease();
                htmlCellEditing();
                htmlBlockCaret();
                wrappedRadioText();
                emptyHtmlBackground();
                htmlTableDamage();
                scrollArrowNestedRelease();
                desktopIconOnShrink();
                fractionalThumbRepaint();
                firstLineIndentWidth();
                lastSmallTextLine();
                bidiFieldArrows();
                nimbusTabFonts();
                nimbusCustomCheckRenderer();
                nimbusInternalFrames();
                restoredRendererTextHints();
                rtlTrailingSpace();
                embeddedPopupFocus();
                htmlFontSource();
                bidiRowBoundary();
                packDuringRtlEdit();
                malformedSelect();
                directionalLabels();
                tablePageSymmetry();
                tableVacatedColumnBorder();
                reloadComboCell();
                reusedMenuInvoker();
                tableDragBeyondLastColumn();
                hiddenFrameMenu();
                visibleFieldRelayout();
                selectedFrameUIKeys();
                scrollingFieldCaret();
                metalTightFocus();
                metalToolbarOffset();
                comboCellPressOrder();
                titledTableInsets();
                defaultsViews();
                closeComboBeforeAction();
                popupOpeningRelease();
                htmlLabelHeightAfterResize();
                nimbusSystemMenu();
                internalFrameTitleCrossing();
                internalDialogHiddenOwner();
                tableEditorDescenders();
                tableResizeCursorOverBody();
                printTextAdvances();
                longPlainParagraph();
                scaledGlyphPositions();
                printHtmlCheckbox();
                nimbusMenuDescender();
                layerBorder();
                splitOrientation();
                tabBase();
                hangingIndent();
                replaceHeader();
                headerState();
                headerCursor();
                treeEditorOrientation();
                fastColumnDrag(false);
                fastColumnDrag(true);
                lazyDefaults();
                removedDraggedColumn(false);
                removedDraggedColumn(true);
                strikeRTF();
                accessibleMenuPath();
                menuConstraints();
                rendererColors();
                buttonVariants();
                tabButtonInsets();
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
        delayedAnchorImage();
        SwingUtilities.invokeAndWait(() -> checkURLs(urls));
        System.out.println("PASS Swing regressions");
    }
}
