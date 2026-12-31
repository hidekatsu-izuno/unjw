// SPDX-License-Identifier: Apache-2.0
package others;

import java.io.*;
import java.nio.file.*;
import java.util.*;
import javax.xml.parsers.*;
import javax.xml.transform.sax.*;
import javax.xml.transform.stream.StreamResult;
import org.xml.sax.*;
import org.xml.sax.ext.*;
import org.xml.sax.helpers.*;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.io.TempDir;
import static org.junit.jupiter.api.Assertions.*;

@SuppressWarnings("deprecation")
class SaxEventPipelineTest {
    private TransformerHandler serializer(StringWriter output) throws Exception {
        var factory = (SAXTransformerFactory) SAXTransformerFactory.newDefaultInstance();
        var handler = factory.newTransformerHandler();
        handler.setResult(new StreamResult(output));
        return handler;
    }

    @Test void legacyEventsBecomeEscapedNamespaceAwareOutput() throws Exception {
        var destination = new StringWriter();
        var factory = SAXParserFactory.newDefaultNSInstance();
        var adapter = new ParserAdapter(new XMLReaderAdapter(factory.newSAXParser().getXMLReader()));
        adapter.setContentHandler(serializer(destination));
        DocumentHandler legacy = adapter;
        var attributes = new AttributeListImpl();
        attributes.addAttribute("xmlns:t", "CDATA", "urn:items");
        attributes.addAttribute("code", "CDATA", "a&b");
        legacy.setDocumentLocator(new Locator2Impl());
        legacy.startDocument();
        legacy.processingInstruction("mode", "test");
        legacy.startElement("t:row", attributes);
        legacy.characters("!A<B!".toCharArray(), 1, 3);
        legacy.ignorableWhitespace("x  x".toCharArray(), 1, 2);
        legacy.endElement("t:row");
        legacy.endDocument();
        assertTrue(destination.toString().contains("<?mode test?>"));
        assertTrue(destination.toString().contains("code=\"a&amp;b\""));
        var parser = DocumentBuilderFactory.newDefaultNSInstance().newDocumentBuilder();
        var root = parser.parse(new InputSource(new StringReader(destination.toString()))).getDocumentElement();
        assertEquals("urn:items", root.getNamespaceURI());
        assertEquals("A<B  ", root.getTextContent());
    }

    @Test void lexicalEventsKeepCommentsAndCdataSeparateFromEscapedText() throws Exception {
        var output = new StringWriter();
        var handler = serializer(output);
        ContentHandler content = handler;
        LexicalHandler lexical = handler;
        content.startDocument();
        content.declaration("1.0", "UTF-8", "yes");
        content.startElement("", "row", "row", new AttributesImpl());
        lexical.comment("_note_".toCharArray(), 1, 4);
        lexical.startCDATA();
        content.characters("x&y".toCharArray(), 0, 3);
        lexical.endCDATA();
        content.ignorableWhitespace(" ".toCharArray(), 0, 1);
        content.characters("x&y".toCharArray(), 0, 3);
        content.endElement("", "row", "row");
        content.endDocument();
        assertTrue(output.toString().contains("<!--note--><![CDATA[x&y]]> x&amp;y"));
    }

    @Test void fatalErrorsRetainSourcePositionAndNestedCause() throws Exception {
        var locator = new Locator2Impl();
        locator.setLineNumber(9);
        locator.setColumnNumber(4);
        locator.setPublicId("catalog");
        locator.setSystemId("urn:input");
        Locator source = locator;
        var cause = new IOException("truncated");
        var error = new SAXParseException("invalid input", source, cause);
        locator.setLineNumber(10);
        assertEquals("catalog", source.getPublicId());
        assertEquals(9, error.getLineNumber());
        assertEquals(4, error.getColumnNumber());
        assertTrue(error.toString().contains("urn:input"));
        assertSame(cause, error.getCause());
        SAXException wrapped = new SAXException(cause);
        assertTrue(wrapped.toString().contains("truncated"));
        for (ErrorHandler policy : List.<ErrorHandler>of(new HandlerBase(), new DefaultHandler())) {
            policy.warning(error);
            policy.error(error);
            assertSame(error, assertThrows(SAXParseException.class, () -> policy.fatalError(error)));
        }
    }

    @Test void reusedAttributeStorageCopiesDeclaredAndSpecifiedFlags() {
        var attrs = new Attributes2Impl();
        attrs.addAttribute("", "id", "id", "ID", "key");
        attrs.addAttribute("", "note", "note", "CDATA", "text");
        attrs.setSpecified(1, false);
        var copy = new Attributes2Impl();
        copy.setAttributes(attrs);
        attrs.clear();
        assertTrue(copy.isDeclared(0));
        assertFalse(copy.isSpecified("note"));
        assertEquals("key", copy.getValue("id"));
        copy.setAttributes(attrs);
        assertEquals(0, copy.getLength());
        assertThrows(ArrayIndexOutOfBoundsException.class, () -> copy.isSpecified(1));
    }

    @Test void parentReaderCanBeReplacedBetweenDocuments(@TempDir Path dir) throws Exception {
        var xml = Files.writeString(dir.resolve("local.xml"), "<r>ok</r>").toUri().toString();
        var parser = SAXParserFactory.newDefaultNSInstance();
        XMLFilter filter = new XMLFilterImpl();
        var output = new StringBuilder();
        filter.setContentHandler(new DefaultHandler() {
            public void characters(char[] data, int start, int count) { output.append(data, start, count); }
        });
        for (int i = 0; i < 2; i++) {
            XMLReader parent = parser.newSAXParser().getXMLReader();
            filter.setParent(parent);
            assertSame(parent, filter.getParent());
            XMLReader pipeline = filter;
            pipeline.parse(xml);
        }
        assertEquals("okok", output.toString());
        Parser legacy = new XMLReaderAdapter(filter);
        var handler = new HandlerBase() {
            public void characters(char[] data, int start, int count) { output.append(data, start, count); }
        };
        legacy.setEntityResolver(handler);
        legacy.setDTDHandler(handler);
        legacy.setErrorHandler(handler);
        legacy.setDocumentHandler(handler);
        legacy.parse(xml);
        assertEquals("okokok", output.toString());
    }
}
