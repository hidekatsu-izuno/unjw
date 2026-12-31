// SPDX-License-Identifier: Apache-2.0

package others;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.Locale;
import javax.xml.parsers.SAXParserFactory;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.io.TempDir;
import org.xml.sax.*;
import org.xml.sax.helpers.*;
import static org.junit.jupiter.api.Assertions.*;

@SuppressWarnings("deprecation")
class SaxAdapterTest {
    private static XMLReader reader() throws Exception {
        return SAXParserFactory.newDefaultNSInstance().newSAXParser().getXMLReader();
    }

    private final List<String> events = new ArrayList<>();
    private final DefaultHandler target = new DefaultHandler() {
        public void startDocument() { events.add("start"); }
        public void endDocument() { events.add("end"); }
        public void startPrefixMapping(String prefix, String uri) { events.add(prefix + "=" + uri); }
        public void endPrefixMapping(String prefix) { events.add("-" + prefix); }
        public void startElement(String uri, String local, String name, Attributes attributes) {
            events.add(uri + "/" + local + "=" + attributes.getValue("id"));
        }
        public void endElement(String uri, String local, String name) { events.add("/" + name); }
        public void characters(char[] data, int start, int count) { events.add(new String(data, start, count)); }
        public void ignorableWhitespace(char[] data, int start, int count) { events.add("space" + count); }
        public void processingInstruction(String name, String value) { events.add(name + ":" + value); }
        public void skippedEntity(String name) { events.add("skip " + name); }
        public void notationDecl(String name, String p, String s) { events.add("notation " + name); }
        public void unparsedEntityDecl(String name, String p, String s, String notation) { events.add(name + ":" + notation); }
        public void warning(SAXParseException e) { events.add(e.getMessage()); }
    };

    @Test
    void legacyAttributeListsAreCopiedByValue() {
        AttributeListImpl source = new AttributeListImpl();
        source.addAttribute("id", "ID", "42");
        AttributeListImpl copy = new AttributeListImpl();
        copy.setAttributeList(source);
        source.clear();
        assertEquals(0, source.getLength());
        assertEquals(1, copy.getLength());
        assertEquals("id", copy.getName(0));
        assertEquals("ID", copy.getType(0));
        assertEquals("42", copy.getValue(0));
        AttributesImpl attrs = new AttributesImpl();
        attrs.addAttribute("urn:a", "id", "a:id", "ID", "42");
        AttributesImpl modern = new AttributesImpl();
        modern.setAttributes(attrs);
        attrs.clear();
        assertEquals("42", modern.getValue("urn:a", "id"));
    }

    @Test
    void adapterResolvesPrefixesAndPreservesCharacterSlices() throws Exception {
        ParserAdapter adapter = new ParserAdapter(new XMLReaderAdapter(reader()));
        adapter.setContentHandler(target);
        adapter.setDTDHandler(target);
        adapter.setEntityResolver(target);
        adapter.setErrorHandler(target);
        assertSame(target, adapter.getContentHandler());
        assertSame(target, adapter.getDTDHandler());
        assertSame(target, adapter.getEntityResolver());
        assertSame(target, adapter.getErrorHandler());
        assertThrows(SAXNotRecognizedException.class, () -> adapter.setProperty("urn:unknown", "x"));
        assertThrows(SAXNotRecognizedException.class, () -> adapter.getProperty("urn:unknown"));
        AttributeListImpl attributes = new AttributeListImpl();
        attributes.addAttribute("xmlns:p", "CDATA", "urn:sample");
        attributes.addAttribute("id", "CDATA", "7");
        adapter.setDocumentLocator(new LocatorImpl());
        adapter.startDocument();
        adapter.processingInstruction("mode", "plain");
        adapter.startElement("p:item", attributes);
        adapter.characters("_data_".toCharArray(), 1, 4);
        adapter.ignorableWhitespace("  ".toCharArray(), 0, 2);
        adapter.endElement("p:item");
        adapter.endDocument();
        assertEquals(List.of("start", "mode:plain", "p=urn:sample", "urn:sample/item=7", "data",
                "space2", "/p:item", "-p", "end"), events);
    }

    @Test
    void chainedReadersParseAFileAndRejectUnknownProperties(@TempDir Path directory) throws Exception {
        Path data = Files.writeString(directory.resolve("sample.xml"), "<item id='42'>hello</item>");
        XMLFilterImpl filter = new XMLFilterImpl();
        filter.setParent(reader());
        filter.setEntityResolver(target);
        filter.setDTDHandler(target);
        filter.setErrorHandler(target);
        filter.setContentHandler(target);
        assertThrows(SAXNotRecognizedException.class, () -> filter.setProperty("urn:unknown", 42));
        assertThrows(SAXNotRecognizedException.class, () -> filter.getProperty("urn:unknown"));
        filter.parse(data.toUri().toString());
        assertEquals(List.of("start", "/item=42", "hello", "/item", "end"), events);
        events.clear();
        XMLReaderAdapter legacy = new XMLReaderAdapter(reader());
        ParserAdapter adapter = new ParserAdapter(legacy);
        adapter.setContentHandler(target);
        adapter.parse(data.toUri().toString());
        assertEquals(List.of("start", "/item=42", "hello", "/item", "end"), events);
    }

    @Test
    void filterForwardsDtdAndErrorCallbacks() throws Exception {
        XMLFilterImpl filter = new XMLFilterImpl();
        filter.setDTDHandler(target);
        filter.setContentHandler(target);
        filter.setErrorHandler(target);
        filter.notationDecl("image", null, "urn:format");
        filter.unparsedEntityDecl("icon", null, "urn:icon", "image");
        filter.ignorableWhitespace(" ".toCharArray(), 0, 1);
        filter.processingInstruction("type", "image");
        filter.skippedEntity("item");
        SAXParseException failure = new SAXParseException("message", null);
        filter.warning(failure);
        assertEquals(List.of("notation image", "icon:image", "space1", "type:image", "skip item", "message"), events);
        assertSame(failure, assertThrows(SAXParseException.class, () -> filter.fatalError(failure)));
    }

    @Test
    void legacyReaderDropsNamespaceEventsAndUsesQualifiedNames() throws Exception {
        XMLReaderAdapter adapter = new XMLReaderAdapter(reader());
        assertThrows(SAXNotSupportedException.class, () -> adapter.setLocale(Locale.ROOT));
        adapter.setEntityResolver(target);
        adapter.setDTDHandler(target);
        adapter.setErrorHandler(target);
        adapter.setDocumentHandler(new HandlerBase() {
            public void startDocument() { events.add("start"); }
            public void endDocument() { events.add("end"); }
            public void startElement(String name, AttributeList attributes) { events.add(name); }
            public void endElement(String name) { events.add("/" + name); }
            public void characters(char[] data, int offset, int length) { events.add(new String(data, offset, length)); }
            public void ignorableWhitespace(char[] data, int offset, int length) { events.add("ws"); }
            public void processingInstruction(String name, String data) { events.add(data); }
        });
        adapter.setDocumentLocator(new LocatorImpl());
        adapter.startDocument();
        adapter.processingInstruction("mode", "test");
        adapter.startPrefixMapping("p", "urn:x");
        adapter.startElement("urn:x", "data", "p:data", new AttributesImpl());
        adapter.skippedEntity("missing");
        adapter.ignorableWhitespace(" ".toCharArray(), 0, 1);
        adapter.characters("xyz".toCharArray(), 1, 1);
        adapter.endElement("urn:x", "data", "p:data");
        adapter.endPrefixMapping("p");
        adapter.endDocument();
        assertEquals(List.of("start", "test", "p:data", "ws", "y", "/p:data", "end"), events);
    }

    @Test
    void defaultHandlerAllowsRecoverableErrorsButRethrowsFatalErrors() throws Exception {
        DefaultHandler handler = new DefaultHandler();
        SAXParseException failure = new SAXParseException("bad element", null);
        assertNull(handler.resolveEntity(null, "urn:sample"));
        assertDoesNotThrow(() -> {
            handler.warning(failure);
            handler.error(failure);
        });
        assertSame(failure, assertThrows(SAXParseException.class, () -> handler.fatalError(failure)));
    }
}
