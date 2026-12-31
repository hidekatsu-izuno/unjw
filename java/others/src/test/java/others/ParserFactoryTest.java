// SPDX-License-Identifier: Apache-2.0
package others;

import java.io.*;
import java.nio.charset.StandardCharsets;
import java.nio.file.*;
import java.util.*;
import javax.xml.parsers.*;
import org.w3c.dom.*;
import org.xml.sax.*;
import org.xml.sax.helpers.DefaultHandler;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.io.TempDir;
import static org.junit.jupiter.api.Assertions.*;

@SuppressWarnings("deprecation")
public class ParserFactoryTest {
    static final String XML = "<p:item xmlns:p='urn:part'>unit</p:item>";
    static InputStream input() { return new ByteArrayInputStream(XML.getBytes(StandardCharsets.UTF_8)); }

    public static class Trees extends DocumentBuilderFactory {
        final DocumentBuilderFactory factory = DocumentBuilderFactory.newDefaultInstance();
        public Trees() { super(); }
        public DocumentBuilder newDocumentBuilder() throws ParserConfigurationException {
            factory.setNamespaceAware(isNamespaceAware());
            factory.setValidating(isValidating());
            return new Tree(factory.newDocumentBuilder());
        }
        public Object getAttribute(String key) { return factory.getAttribute(key); }
        public void setAttribute(String key, Object value) { factory.setAttribute(key, value); }
        public boolean getFeature(String key) throws ParserConfigurationException { return factory.getFeature(key); }
        public void setFeature(String key, boolean value) throws ParserConfigurationException {
            factory.setFeature(key, value);
        }
    }

    static class Tree extends DocumentBuilder {
        final DocumentBuilder parser;
        Tree(DocumentBuilder parser) { super(); this.parser = parser; }
        public Document parse(InputSource input) throws IOException, SAXException { return parser.parse(input); }
        public boolean isNamespaceAware() { return parser.isNamespaceAware(); }
        public boolean isValidating() { return parser.isValidating(); }
        public void setEntityResolver(EntityResolver resolver) { parser.setEntityResolver(resolver); }
        public void setErrorHandler(ErrorHandler handler) { parser.setErrorHandler(handler); }
        public Document newDocument() { return parser.newDocument(); }
        public DOMImplementation getDOMImplementation() { return parser.getDOMImplementation(); }
    }

    @Test void namespaceAwareBuilderKeepsFactorySettingsAtCreation() throws Exception {
        var factory = DocumentBuilderFactory.newNSInstance(Trees.class.getName(), getClass().getClassLoader());
        var namespaced = factory.newDocumentBuilder();
        factory.setNamespaceAware(false);
        var plain = factory.newDocumentBuilder();
        var doc = namespaced.parse(input(), "urn:inventory");
        assertEquals("urn:inventory", doc.getDocumentURI());
        assertEquals("urn:part", doc.getDocumentElement().getNamespaceURI());
        assertNull(plain.parse(input()).getDocumentElement().getNamespaceURI());
        assertThrows(UnsupportedOperationException.class, namespaced::reset);
    }

    public static class Streams extends SAXParserFactory {
        final SAXParserFactory factory = SAXParserFactory.newDefaultInstance();
        public Streams() { super(); }
        public SAXParser newSAXParser() throws SAXException, ParserConfigurationException {
            factory.setNamespaceAware(isNamespaceAware());
            factory.setValidating(isValidating());
            return new Stream(factory.newSAXParser());
        }
        public boolean getFeature(String key)
                throws SAXNotRecognizedException, SAXNotSupportedException, ParserConfigurationException {
            return factory.getFeature(key);
        }
        public void setFeature(String key, boolean value)
                throws SAXNotRecognizedException, SAXNotSupportedException, ParserConfigurationException {
            factory.setFeature(key, value);
        }
    }

    static class Stream extends SAXParser {
        final SAXParser parser;
        Stream(SAXParser parser) { super(); this.parser = parser; }
        public Parser getParser() throws SAXException { return parser.getParser(); }
        public XMLReader getXMLReader() throws SAXException { return parser.getXMLReader(); }
        public boolean isNamespaceAware() { return parser.isNamespaceAware(); }
        public boolean isValidating() { return parser.isValidating(); }
        public void setProperty(String key, Object value) throws SAXNotRecognizedException, SAXNotSupportedException {
            parser.setProperty(key, value);
        }
        public Object getProperty(String key) throws SAXNotRecognizedException, SAXNotSupportedException {
            return parser.getProperty(key);
        }
    }

    @Test void legacyOverloadsPreserveQualifiedNamesAndSystemIds(@TempDir Path dir) throws Exception {
        var parser = SAXParserFactory.newNSInstance(Streams.class.getName(), getClass().getClassLoader()).newSAXParser();
        var file = Files.writeString(dir.resolve("data.xml"), XML).toFile();
        String uri = file.toURI().toASCIIString();
        var names = new ArrayList<String>();
        var ids = new ArrayList<String>();
        HandlerBase handler = new HandlerBase() {
            public void setDocumentLocator(Locator locator) { ids.add(locator.getSystemId()); }
            public void startElement(String qname, AttributeList attrs) { names.add(qname); }
        };
        parser.parse(input(), handler);
        parser.parse(input(), handler, "urn:source");
        parser.parse(file, handler);
        parser.parse(uri, handler);
        assertEquals(Collections.nCopies(4, "p:item"), names);
        assertEquals(Arrays.asList(null, "urn:source", uri, uri), ids);
    }

    @Test void modernOverloadsSeparateNamespaceFromLocalName(@TempDir Path dir) throws Exception {
        var factory = SAXParserFactory.newNSInstance();
        assertTrue(factory.isNamespaceAware());
        var parser = factory.newSAXParser();
        var file = Files.writeString(dir.resolve("data.xml"), XML).toFile();
        var names = new ArrayList<String>();
        DefaultHandler handler = new DefaultHandler() {
            public void startElement(String uri, String name, String qname, Attributes attrs) {
                names.add(uri + "#" + name);
            }
        };
        parser.parse(input(), handler, "urn:source");
        parser.parse(file, handler);
        parser.parse(file.toURI().toASCIIString(), handler);
        assertEquals(Collections.nCopies(3, "urn:part#item"), names);
    }
}
