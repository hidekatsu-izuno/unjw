import javax.accessibility.AccessibleContext;
import javax.accessibility.AccessibleState;
import javax.swing.*;
import javax.swing.text.*;
import javax.swing.undo.UndoManager;

/** Comparison input for the direct Rust API. */
public final class SwingDirect {
    public static void main(String[] args) throws Exception {
        ButtonGroup group = new ButtonGroup();
        JRadioButton a = new JRadioButton("a", true);
        JRadioButton b = new JRadioButton("b", true);
        group.add(a);
        group.add(b);
        System.out.println(a.isSelected() + "/" + b.isSelected());
        b.doClick(0);
        b.doClick(0);
        b.setSelected(false);
        System.out.println(a.isSelected() + "/" + b.isSelected());
        group.clearSelection();
        System.out.println(group.getSelection() == null);

        JCheckBox box = new JCheckBox("Save");
        AccessibleContext context = box.getAccessibleContext();
        context.getAccessibleAction().doAccessibleAction(0);
        System.out.println(context.getAccessibleName() + "/" +
                context.getAccessibleStateSet().contains(AccessibleState.CHECKED));
        JScrollBar bar = new JScrollBar(JScrollBar.VERTICAL, 12, 8, 0, 100);
        System.out.println(bar.getAccessibleContext().getAccessibleValue().getMaximumAccessibleValue());

        DefaultStyledDocument document = new DefaultStyledDocument();
        UndoManager history = new UndoManager();
        document.addUndoableEditListener(history);
        document.insertString(0, "a\nbc\nd\ne", null);
        SimpleAttributeSet bold = new SimpleAttributeSet();
        StyleConstants.setBold(bold, true);
        document.setCharacterAttributes(2, 2, bold, true);
        Position mark = document.createPosition(3);
        document.remove(1, 5);
        for (int i = 0; i < 3; i++) {
            System.out.println(document.getText(0, document.getLength()).replace('\n', '|')
                    + "/" + document.getDefaultRootElement().getElementCount()
                    + "/" + mark.getOffset()
                    + "/" + StyleConstants.isBold(document.getCharacterElement(2).getAttributes()));
            if (i == 0) history.undo();
            if (i == 1) history.redo();
        }

        for (int mode = 0; mode <= 4; mode++) {
            JTable table = new JTable(2, 3);
            table.setAutoResizeMode(mode);
            table.setSize(251, 60);
            for (int i = 0; i < 3; i++) {
                javax.swing.table.TableColumn c = table.getColumnModel().getColumn(i);
                c.setPreferredWidth(60 + 12 * i);
                c.setMinWidth(20 + 3 * i);
                c.setMaxWidth(98 + 28 * i);
            }
            table.doLayout();
            javax.swing.table.TableColumn first = table.getColumnModel().getColumn(0);
            first.setWidth(96);
            table.getTableHeader().setResizingColumn(first);
            table.doLayout();
            for (int i = 0; i < 3; i++) {
                javax.swing.table.TableColumn c = table.getColumnModel().getColumn(i);
                System.out.println(mode + "/" + i + "/" + c.getWidth() + "/" + c.getPreferredWidth());
            }
        }

        JTable grid = new JTable(new Object[][]{{"c", "1"}, {"a", "2"}, {"b", "3"}},
                new String[]{"key", "value"});
        grid.setSize(209, 99);
        grid.setBorder(BorderFactory.createEmptyBorder(2, 3, 4, 5));
        grid.setComponentOrientation(java.awt.ComponentOrientation.RIGHT_TO_LEFT);
        grid.setAutoCreateRowSorter(true);
        grid.setRowHeight(0, 23);
        grid.changeSelection(0, 1, false, false);
        grid.editCellAt(0, 1);
        ((JTextField)grid.getEditorComponent()).setText("updated");
        grid.getRowSorter().toggleSortOrder(0);
        System.out.println(grid.getEditingRow() + "/" + grid.getSelectedRow());
        grid.getCellEditor().stopCellEditing();
        System.out.println(grid.getValueAt(2, 1));
        for (int r = -1; r <= 3; r++) {
            for (int c = -1; c <= 2; c++) {
                java.awt.Rectangle rect = grid.getCellRect(r, c, false);
                System.out.println(rect.x + "/" + rect.y + "/" + rect.width + "/" + rect.height);
            }
        }
        for (int x : new int[]{55, 79, 89, 130}) {
            java.awt.Rectangle visible = new java.awt.Rectangle(x, x - 55, 74, 31);
            for (int axis : new int[]{SwingConstants.VERTICAL, SwingConstants.HORIZONTAL}) {
                for (int direction : new int[]{-1, 1}) {
                    System.out.println(grid.getScrollableUnitIncrement(visible, axis, direction)
                            + "/" + grid.getScrollableBlockIncrement(visible, axis, direction));
                }
            }
        }
        JTextArea area = new JTextArea("abcde");
        DefaultCaret caret = new DefaultCaret();
        area.setCaret(caret);
        area.select(1, 4);
        Document plain = area.getDocument();
        for (int policy : new int[]{DefaultCaret.UPDATE_WHEN_ON_EDT, DefaultCaret.ALWAYS_UPDATE,
                DefaultCaret.NEVER_UPDATE}) {
            caret.setUpdatePolicy(policy);
            plain.insertString(0, "x", null);
            System.out.println(caret.getMark() + "/" + caret.getDot());
            plain.remove(0, 2);
            System.out.println(caret.getMark() + "/" + caret.getDot());
        }
        SwingUtilities.invokeAndWait(() -> {
            try {
                checkStyledActions();
                checkMaskedInput();
                checkListRows();
                checkRangeActions();
                checkCopy();
                checkStyledCaret();
                checkAccessibleControls();
                checkRangeChanges();
                JColorChooser colors = new JColorChooser(new java.awt.Color(0x33123456, true));
                for (javax.swing.colorchooser.AbstractColorChooserPanel panel : colors.getChooserPanels()) {
                    try {
                        javax.swing.colorchooser.AbstractColorChooserPanel.class
                                .getMethod("setColorTransparencySelectionEnabled", boolean.class).invoke(panel, false);
                    } catch (ReflectiveOperationException e) {
                        throw new AssertionError(e);
                    }
                    System.out.println(Integer.toHexString(colors.getColor().getRGB()));
                }
            } catch (BadLocationException | java.text.ParseException e) {
                throw new AssertionError(e);
            }
        });
    }

    private static void checkStyledActions() throws BadLocationException {
        JTextPane pane = new JTextPane();
        pane.setText("abcd");
        pane.select(1, 3);
        for (String key : new String[]{"font-bold", "font-size-18", "font-underline",
                "center-justify", "insert-break"}) {
            Action action = pane.getActionMap().get(key);
            action.actionPerformed(new java.awt.event.ActionEvent(pane, 0, key));
        }
        pane.replaceSelection("X");
        StyledDocument styled = pane.getStyledDocument();
        for (int i = 0; i < styled.getLength(); i++) {
            AttributeSet attrs = styled.getCharacterElement(i).getAttributes();
            System.out.println((int) styled.getText(i, 1).charAt(0) + "/"
                    + StyleConstants.isBold(attrs) + "/" + StyleConstants.getFontSize(attrs) + "/"
                    + StyleConstants.isUnderline(attrs) + "/"
                    + StyleConstants.getAlignment(styled.getParagraphElement(i).getAttributes()));
        }
    }

    private static void checkMaskedInput() throws java.text.ParseException {
        for (boolean overwrite : new boolean[]{true, false}) {
            MaskFormatter mask = new MaskFormatter("##-##");
            mask.setOverwriteMode(overwrite);
            mask.setCommitsOnValidEdit(true);
            JFormattedTextField f = new JFormattedTextField(mask);
            f.setValue("12-34");
            f.setCaretPosition(3);
            f.getActionMap().get("delete-previous").actionPerformed(
                    new java.awt.event.ActionEvent(f, 0, "delete-previous"));
            System.out.println(f.getText() + "/" + f.getCaretPosition() + "/" + f.isEditValid() + "/" + f.getValue());
            f.replaceSelection("9");
            System.out.println(f.getText() + "/" + f.getCaretPosition() + "/" + f.isEditValid() + "/" + f.getValue());
        }
    }

    private static void checkListRows() {
        JList<Integer> list = new JList<>(new Integer[]{12, 30, 18});
        list.setSize(100, 60);
        list.setCellRenderer((owner, height, index, selected, focused) -> {
            JLabel label = new JLabel();
            label.setPreferredSize(new java.awt.Dimension(22, height));
            return label;
        });
        for (int y : new int[]{0, 11, 12, 30, 41, 42, 59}) {
            int row = list.locationToIndex(new java.awt.Point(0, y));
            java.awt.Rectangle bounds = list.getCellBounds(row, row);
            java.awt.Rectangle visible = new java.awt.Rectangle(0, y, 100, 20);
            System.out.println(row + "/" + bounds.y + "/" + bounds.height + "/"
                    + list.getScrollableUnitIncrement(visible, SwingConstants.VERTICAL, 1));
        }
    }

    private static void checkRangeActions() {
        for (boolean inverted : new boolean[]{false, true}) {
            JSlider slider = new JSlider(0, 100, 50);
            slider.setMinorTickSpacing(5);
            slider.setInverted(inverted);
            slider.setSnapToTicks(inverted);
            JScrollBar bar = new JScrollBar(JScrollBar.HORIZONTAL, 25, 10, 0, 100);
            for (String name : new String[]{"positiveUnitIncrement", "positiveBlockIncrement",
                    "negativeUnitIncrement", "negativeBlockIncrement", "minScroll", "maxScroll"}) {
                for (JComponent c : new JComponent[]{slider, bar}) {
                    c.getActionMap().get(name).actionPerformed(new java.awt.event.ActionEvent(c, 0, name));
                }
                System.out.println(slider.getValue() + "/" + bar.getValue());
            }
            JScrollPane scroll = new JScrollPane(new JPanel());
            if (inverted) scroll.setComponentOrientation(java.awt.ComponentOrientation.RIGHT_TO_LEFT);
            scroll.getViewport().setExtentSize(new java.awt.Dimension(60, 30));
            scroll.getViewport().setViewSize(new java.awt.Dimension(220, 90));
            for (String name : new String[]{"scrollHome", "scrollRight", "unitScrollLeft",
                    "scrollDown", "scrollEnd", "unitScrollUp", "scrollLeft"}) {
                scroll.getActionMap().get(name).actionPerformed(new java.awt.event.ActionEvent(scroll, 0, name));
                java.awt.Point p = scroll.getViewport().getViewPosition();
                System.out.println(p.x + "/" + p.y);
            }
        }
    }

    private static void checkCopy() {
        JList<String> list = new JList<>(new String[]{"a < b & c", "skip", "<html>ok</html>"});
        list.setSelectedIndices(new int[]{0, 2});
        JTable table = new JTable(new Object[][]{{"b", "1"}, {"a", "2"}}, new Object[]{"Name", "Id"});
        table.setAutoCreateRowSorter(true);
        table.getRowSorter().toggleSortOrder(0);
        table.moveColumn(1, 0);
        table.setRowSelectionInterval(0, 1);
        JTree tree = new JTree(new Object[]{"First", "Second", "Third"});
        tree.setSelectionRows(new int[]{2, 0});
        java.awt.datatransfer.Clipboard clipboard = new java.awt.datatransfer.Clipboard("test");
        try {
            for (JComponent c : new JComponent[]{list, table, tree}) {
                c.getTransferHandler().exportToClipboard(c, clipboard, TransferHandler.COPY);
                for (String mime : new String[]{"text/plain", "text/html"}) {
                    System.out.println(clipboard.getData(new java.awt.datatransfer.DataFlavor(
                            mime + ";class=java.lang.String")));
                }
            }
        } catch (Exception e) {
            throw new AssertionError(e);
        }
    }

    private static void checkStyledCaret() throws BadLocationException {
        JTextPane pane = new JTextPane();
        StyledDocument doc = pane.getStyledDocument();
        UndoManager undo = new UndoManager();
        doc.addUndoableEditListener(undo);
        for (int i = 0; i < 6; i++) {
            switch (i) {
                case 0: doc.insertString(0, "abc", null); break;
                case 1: pane.select(1, 3); break;
                case 2: doc.insertString(0, "d", null); break;
                case 3: doc.remove(1, 2); break;
                case 4: undo.undo(); break;
                case 5: undo.redo(); break;
            }
            System.out.println(pane.getCaret().getMark() + "/" + pane.getCaretPosition());
        }

        Icon icon = new Icon() {
            public int getIconWidth() { return 5; }
            public int getIconHeight() { return 6; }
            public void paintIcon(java.awt.Component c, java.awt.Graphics g, int x, int y) {}
        };
        pane.insertIcon(icon);
        pane.select(1, 2);
        java.awt.datatransfer.Clipboard clipboard = new java.awt.datatransfer.Clipboard("styled");
        pane.getTransferHandler().exportToClipboard(pane, clipboard, TransferHandler.COPY);
        JTextPane dest = new JTextPane();
        boolean pasted = dest.getTransferHandler().importData(dest, clipboard.getContents(null));
        AttributeSet attrs = dest.getStyledDocument().getCharacterElement(0).getAttributes();
        System.out.println(pasted + "/" + (StyleConstants.getIcon(attrs) == icon));

        JTextPane typed = new JTextPane();
        StyledDocument styled = typed.getStyledDocument();
        styled.insertString(0, "abc", null);
        typed.setCaretPosition(2);
        SimpleAttributeSet bold = new SimpleAttributeSet();
        StyleConstants.setBold(bold, true);
        styled.setCharacterAttributes(1, 1, bold, true);
        System.out.println(StyleConstants.isBold(typed.getInputAttributes()));
        typed.replaceSelection("x");
        System.out.println(StyleConstants.isBold(styled.getCharacterElement(2).getAttributes()));
        typed.setStyledDocument(new DefaultStyledDocument());
        System.out.println(StyleConstants.isBold(typed.getInputAttributes()));
    }

    private static void checkAccessibleControls() {
        JSpinner spinner = new JSpinner(new SpinnerNumberModel(3, 1, 5, 2));
        AccessibleContext ctx = spinner.getAccessibleContext();
        System.out.println(ctx.getAccessibleRole() == javax.accessibility.AccessibleRole.SPIN_BOX);
        for (int action : new int[] {0, 0, 1, 2}) {
            System.out.println(ctx.getAccessibleAction().doAccessibleAction(action) + "/" +
                ctx.getAccessibleValue().getCurrentAccessibleValue());
        }
        java.util.Locale previous = java.util.Locale.getDefault(java.util.Locale.Category.FORMAT);
        try {
            java.util.Locale.setDefault(java.util.Locale.Category.FORMAT, java.util.Locale.US);
            JSpinner numbers = new JSpinner(new SpinnerNumberModel(-1234, -10000, 300, 1));
            JFormattedTextField field = ((JSpinner.NumberEditor)numbers.getEditor()).getTextField();
            System.out.println(field.getText() + "/" + field.getColumns() + "/" +
                (field.getHorizontalAlignment() == JTextField.TRAILING));
            field.setText("-2,500");
            numbers.commitEdit();
            System.out.println(numbers.getValue());
            JSpinner decimals = new JSpinner(new SpinnerNumberModel(1234.1237, 0, 5000, 0.5));
            System.out.println(((JSpinner.NumberEditor)decimals.getEditor()).getTextField().getText());
            JSpinner list = new JSpinner(new SpinnerListModel(new String[]{"East", "West"}));
            JFormattedTextField input = ((JSpinner.ListEditor)list.getEditor()).getTextField();
            input.selectAll();
            input.replaceSelection("W");
            System.out.println(input.getText() + "/" + input.getSelectionStart() + "/" + input.getSelectionEnd());
            list.commitEdit();
            System.out.println(list.getValue());
        } catch (java.text.ParseException e) {
            throw new AssertionError(e);
        } finally {
            java.util.Locale.setDefault(java.util.Locale.Category.FORMAT, previous);
        }
        JOptionPane message = new JOptionPane("msg");
        message.setMessageType(JOptionPane.ERROR_MESSAGE);
        System.out.println(message.getAccessibleContext().getAccessibleRole() == javax.accessibility.AccessibleRole.ALERT);
        message.setMessageType(JOptionPane.QUESTION_MESSAGE);
        System.out.println(message.getAccessibleContext().getAccessibleRole() == javax.accessibility.AccessibleRole.OPTION_PANE);
        JEditorPane editor = new JEditorPane();
        editor.setContentType("text/html");
        System.out.println(editor.getAccessibleContext().getAccessibleDescription());
    }

    @SuppressWarnings("unchecked")
    private static void checkRangeChanges() {
        JSlider slider = new JSlider(0, 40, 15);
        slider.setMajorTickSpacing(10);
        slider.setPaintLabels(true);
        slider.getLabelTable().put(20, new JLabel("custom"));
        slider.setMinimum(2);
        slider.setMaximum(35);
        for (int i = 0; i <= 40; i++) {
            JLabel label = (JLabel) slider.getLabelTable().get(i);
            if (label != null) System.out.println(i + "=" + label.getText());
        }
        JScrollBar bar = new JScrollBar();
        bar.addAdjustmentListener(e -> System.out.println(e.getValue() + "/" + e.getValueIsAdjusting()));
        bar.setValueIsAdjusting(true);
        bar.setValues(13, 8, 0, 70);
        bar.setValueIsAdjusting(false);
        bar.setModel(new DefaultBoundedRangeModel());
        bar.setValue(5);
        JProgressBar p = new JProgressBar();
        p.addChangeListener(e -> System.out.println(p.getValue()));
        p.setModel(new DefaultBoundedRangeModel(4, 7, 0, 100));
        p.setValue(55);
    }
}
