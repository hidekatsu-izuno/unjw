// SPDX-License-Identifier: Apache-2.0
package others;

import java.io.*;
import java.nio.charset.StandardCharsets;
import java.util.*;
import javax.xml.parsers.*;
import javax.xml.stream.*;
import javax.xml.transform.*;
import javax.xml.transform.dom.*;
import javax.xml.transform.sax.*;
import javax.xml.transform.stax.*;
import javax.xml.transform.stream.*;
import org.junit.jupiter.api.Test;
import org.xml.sax.InputSource;
import org.xml.sax.ext.DefaultHandler2;
import static org.junit.jupiter.api.Assertions.*;

class XmlTransformationTest {
    private static final String BASE = "file:/examples/";
    private static final String XML = "<item>apple</item>";
    private static final String SHEET = """
            <xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">
              <xsl:output omit-xml-declaration="yes"/>
              <xsl:param name="prefix" select="'food:'"/>
              <xsl:template match="/"><name><xsl:value-of select="concat($prefix,item)"/></name></xsl:template>
            </xsl:stylesheet>
            """;
    private final SAXTransformerFactory factory = (SAXTransformerFactory) TransformerFactory.newDefaultInstance();

    private static InputStream bytes(String text) {
        return new ByteArrayInputStream(text.getBytes(StandardCharsets.UTF_8));
    }

    private static StreamSource stylesheet() {
        return new StreamSource(bytes(SHEET), BASE + "name.xsl");
    }

    private Templates compile() throws Exception {
        var compiler = factory.newTemplatesHandler();
        compiler.setSystemId(BASE + "name.xsl");
        assertEquals(BASE + "name.xsl", compiler.getSystemId());
        var parser = SAXParserFactory.newDefaultNSInstance().newSAXParser().getXMLReader();
        parser.setContentHandler(compiler);
        var input = new InputSource(bytes(SHEET));
        input.setSystemId(compiler.getSystemId());
        parser.parse(input);
        return compiler.getTemplates();
    }

    @Test void sourceAndCompiledHandlersApplyParametersIndependently() throws Exception {
        var templates = compile();
        for (var handler : List.of(factory.newTransformerHandler(stylesheet()),
                factory.newTransformerHandler(templates))) {
            var result = new StringWriter();
            handler.setResult(new StreamResult(result));
            handler.setSystemId(BASE + "item.xml");
            assertEquals(BASE + "item.xml", handler.getSystemId());
            handler.getTransformer().setParameter("prefix", "fruit:");
            var parser = SAXParserFactory.newDefaultNSInstance().newSAXParser().getXMLReader();
            parser.setContentHandler(handler);
            parser.parse(new InputSource(bytes(XML)));
            assertEquals("<name>fruit:apple</name>", result.toString());
        }
        var output = new StringWriter();
        templates.newTransformer().transform(new StreamSource(bytes(XML)), new StreamResult(output));
        assertEquals("<name>food:apple</name>", output.toString());
    }

    @Test void filtersFromBothFactoryOverloadsForwardTransformedEvents() throws Exception {
        for (var filter : List.of(factory.newXMLFilter(stylesheet()), factory.newXMLFilter(compile()))) {
            var result = new StringWriter();
            var sink = factory.newTransformerHandler();
            sink.getTransformer().setOutputProperty(OutputKeys.OMIT_XML_DECLARATION, "yes");
            sink.setResult(new StreamResult(result));
            filter.setContentHandler(sink);
            filter.parse(new InputSource(bytes(XML)));
            assertEquals("<name>food:apple</name>", result.toString());
        }
    }

    @Test void domResultInsertsBeforeTheRequestedSiblingOrAppends() throws Exception {
        var builder = DocumentBuilderFactory.newDefaultNSInstance().newDocumentBuilder();
        var input = new DOMSource();
        input.setNode(builder.parse(bytes(XML)));
        input.setSystemId(BASE + "item.xml");
        assertEquals(BASE + "item.xml", input.getSystemId());
        var output = builder.newDocument();
        var root = output.appendChild(output.createElement("list"));
        var end = root.appendChild(output.createElement("end"));
        var append = new DOMResult(root, BASE + "append.xml");
        var insert = new DOMResult(root, end);
        var before = new DOMResult(root, end, BASE + "before.xml");
        assertEquals(BASE + "append.xml", append.getSystemId());
        assertNull(insert.getSystemId());
        insert.setSystemId(BASE + "insert.xml");
        var transformer = factory.newTransformer(stylesheet());
        int index = 0;
        for (Result result : List.of(append, insert, before)) {
            result.setSystemId(BASE + index + ".xml");
            assertEquals(BASE + index + ".xml", result.getSystemId());
            transformer.setParameter("prefix", index++ + ":");
            transformer.transform(input, result);
        }
        assertEquals("1:apple", root.getFirstChild().getTextContent());
        assertEquals("2:apple", end.getPreviousSibling().getTextContent());
        assertEquals("0:apple", end.getNextSibling().getTextContent());
    }

    @Test void saxResultPreservesBothCommentsAndText() throws Exception {
        var source = new SAXSource();
        source.setXMLReader(SAXParserFactory.newDefaultNSInstance().newSAXParser().getXMLReader());
        source.setInputSource(new InputSource(bytes("<entry><!--note-->value</entry>")));
        Source input = source;
        input.setSystemId(BASE + "entry.xml");
        assertEquals(BASE + "entry.xml", source.getSystemId());
        var events = new ArrayList<String>();
        var sink = new DefaultHandler2() {
            public void comment(char[] data, int start, int n) { events.add("comment:" + new String(data, start, n)); }
            public void characters(char[] data, int start, int n) { events.add("text:" + new String(data, start, n)); }
        };
        var result = new SAXResult();
        result.setHandler(sink);
        result.setLexicalHandler(sink);
        assertSame(sink, result.getLexicalHandler());
        factory.newTransformer().transform(source, result);
        assertEquals(List.of("comment:note", "text:value"), events);
    }

    @Test void streamAndEventResultsWriteToTheirOwnDestinations() throws Exception {
        var output = XMLOutputFactory.newDefaultFactory();
        var left = new ByteArrayOutputStream();
        var right = new ByteArrayOutputStream();
        var events = output.createXMLEventWriter(left);
        var stream = output.createXMLStreamWriter(right);
        var eventResult = new StAXResult(events);
        var streamResult = new StAXResult(stream);
        assertSame(events, eventResult.getXMLEventWriter());
        assertNull(eventResult.getXMLStreamWriter());
        assertSame(stream, streamResult.getXMLStreamWriter());
        assertNull(streamResult.getXMLEventWriter());
        try {
            for (var result : List.of(eventResult, streamResult)) {
                assertThrows(UnsupportedOperationException.class, () -> result.setSystemId(BASE));
                assertNull(result.getSystemId());
                var reader = XMLInputFactory.newDefaultFactory().createXMLStreamReader(BASE, bytes(XML));
                try {
                    var input = new StAXSource(reader);
                    assertEquals(BASE, input.getSystemId());
                    factory.newTransformer(stylesheet()).transform(input, result);
                } finally {
                    reader.close();
                }
            }
        } finally {
            events.close();
            stream.close();
        }
        var builder = DocumentBuilderFactory.newDefaultNSInstance().newDocumentBuilder();
        for (var buffer : List.of(left, right)) {
            var item = builder.parse(new ByteArrayInputStream(buffer.toByteArray())).getDocumentElement();
            assertEquals("name", item.getNodeName());
            assertEquals("food:apple", item.getTextContent());
        }
    }

    @Test void processingInstructionSelectsOnlyTheRequestedStylesheetMedia() throws Exception {
        var xml = "<?xml-stylesheet type='text/xsl' href='name.xsl' media='screen'?>" + XML;
        var source = new StreamSource();
        source.setInputStream(bytes(xml));
        source.setSystemId(BASE + "item.xml");
        var selected = factory.getAssociatedStylesheet(source, "screen", null, null);
        assertTrue(selected.getSystemId().endsWith("/examples/name.xsl"));
        assertNull(factory.getAssociatedStylesheet(new StreamSource(bytes(xml), BASE + "item.xml"),
                "print", null, null));
        URIResolver resolver = (href, base) -> {
            assertEquals("name.xsl", href);
            assertEquals(BASE + "item.xml", base);
            return stylesheet();
        };
        factory.setURIResolver(resolver);
        var local = factory.getURIResolver().resolve("name.xsl", source.getSystemId());
        var output = new StringWriter();
        factory.newTransformer(local).transform(new StreamSource(bytes(XML)), new StreamResult(output));
        assertEquals("<name>food:apple</name>", output.toString());
    }

    @Test void resetRestoresTheTransformerListenerAndClearsTheResolver() throws Exception {
        var transformer = factory.newTransformer();
        var original = transformer.getErrorListener();
        var errors = new ArrayList<String>();
        ErrorListener listener = new ErrorListener() {
            public void warning(TransformerException e) { errors.add(e.getMessage()); }
            public void error(TransformerException e) { errors.add(e.getMessage()); }
            public void fatalError(TransformerException e) throws TransformerException { throw e; }
        };
        factory.setErrorListener(listener);
        assertSame(listener, factory.getErrorListener());
        transformer.setErrorListener(listener);
        transformer.setURIResolver((href, base) -> stylesheet());
        var configured = transformer.getErrorListener();
        configured.warning(new TransformerException("deprecated"));
        configured.error(new TransformerException("invalid"));
        var failure = new TransformerException("fatal");
        assertSame(failure, assertThrows(TransformerException.class, () -> configured.fatalError(failure)));
        assertEquals(List.of("deprecated", "invalid"), errors);
        transformer.reset();
        assertSame(original, transformer.getErrorListener());
        assertNull(transformer.getURIResolver());
        assertThrows(IllegalArgumentException.class, () -> factory.setErrorListener(null));
    }

    @Test void configurationErrorsKeepTheOriginatingNodeAndSourceCoordinates() throws Exception {
        var root = DocumentBuilderFactory.newDefaultNSInstance().newDocumentBuilder().parse(bytes(XML))
                .getDocumentElement();
        DOMLocator location = new DOMLocator() {
            public org.w3c.dom.Node getOriginatingNode() { return root; }
            public String getPublicId() { return "invoice"; }
            public String getSystemId() { return BASE + "input.xml"; }
            public int getLineNumber() { return 3; }
            public int getColumnNumber() { return 7; }
        };
        var error = new TransformerConfigurationException("missing attribute", location);
        var outer = new TransformerFactoryConfigurationError(error);
        assertSame(error, outer.getCause());
        SourceLocator source = error.getLocator();
        assertSame(root, ((DOMLocator) source).getOriginatingNode());
        assertEquals(BASE + "input.xml", source.getSystemId());
        assertEquals("invoice", source.getPublicId());
        assertEquals(3, source.getLineNumber());
        assertEquals(7, source.getColumnNumber());
        var failure = new TransformerException("bad input", source);
        var buffer = new ByteArrayOutputStream();
        try (var stream = new PrintStream(buffer, true, StandardCharsets.UTF_8)) {
            failure.printStackTrace(stream);
        }
        var trace = buffer.toString(StandardCharsets.UTF_8);
        assertTrue(trace.contains("bad input"));
        assertTrue(trace.contains(source.getSystemId()));
    }
}
