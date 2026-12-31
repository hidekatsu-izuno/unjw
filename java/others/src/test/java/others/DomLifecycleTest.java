// SPDX-License-Identifier: Apache-2.0
package others;

import java.util.*;
import javax.xml.parsers.DocumentBuilderFactory;
import org.w3c.dom.*;
import org.w3c.dom.bootstrap.DOMImplementationRegistry;
import org.w3c.dom.ls.*;
import org.w3c.dom.traversal.*;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class DomLifecycleTest {
    private Document newDocument() throws Exception {
        return DocumentBuilderFactory.newDefaultNSInstance().newDocumentBuilder().newDocument();
    }

    @Test void namespaceAwareIdRegistrationFollowsTheCurrentAttribute() throws Exception {
        var document = newDocument();
        var root = document.createElement("root");
        document.appendChild(root);
        var children = root.getElementsByTagNameNS("urn:data", "row");
        assertEquals(0, children.getLength());
        var row = document.createElementNS("urn:data", "d:row");
        root.appendChild(row);
        assertSame(row, children.item(0));
        var first = document.createAttributeNS("urn:id", "i:key");
        first.setValue("a");
        assertNull(row.setAttributeNodeNS(first));
        row.setIdAttributeNS("urn:id", "key", true);
        assertSame(row, document.getElementById("a"));
        row.setIdAttributeNS("urn:id", "key", false);
        assertNull(document.getElementById("a"));
        var replacement = document.createAttributeNS("urn:id", "i:key");
        replacement.setValue("b");
        assertSame(first, row.setAttributeNodeNS(replacement));
        var attrs = row.getAttributes();
        assertSame(replacement, attrs.removeNamedItem("i:key"));
        assertNull(replacement.getOwnerElement());
        assertEquals(DOMException.NOT_FOUND_ERR,
                assertThrows(DOMException.class, () -> attrs.removeNamedItem("i:key")).code);
        root.removeChild(row);
        assertEquals(0, children.getLength());
    }

    @Test void rejectedSubtreesAndSkippedWrappersHaveDifferentTraversalResults() throws Exception {
        var document = newDocument();
        var root = document.createElement("root");
        document.appendChild(root);
        for (String name : List.of("reject", "skip")) {
            var node = document.createElement(name);
            node.appendChild(document.createElement(name + "Child"));
            root.appendChild(node);
        }
        NodeFilter filter = node -> switch (node.getNodeName()) {
            case "reject" -> NodeFilter.FILTER_REJECT;
            case "skip" -> NodeFilter.FILTER_SKIP;
            default -> NodeFilter.FILTER_ACCEPT;
        };
        var walker = ((DocumentTraversal) document).createTreeWalker(root, NodeFilter.SHOW_ELEMENT, filter, false);
        assertSame(root, walker.getRoot());
        assertSame(filter, walker.getFilter());
        assertEquals(NodeFilter.SHOW_ELEMENT, walker.getWhatToShow());
        assertFalse(walker.getExpandEntityReferences());
        assertEquals(NodeFilter.FILTER_REJECT, walker.getFilter().acceptNode(root.getFirstChild()));
        assertEquals("skipChild", walker.nextNode().getNodeName());
        assertNull(walker.nextNode());
        assertSame(root, walker.parentNode());
    }

    @Test void parsingFilterDropsPrivateChildrenAndFlattensContainers() throws Exception {
        var implementation = (DOMImplementationLS) DOMImplementationRegistry.newInstance().getDOMImplementation("LS 3.0");
        var parser = implementation.createLSParser(DOMImplementationLS.MODE_SYNCHRONOUS, null);
        var input = implementation.createLSInput();
        input.setStringData("<root><private><hidden/></private><wrapper><visible/></wrapper></root>");
        var seen = new ArrayList<String>();
        parser.setFilter(new LSParserFilter() {
            public int getWhatToShow() { InvocationEvidence.callback(); return NodeFilter.SHOW_ELEMENT; }
            public short acceptNode(Node node) {
                InvocationEvidence.callback();
                seen.add(node.getNodeName());
                return FILTER_ACCEPT;
            }
            public short startElement(Element element) {
                InvocationEvidence.callback();
                return switch (element.getTagName()) {
                    case "private" -> FILTER_REJECT;
                    case "wrapper" -> FILTER_SKIP;
                    default -> FILTER_ACCEPT;
                };
            }
        });
        var root = parser.parse(input).getDocumentElement();
        assertEquals("visible", root.getFirstChild().getNodeName());
        assertEquals(1, root.getChildNodes().getLength());
        assertEquals(List.of("visible"), seen);
    }

    @Test void parseErrorReportsSourceAndOffsetBeforeAborting() throws Exception {
        var implementation = (DOMImplementationLS) DOMImplementationRegistry.newInstance().getDOMImplementation("LS 3.0");
        var parser = implementation.createLSParser(DOMImplementationLS.MODE_SYNCHRONOUS, null);
        var input = implementation.createLSInput();
        input.setSystemId("urn:bad-input");
        input.setStringData("<root>\n<item></root>");
        var messages = new ArrayList<String>();
        DOMErrorHandler errors = new DOMErrorHandler() {
            public boolean handleError(DOMError error) {
                InvocationEvidence.callback();
                assertEquals(error.getMessage(), error.getRelatedData());
                assertEquals(DOMError.SEVERITY_FATAL_ERROR, error.getSeverity());
                assertNotNull(error.getRelatedException());
                DOMLocator position = error.getLocation();
                assertNull(position.getRelatedNode());
                assertEquals("urn:bad-input", position.getUri());
                assertEquals(2, position.getLineNumber());
                assertTrue(position.getColumnNumber() > 1);
                assertEquals(-1, position.getByteOffset());
                assertTrue(position.getUtf16Offset() > 0);
                assertNotNull(error.getType());
                messages.add(error.getMessage());
                return false;
            }
        };
        parser.getDomConfig().setParameter("error-handler", errors);
        var failure = assertThrows(LSException.class, () -> parser.parse(input));
        assertEquals(LSException.PARSE_ERR, failure.code);
        assertFalse(messages.isEmpty());
        assertFalse(parser.getBusy());
    }

    @Test void cloningNotifiesTheHandlerButDoesNotCopyUserData() throws Exception {
        var source = newDocument().createElement("part");
        var copies = new ArrayList<Node>();
        source.setUserData("sku", "A12", new UserDataHandler() {
            public void handle(short operation, String key, Object data, Node node, Node dest) {
                InvocationEvidence.callback();
                assertEquals(NODE_CLONED, operation);
                assertEquals("sku", key);
                assertEquals("A12", data);
                assertSame(source, node);
                copies.add(dest);
            }
        });
        var clone = source.cloneNode(true);
        assertEquals(List.of(clone), copies);
        assertNull(clone.getUserData("sku"));
        assertEquals("A12", source.getUserData("sku"));
    }

    @Test void serializerExcludesCommentsWithoutMutatingTheTree() throws Exception {
        var doc = newDocument();
        var root = doc.createElement("part");
        doc.appendChild(root);
        root.appendChild(doc.createComment("private"));
        root.appendChild(doc.createTextNode("public"));
        var serializer = ((DOMImplementationLS) doc.getImplementation()).createLSSerializer();
        serializer.setFilter(new LSSerializerFilter() {
            public int getWhatToShow() { InvocationEvidence.callback(); return SHOW_COMMENT; }
            public short acceptNode(Node node) { return FILTER_REJECT; }
        });
        var result = serializer.writeToString(doc);
        assertTrue(result.contains("<part>public</part>"), result);
        assertFalse(result.contains("private"));
        assertEquals(2, root.getChildNodes().getLength());
    }

    @Test void unparsedEntityRetainsItsPublicIdentifierWithoutReadingExternalContent() throws Exception {
        var xml = "<!DOCTYPE data [<!NOTATION png SYSTEM 'urn:png'>"
                + "<!ENTITY image PUBLIC 'part' 'urn:logo' NDATA png>]><data/>";
        var doc = DocumentBuilderFactory.newDefaultInstance().newDocumentBuilder()
                .parse(new org.xml.sax.InputSource(new java.io.StringReader(xml)));
        var entity = (Entity) doc.getDoctype().getEntities().getNamedItem("image");
        assertEquals("part", entity.getPublicId());
        assertEquals("urn:logo", entity.getSystemId());
        assertNull(entity.getInputEncoding());
        assertNull(entity.getXmlVersion());
        assertNull(entity.getXmlEncoding());
    }
}
