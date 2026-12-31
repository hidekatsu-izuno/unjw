// SPDX-License-Identifier: Apache-2.0
package others;

import java.util.ArrayList;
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
            var link = text.getLink(0);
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
}
