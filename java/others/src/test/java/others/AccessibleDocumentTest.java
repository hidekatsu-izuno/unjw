// SPDX-License-Identifier: Apache-2.0
package others;

import java.util.ArrayList;
import java.awt.datatransfer.*;
import java.awt.event.FocusAdapter;
import java.io.*;
import java.nio.charset.StandardCharsets;
import javax.accessibility.*;
import javax.swing.*;
import javax.swing.text.*;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class AccessibleDocumentTest {
    @Test void htmlAnchorsTrackOffsetsAndAreInvalidatedByEdits() throws Exception {
        SwingUtilities.invokeAndWait(() -> {
            var pane = new JEditorPane("text/html", "<html>Go <a href='file:/manual'>here</a>.</html>");
            var text = assertInstanceOf(AccessibleHypertext.class, pane.getAccessibleContext().getAccessibleText());
            assertEquals(1, text.getLinkCount());
            var link = new GuardedLink(text.getLink(0));
            assertTrue(link.isValid());
            int start = link.getStartIndex();
            int end = link.getEndIndex();
            assertEquals(4, end - start);
            assertEquals(-1, text.getLinkIndex(start - 1));
            assertEquals(0, text.getLinkIndex(start));
            assertEquals(-1, text.getLinkIndex(end));
            assertEquals(1, link.getAccessibleActionCount());
            assertEquals("here", link.getAccessibleActionAnchor(0));
            assertEquals("here", link.getAccessibleActionDescription(0));
            assertEquals("file:/manual", link.getAccessibleActionObject(0).toString());
            var targets = new ArrayList<String>();
            pane.addHyperlinkListener(event -> targets.add(event.getURL().toString()));
            assertTrue(link.doAccessibleAction(0));
            assertEquals(java.util.List.of("file:/manual"), targets);
            pane.setText("<html>Gone</html>");
            assertFalse(link.isValid());
            assertFalse(link.doAccessibleAction(0));
            assertEquals(1, targets.size());
            assertEquals(0, text.getLinkCount());
        });
    }

    @Test void accessibleWordRangesMatchDocumentOffsets() throws Exception {
        SwingUtilities.invokeAndWait(() -> {
            var pane = new JTextPane();
            pane.setText("alpha beta");
            pane.setSize(300, 100);
            var text = assertInstanceOf(AccessibleExtendedText.class, pane.getAccessibleContext().getAccessibleText());
            var first = text.getTextSequenceAt(AccessibleText.WORD, 2);
            assertEquals("alpha", first.text);
            assertEquals(0, first.startIndex);
            assertEquals("alpha", text.getTextRange(0, 5));
            var next = text.getTextSequenceAfter(AccessibleText.CHARACTER, 5);
            assertEquals("b", next.text);
            assertEquals(6, next.startIndex);
            pane.getUI().getRootView(pane).setSize(300, 100);
            assertTrue(text.getTextBounds(0, 4).width > 0);
            assertNull(text.getTextBounds(4, 0));
            assertNull(text.getTextSequenceAt(AccessibleText.CHARACTER, -1));
        });
    }

    @Test void accessibleHeadersFollowTheSwingTableHeader() throws Exception {
        SwingUtilities.invokeAndWait(() -> {
            var widget = new JTable(2, 3);
            AccessibleTable table = widget.getAccessibleContext().getAccessibleTable();
            AccessibleTable rows = new JTable(2, 1).getAccessibleContext().getAccessibleTable();
            AccessibleTable cols = new JTable(1, 3).getAccessibleContext().getAccessibleTable();
            table.setAccessibleRowHeader(rows);
            table.setAccessibleColumnHeader(cols);
            // JTable derives its column header from the component and ignores both setters.
            assertNull(table.getAccessibleRowHeader());
            assertNotSame(cols, table.getAccessibleColumnHeader());
            assertEquals(3, table.getAccessibleColumnHeader().getAccessibleColumnCount());
            widget.setTableHeader(null);
            assertNull(table.getAccessibleColumnHeader());
        });
    }

    @Test void attributesRemainAttachedToTheirRange() {
        var style = new SimpleAttributeSet();
        StyleConstants.setBold(style, true);
        var range = new AccessibleAttributeSequence(3, 7, style);
        assertEquals(3, range.startIndex);
        assertEquals(7, range.endIndex);
        assertTrue(StyleConstants.isBold(range.attributes));
        StyleConstants.setBold(style, false);
        assertFalse(StyleConstants.isBold(range.attributes));
    }

    static class GuardedLink extends AccessibleHyperlink {
        final AccessibleHyperlink link;
        GuardedLink(AccessibleHyperlink link) { super(); this.link = link; }
        public boolean isValid() { return link.isValid(); }
        public int getAccessibleActionCount() { return link.getAccessibleActionCount(); }
        public boolean doAccessibleAction(int i) { return isValid() && link.doAccessibleAction(i); }
        public String getAccessibleActionDescription(int i) { return link.getAccessibleActionDescription(i); }
        public Object getAccessibleActionObject(int i) { return link.getAccessibleActionObject(i); }
        public Object getAccessibleActionAnchor(int i) { return link.getAccessibleActionAnchor(i); }
        public int getStartIndex() { return link.getStartIndex(); }
        public int getEndIndex() { return link.getEndIndex(); }
    }

    static class Editor extends JTextArea implements AccessibleStreamable {
        final DataFlavor text = new DataFlavor("text/plain;charset=UTF-8;class=java.io.InputStream", "text");
        final Clipboard clipboard = new Clipboard("private");
        boolean requested;
        public void requestFocus() { requested = true; }
        public void cut() { getTransferHandler().exportToClipboard(this, clipboard, TransferHandler.MOVE); }
        public void paste() {
            assertTrue(getTransferHandler().importData(this, clipboard.getContents(this)));
        }
        public DataFlavor[] getMimeTypes() { return new DataFlavor[]{text}; }
        public InputStream getStream(DataFlavor flavor) {
            if (!text.equals(flavor)) return null;
            return new ByteArrayInputStream(getText().getBytes(StandardCharsets.UTF_8));
        }
    }

    @Test void accessibleEditsUseDocumentOffsetsAndExportTheUpdatedText() throws Exception {
        SwingUtilities.invokeAndWait(() -> {
            var editor = new Editor();
            editor.setText("ab東京");
            AccessibleEditableText text = editor.getAccessibleContext().getAccessibleEditableText();
            text.cut(2, 4);
            assertEquals("ab", editor.getText());
            text.paste(0);
            assertEquals("東京ab", editor.getText());
            AccessibleStreamable content = editor;
            assertNull(content.getStream(DataFlavor.imageFlavor));
            var flavor = content.getMimeTypes()[0];
            assertTrue(flavor.isFlavorTextType());
            try (var input = content.getStream(flavor)) {
                assertEquals("東京ab", new String(input.readAllBytes(), StandardCharsets.UTF_8));
            } catch (IOException ex) { throw new UncheckedIOException(ex); }
        });
    }

    @Test void accessibleFocusAndHitTestingTrackTheChildComponent() throws Exception {
        SwingUtilities.invokeAndWait(() -> {
            var container = new JPanel(null);
            var editor = new Editor();
            container.setSize(100, 100);
            editor.setBounds(10, 10, 40, 40);
            container.add(editor);
            AccessibleComponent component = container.getAccessibleContext().getAccessibleComponent();
            assertSame(container, component.getAccessibleAt(new java.awt.Point(20, 20)));
            container.addNotify();
            try {
                assertSame(editor, component.getAccessibleAt(new java.awt.Point(20, 20)));
                assertSame(container, component.getAccessibleAt(new java.awt.Point(60, 60)));
            } finally { container.removeNotify(); }
            AccessibleComponent child = editor.getAccessibleContext().getAccessibleComponent();
            editor.setFocusable(false);
            assertFalse(child.isFocusTraversable());
            editor.setFocusable(true);
            assertTrue(child.isFocusTraversable());
            var listener = new FocusAdapter() {};
            child.addFocusListener(listener);
            assertTrue(java.util.Arrays.asList(editor.getFocusListeners()).contains(listener));
            child.requestFocus();
            assertTrue(editor.requested);
            child.removeFocusListener(listener);
            assertFalse(java.util.Arrays.asList(editor.getFocusListeners()).contains(listener));
        });
    }
}
