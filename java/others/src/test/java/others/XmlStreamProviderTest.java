// SPDX-License-Identifier: Apache-2.0
package others;

import java.io.*;
import java.util.Iterator;
import javax.xml.namespace.*;
import javax.xml.stream.*;
import javax.xml.stream.events.*;
import javax.xml.stream.util.XMLEventAllocator;
import javax.xml.transform.Source;
import javax.xml.transform.Result;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class XmlStreamProviderTest {
    static class Input extends XMLInputFactory {
        final XMLInputFactory delegate;
        Input(XMLInputFactory delegate) { super(); this.delegate = delegate; }
        public XMLStreamReader createXMLStreamReader(Reader reader) throws XMLStreamException {
            return delegate.createXMLStreamReader(reader);
        }
        public XMLStreamReader createXMLStreamReader(Source source) throws XMLStreamException {
            return delegate.createXMLStreamReader(source);
        }
        public XMLStreamReader createXMLStreamReader(InputStream stream) throws XMLStreamException {
            return delegate.createXMLStreamReader(stream);
        }
        public XMLStreamReader createXMLStreamReader(InputStream stream, String encoding) throws XMLStreamException {
            return delegate.createXMLStreamReader(stream, encoding);
        }
        public XMLStreamReader createXMLStreamReader(String systemId, InputStream stream) throws XMLStreamException {
            return delegate.createXMLStreamReader(systemId, stream);
        }
        public XMLStreamReader createXMLStreamReader(String systemId, Reader reader) throws XMLStreamException {
            return delegate.createXMLStreamReader(systemId, reader);
        }
        public XMLEventReader createXMLEventReader(Reader reader) throws XMLStreamException {
            return delegate.createXMLEventReader(reader);
        }
        public XMLEventReader createXMLEventReader(String systemId, Reader reader) throws XMLStreamException {
            return delegate.createXMLEventReader(systemId, reader);
        }
        public XMLEventReader createXMLEventReader(XMLStreamReader reader) throws XMLStreamException {
            return delegate.createXMLEventReader(reader);
        }
        public XMLEventReader createXMLEventReader(Source source) throws XMLStreamException {
            return delegate.createXMLEventReader(source);
        }
        public XMLEventReader createXMLEventReader(InputStream stream) throws XMLStreamException {
            return delegate.createXMLEventReader(stream);
        }
        public XMLEventReader createXMLEventReader(InputStream stream, String encoding) throws XMLStreamException {
            return delegate.createXMLEventReader(stream, encoding);
        }
        public XMLEventReader createXMLEventReader(String systemId, InputStream stream) throws XMLStreamException {
            return delegate.createXMLEventReader(systemId, stream);
        }
        public XMLStreamReader createFilteredReader(
                XMLStreamReader reader, StreamFilter filter) throws XMLStreamException {
            return delegate.createFilteredReader(reader, filter);
        }
        public XMLEventReader createFilteredReader(
                XMLEventReader reader, EventFilter filter) throws XMLStreamException {
            return delegate.createFilteredReader(reader, filter);
        }
        public XMLResolver getXMLResolver() { return delegate.getXMLResolver(); }
        public void setXMLResolver(XMLResolver resolver) { delegate.setXMLResolver(resolver); }
        public XMLReporter getXMLReporter() { return delegate.getXMLReporter(); }
        public void setXMLReporter(XMLReporter reporter) { delegate.setXMLReporter(reporter); }
        public void setProperty(String name, Object value) throws IllegalArgumentException {
            delegate.setProperty(name, value);
        }
        public Object getProperty(String name) throws IllegalArgumentException {
            return delegate.getProperty(name);
        }
        public boolean isPropertySupported(String name) { return delegate.isPropertySupported(name); }
        public void setEventAllocator(XMLEventAllocator allocator) { delegate.setEventAllocator(allocator); }
        public XMLEventAllocator getEventAllocator() { return delegate.getEventAllocator(); }
    }

    static class Output extends XMLOutputFactory {
        final XMLOutputFactory delegate;
        Output(XMLOutputFactory delegate) { super(); this.delegate = delegate; }
        public XMLStreamWriter createXMLStreamWriter(Writer stream) throws XMLStreamException {
            return delegate.createXMLStreamWriter(stream);
        }
        public XMLStreamWriter createXMLStreamWriter(OutputStream stream) throws XMLStreamException {
            return delegate.createXMLStreamWriter(stream);
        }
        public XMLStreamWriter createXMLStreamWriter(
                OutputStream stream, String encoding) throws XMLStreamException {
            return delegate.createXMLStreamWriter(stream, encoding);
        }
        public XMLStreamWriter createXMLStreamWriter(Result result) throws XMLStreamException {
            return delegate.createXMLStreamWriter(result);
        }
        public XMLEventWriter createXMLEventWriter(Result result) throws XMLStreamException {
            return delegate.createXMLEventWriter(result);
        }
        public XMLEventWriter createXMLEventWriter(OutputStream stream) throws XMLStreamException {
            return delegate.createXMLEventWriter(stream);
        }
        public XMLEventWriter createXMLEventWriter(OutputStream stream, String encoding) throws XMLStreamException {
            return delegate.createXMLEventWriter(stream, encoding);
        }
        public XMLEventWriter createXMLEventWriter(Writer stream) throws XMLStreamException {
            return delegate.createXMLEventWriter(stream);
        }
        public void setProperty(String name, Object value) throws IllegalArgumentException {
            delegate.setProperty(name, value);
        }
        public Object getProperty(String name) throws IllegalArgumentException {
            return delegate.getProperty(name);
        }
        public boolean isPropertySupported(String name) { return delegate.isPropertySupported(name); }
    }

    static class Events extends XMLEventFactory {
        final XMLEventFactory delegate;
        Events(XMLEventFactory delegate) { super(); this.delegate = delegate; }
        public void setLocation(Location location) { delegate.setLocation(location); }
        public Attribute createAttribute(String prefix, String namespaceURI, String localName, String value) {
            return delegate.createAttribute(prefix, namespaceURI, localName, value);
        }
        public Attribute createAttribute(String localName, String value) {
            return delegate.createAttribute(localName, value);
        }
        public Attribute createAttribute(QName name, String value) {
            return delegate.createAttribute(name, value);
        }
        public Namespace createNamespace(String namespaceURI) { return delegate.createNamespace(namespaceURI); }
        public Namespace createNamespace(String prefix, String namespaceUri) {
            return delegate.createNamespace(prefix, namespaceUri);
        }
        public StartElement createStartElement(
                QName name, Iterator<? extends Attribute> attributes, Iterator<? extends Namespace> namespaces) {
            return delegate.createStartElement(name, attributes, namespaces);
        }
        public StartElement createStartElement(String prefix, String namespaceUri, String localName) {
            return delegate.createStartElement(prefix, namespaceUri, localName);
        }
        public StartElement createStartElement(
                String prefix, String namespaceUri, String localName, Iterator<? extends Attribute> attributes, Iterator<? extends Namespace> namespaces ) {
            return delegate.createStartElement(prefix, namespaceUri, localName, attributes, namespaces);
        }
        public StartElement createStartElement(
                String prefix, String namespaceUri, String localName, Iterator<? extends Attribute> attributes, Iterator<? extends Namespace> namespaces, NamespaceContext context ) {
            return delegate.createStartElement(prefix, namespaceUri, localName, attributes, namespaces, context);
        }
        public EndElement createEndElement(QName name, Iterator<? extends Namespace> namespaces) {
            return delegate.createEndElement(name, namespaces);
        }
        public EndElement createEndElement(String prefix, String namespaceUri, String localName) {
            return delegate.createEndElement(prefix, namespaceUri, localName);
        }
        public EndElement createEndElement(
                String prefix, String namespaceUri, String localName, Iterator<? extends Namespace> namespaces) {
            return delegate.createEndElement(prefix, namespaceUri, localName, namespaces);
        }
        public Characters createCharacters(String content) { return delegate.createCharacters(content); }
        public Characters createCData(String content) { return delegate.createCData(content); }
        public Characters createSpace(String content) { return delegate.createSpace(content); }
        public Characters createIgnorableSpace(String content) {
            return delegate.createIgnorableSpace(content);
        }
        public StartDocument createStartDocument() { return delegate.createStartDocument(); }
        public StartDocument createStartDocument(String encoding, String version, boolean standalone) {
            return delegate.createStartDocument(encoding, version, standalone);
        }
        public StartDocument createStartDocument(String encoding, String version) {
            return delegate.createStartDocument(encoding, version);
        }
        public StartDocument createStartDocument(String encoding) {
            return delegate.createStartDocument(encoding);
        }
        public EndDocument createEndDocument() { return delegate.createEndDocument(); }
        public EntityReference createEntityReference(String name, EntityDeclaration declaration) {
            return delegate.createEntityReference(name, declaration);
        }
        public Comment createComment(String text) { return delegate.createComment(text); }
        public ProcessingInstruction createProcessingInstruction(String target, String data) {
            return delegate.createProcessingInstruction(target, data);
        }
        public DTD createDTD(String dtd) { return delegate.createDTD(dtd); }
    }

    @Test void eventRoundTripPreservesEscapedContentAndNamespaceScope() throws Exception {
        var events = new Events(XMLEventFactory.newDefaultFactory());
        var output = new Output(XMLOutputFactory.newDefaultFactory());
        var buffer = new StringWriter();
        var writer = output.createXMLEventWriter(buffer);
        var name = new QName("urn:data", "item", "d");
        writer.add(events.createStartDocument());
        writer.add(events.createStartElement(name, null,
                java.util.List.of(events.createNamespace("d", "urn:data")).iterator()));
        writer.add(events.createAttribute("id", "a&b"));
        writer.add(events.createCharacters("x<y"));
        writer.add(events.createEndElement(name, null));
        writer.add(events.createEndDocument());
        writer.close();
        assertTrue(buffer.toString().contains("a&amp;b"));
        var input = new Input(XMLInputFactory.newDefaultFactory());
        input.setProperty(XMLInputFactory.IS_COALESCING, true);
        var reader = input.createXMLEventReader(new StringReader(buffer.toString()));
        try {
            var start = reader.nextTag().asStartElement();
            assertEquals(name, start.getName());
            assertEquals("urn:data", start.getNamespaceURI("d"));
            assertEquals("a&b", start.getAttributeByName(new QName("id")).getValue());
            assertEquals("x<y", reader.getElementText());
            assertTrue(reader.nextEvent().isEndDocument());
        } finally { reader.close(); }
    }
}
