// SPDX-License-Identifier: Apache-2.0
package others;

import java.io.*;
import java.nio.file.*;
import java.util.*;
import javax.xml.parsers.SAXParserFactory;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.io.TempDir;
import org.xml.sax.*;
import org.xml.sax.ext.*;
import org.xml.sax.helpers.*;
import static org.junit.jupiter.api.Assertions.*;

@SuppressWarnings("deprecation")
class SaxDocumentBehaviorTest {
    private static final String XML = """
            <!DOCTYPE root [
              <!ELEMENT root (p:item)>
              <!ELEMENT p:item (#PCDATA)>
              <!ATTLIST p:item kind CDATA "fruit">
              <!ENTITY unit "box">
              <!ENTITY remote SYSTEM "urn:unused">
              <!NOTATION bitmap SYSTEM "urn:bitmap">
              <!ENTITY icon SYSTEM "urn:icon" NDATA bitmap>
            ]>
            <?source stock?><root xmlns:p="urn:items"> <p:item>&unit;<![CDATA[<&]]><!--memo--></p:item></root>
            """;

    private static XMLReader reader() throws Exception {
        var reader = SAXParserFactory.newDefaultNSInstance().newSAXParser().getXMLReader();
        reader.setFeature("http://xml.org/sax/features/external-general-entities", false);
        return reader;
    }

    @Test void legacyHandlerReceivesQualifiedNamesAndExpandedText(@TempDir Path directory) throws Exception {
        var input = Files.writeString(directory.resolve("stock.xml"), XML);
        var parser = new XMLReaderAdapter(reader());
        var events = new ArrayList<String>();
        var text = new StringBuilder();
        HandlerBase handler = new HandlerBase() {
            public void setDocumentLocator(Locator loc) {
                super.setDocumentLocator(loc);
                assertTrue(loc.getSystemId().endsWith("stock.xml"));
                events.add("location");
            }
            public void startDocument() throws SAXException {
                super.startDocument();
                events.add("start");
            }
            public void processingInstruction(String name, String value) throws SAXException {
                super.processingInstruction(name, value);
                events.add(name + "=" + value);
            }
            public void notationDecl(String name, String pub, String sys) {
                super.notationDecl(name, pub, sys);
                events.add(name + "=" + sys);
            }
            public void unparsedEntityDecl(String name, String pub, String sys, String notation) {
                super.unparsedEntityDecl(name, pub, sys, notation);
                events.add(name + "=" + notation);
            }
            public void startElement(String name, AttributeList attrs) throws SAXException {
                super.startElement(name, attrs);
                events.add(name + "=" + attrs.getValue("kind"));
            }
            public void characters(char[] data, int offset, int length) throws SAXException {
                super.characters(data, offset, length);
                text.append(data, offset, length);
            }
            public void ignorableWhitespace(char[] data, int offset, int length) throws SAXException {
                super.ignorableWhitespace(data, offset, length);
                events.add("space:" + length);
            }
            public void endElement(String name) throws SAXException {
                super.endElement(name);
                events.add("/" + name);
            }
            public void endDocument() throws SAXException {
                super.endDocument();
                events.add("end");
            }
        };
        parser.setDocumentHandler(handler);
        parser.setDTDHandler(handler);
        parser.parse(input.toUri().toString());
        assertEquals(List.of("location", "start", "bitmap=urn:bitmap", "icon=bitmap", "source=stock",
                "root=null", "space:1", "p:item=fruit", "/p:item", "/root", "end"), events);
        assertEquals("box<&", text.toString());
    }

    @Test void namespaceBoundariesAndSkippedEntitiesAreVisibleToTheModernHandler() throws Exception {
        var parser = reader();
        var events = new ArrayList<String>();
        var text = new StringBuilder();
        var handler = new DefaultHandler() {
            public void setDocumentLocator(Locator loc) {
                super.setDocumentLocator(loc);
                events.add("location");
            }
            public void startDocument() throws SAXException {
                super.startDocument();
                events.add("start");
            }
            public void processingInstruction(String name, String value) throws SAXException {
                super.processingInstruction(name, value);
                events.add(name + "=" + value);
            }
            public void startPrefixMapping(String prefix, String uri) throws SAXException {
                super.startPrefixMapping(prefix, uri);
                events.add(prefix + "=" + uri);
            }
            public void startElement(String uri, String local, String name, Attributes attrs) throws SAXException {
                super.startElement(uri, local, name, attrs);
                events.add(uri + "/" + local + "=" + attrs.getValue("kind"));
            }
            public void ignorableWhitespace(char[] data, int offset, int length) throws SAXException {
                super.ignorableWhitespace(data, offset, length);
                events.add("space:" + length);
            }
            public void characters(char[] data, int offset, int length) throws SAXException {
                super.characters(data, offset, length);
                text.append(data, offset, length);
            }
            public void skippedEntity(String name) throws SAXException {
                super.skippedEntity(name);
                events.add("skipped:" + name);
            }
            public void endElement(String uri, String local, String name) throws SAXException {
                super.endElement(uri, local, name);
                events.add("/" + local);
            }
            public void endPrefixMapping(String prefix) throws SAXException {
                super.endPrefixMapping(prefix);
                events.add("-" + prefix);
            }
            public void endDocument() throws SAXException {
                super.endDocument();
                events.add("end");
            }
        };
        parser.setContentHandler(handler);
        parser.parse(new InputSource(new StringReader(XML.replace("&unit;", "&unit;&remote;"))));
        assertEquals(List.of("location", "start", "source=stock", "p=urn:items", "/root=null", "space:1",
                "urn:items/item=fruit", "skipped:remote", "/item", "/root", "-p", "end"), events);
        assertEquals("box<&", text.toString());
    }

    @Test void onlyFatalErrorsStopTheLegacyHandler() throws Exception {
        var legacy = new HandlerBase();
        var failure = new SAXParseException("bad document", null);
        assertNull(legacy.resolveEntity("local", "urn:unmapped"));
        legacy.warning(failure);
        legacy.error(failure);
        assertSame(failure, assertThrows(SAXParseException.class, () -> legacy.fatalError(failure)));
    }

    @Test void configuredLegacyParserCanAlsoServeANamespaceAwareAdapter() throws Exception {
        var original = System.setProperty("org.xml.sax.parser", XMLReaderAdapter.class.getName());
        try {
            assertInstanceOf(XMLReaderAdapter.class, ParserFactory.makeParser());
            var adapter = new ParserAdapter();
            var names = new ArrayList<String>();
            adapter.setContentHandler(new DefaultHandler() {
                public void startElement(String uri, String local, String name, Attributes attrs) {
                    names.add(uri + "/" + local);
                }
            });
            adapter.parse(new InputSource(new StringReader("<p:data xmlns:p='urn:r'/>")));
            assertEquals(List.of("urn:r/data"), names);
        } finally {
            if (original == null) System.clearProperty("org.xml.sax.parser");
            else System.setProperty("org.xml.sax.parser", original);
        }
    }

    private static class Declarations extends DefaultHandler2 {
        final List<String> events = new ArrayList<>();

        public void startDTD(String name, String pub, String sys) throws SAXException {
            InvocationEvidence.callback();
            super.startDTD(name, pub, sys);
            events.add("doctype:" + name);
        }
        public void elementDecl(String name, String model) throws SAXException {
            InvocationEvidence.callback();
            super.elementDecl(name, model);
            events.add(name + model);
        }
        public void attributeDecl(String element, String name, String type, String mode, String value)
                throws SAXException {
            InvocationEvidence.callback();
            super.attributeDecl(element, name, type, mode, value);
            events.add(element + "@" + name + "=" + value);
        }
        public void internalEntityDecl(String name, String value) throws SAXException {
            InvocationEvidence.callback();
            super.internalEntityDecl(name, value);
            events.add(name + "=" + value);
        }
        public void externalEntityDecl(String name, String pub, String sys) throws SAXException {
            InvocationEvidence.callback();
            super.externalEntityDecl(name, pub, sys);
            events.add(name + "=" + sys);
        }
        public void notationDecl(String name, String pub, String sys) throws SAXException {
            InvocationEvidence.callback();
            super.notationDecl(name, pub, sys);
            events.add(name + "=" + sys);
        }
        public void unparsedEntityDecl(String name, String pub, String sys, String notation) throws SAXException {
            InvocationEvidence.callback();
            super.unparsedEntityDecl(name, pub, sys, notation);
            events.add(name + ":" + notation);
        }
        public void endDTD() throws SAXException {
            InvocationEvidence.callback();
            super.endDTD();
            events.add("/doctype");
        }
        public void startEntity(String name) throws SAXException {
            InvocationEvidence.callback();
            super.startEntity(name);
            events.add("entity:" + name);
        }
        public void endEntity(String name) throws SAXException {
            InvocationEvidence.callback();
            super.endEntity(name);
            events.add("/entity:" + name);
        }
        public void startCDATA() throws SAXException {
            super.startCDATA();
            events.add("cdata");
        }
        public void endCDATA() throws SAXException {
            super.endCDATA();
            events.add("/cdata");
        }
        public void comment(char[] data, int offset, int length) throws SAXException {
            super.comment(data, offset, length);
            events.add(new String(data, offset, length));
        }
    }

    @Test void dtdDeclarationsPrecedeLexicalBoundariesAndUnparsedEntitiesStaySeparate() throws Exception {
        var parser = reader();
        var handler = new Declarations();
        assertNull(handler.getExternalSubset("root", "urn:stock"));
        assertNull(handler.resolveEntity("unit", null, "urn:stock", "urn:unknown"));
        parser.setEntityResolver(handler);
        parser.setDTDHandler(handler);
        parser.setProperty("http://xml.org/sax/properties/lexical-handler", handler);
        parser.setProperty("http://xml.org/sax/properties/declaration-handler", handler);
        parser.parse(new InputSource(new StringReader(XML)));
        assertEquals(List.of("doctype:root", "root(p:item)", "p:item(#PCDATA)", "p:item@kind=fruit",
                "unit=box", "remote=urn:unused", "bitmap=urn:bitmap", "icon:bitmap", "/doctype",
                "entity:unit", "/entity:unit", "cdata", "/cdata", "memo"), handler.events);
    }
}
