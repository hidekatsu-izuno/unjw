// SPDX-License-Identifier: Apache-2.0
package others;

import java.io.*;
import javax.xml.parsers.DocumentBuilderFactory;
import javax.xml.stream.*;
import javax.xml.stream.events.EndDocument;
import org.junit.jupiter.api.Test;
import org.w3c.dom.*;
import static org.junit.jupiter.api.Assertions.*;
import static others.InvocationEvidence.observed;

class XmlNodeTransferTest {
    @Test void insertingAFragmentTransfersChildrenWithoutCopyingCommentsIntoText() throws Exception {
        var doc = DocumentBuilderFactory.newDefaultNSInstance().newDocumentBuilder().newDocument();
        var root = doc.appendChild(doc.createElementNS(null, "item"));
        var fragment = observed(DocumentFragment.class, doc.createDocumentFragment());
        var data = observed(CDATASection.class, doc.createCDATASection("a<&b"));
        var note = observed(Comment.class, doc.createComment("revision"));
        var entity = observed(EntityReference.class, doc.createEntityReference("pending"));
        fragment.appendChild(note);
        fragment.appendChild(data);
        fragment.appendChild(entity);
        assertEquals(3, fragment.getChildNodes().getLength());
        root.appendChild(fragment);
        assertFalse(fragment.hasChildNodes());
        assertSame(root, note.getParentNode());
        assertSame(data, note.getNextSibling());
        assertSame(entity, root.getLastChild());
        assertEquals("a<&b", root.getTextContent());
        data.replaceData(1, 2, "X");
        assertEquals("aXb", root.getTextContent());
        var error = assertThrows(DOMException.class, () -> entity.appendChild(doc.createTextNode("edit")));
        assertEquals(DOMException.NO_MODIFICATION_ALLOWED_ERR, error.code);
    }

    @Test void endDocumentIsDeliveredOnceAfterTheRootEndTag() throws Exception {
        var reader = XMLInputFactory.newDefaultFactory().createXMLEventReader(new StringReader("<item/>"));
        try {
            assertTrue(reader.nextEvent().isStartDocument());
            assertTrue(reader.nextEvent().isStartElement());
            assertTrue(reader.nextEvent().isEndElement());
            var last = observed(EndDocument.class, reader.peek());
            assertSame(last, reader.nextEvent());
            assertTrue(last.isEndDocument());
            assertFalse(reader.hasNext());
            assertNull(reader.peek());
        } finally {
            reader.close();
        }
    }
}
