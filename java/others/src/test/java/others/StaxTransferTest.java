// SPDX-License-Identifier: Apache-2.0
package others;

import java.io.*;
import java.nio.charset.StandardCharsets;
import java.util.*;
import javax.xml.stream.*;
import javax.xml.stream.events.*;
import javax.xml.stream.util.*;
import javax.xml.transform.stream.StreamResult;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class StaxTransferTest {
    private final XMLInputFactory input = XMLInputFactory.newDefaultFactory();
    private final XMLOutputFactory output = XMLOutputFactory.newDefaultFactory();

    @Test void cursorWriterBindsDefaultAndExplicitNamespaces() throws Exception {
        var data = new ByteArrayOutputStream();
        assertTrue(output.isPropertySupported(XMLOutputFactory.IS_REPAIRING_NAMESPACES));
        output.setProperty(XMLOutputFactory.IS_REPAIRING_NAMESPACES, false);
        XMLStreamWriter writer = output.createXMLStreamWriter(data);
        assertEquals(false, writer.getProperty(XMLOutputFactory.IS_REPAIRING_NAMESPACES));
        writer.writeStartDocument("1.0");
        writer.writeProcessingInstruction("sample");
        writer.writeDTD("<!DOCTYPE root>");
        writer.setDefaultNamespace("urn:root");
        writer.setPrefix("p", "urn:part");
        writer.writeStartElement("root");
        writer.writeDefaultNamespace("urn:root");
        writer.writeNamespace("p", "urn:part");
        assertEquals("p", writer.getPrefix("urn:part"));
        assertEquals("urn:part", writer.getNamespaceContext().getNamespaceURI("p"));
        writer.writeAttribute("p", "urn:part", "id", "1");
        writer.writeAttribute("urn:part", "name", "a&b");
        writer.writeEmptyElement("urn:part", "first");
        writer.writeEmptyElement("p", "last", "urn:part");
        writer.writeEndElement();
        writer.writeEndDocument();
        writer.close();
        var reader = input.createXMLStreamReader("urn:document", new ByteArrayInputStream(data.toByteArray()));
        try {
            while (!reader.isStartElement()) reader.next();
            assertEquals("urn:root", reader.getNamespaceURI());
            assertEquals("1", reader.getAttributeValue("urn:part", "id"));
            assertEquals("a&b", reader.getAttributeValue("urn:part", "name"));
            var parts = new ArrayList<String>();
            while (reader.hasNext()) {
                if (reader.next() == XMLStreamConstants.START_ELEMENT) {
                    assertEquals("urn:part", reader.getNamespaceURI());
                    parts.add(reader.getLocalName());
                }
            }
            assertEquals(List.of("first", "last"), parts);
        } finally {
            reader.close();
        }
    }

    @Test void eventWriterCopiesAllInputAndFlushesBeforeClose() throws Exception {
        var data = new ByteArrayOutputStream();
        var events = output.createXMLEventWriter(data, "UTF-8");
        var source = input.createXMLEventReader(new StringReader("<root><x>漢字</x></root>"));
        try {
            assertEquals(true, source.getProperty(XMLInputFactory.IS_NAMESPACE_AWARE));
            var delegate = new EventReaderDelegate(source);
            assertEquals(true, delegate.getProperty(XMLInputFactory.IS_NAMESPACE_AWARE));
            events.add(delegate);
            events.flush();
            assertFalse(source.hasNext());
            assertTrue(data.toString(StandardCharsets.UTF_8).contains("<x>漢字</x>"));
        } finally {
            source.close();
            events.close();
        }
        var cursor = new StreamReaderDelegate(input.createXMLStreamReader(
                new ByteArrayInputStream(data.toByteArray()), "UTF-8"));
        try {
            assertEquals(true, cursor.getProperty(XMLInputFactory.IS_NAMESPACE_AWARE));
            cursor.nextTag();
            cursor.nextTag();
            assertNotNull(cursor.getNamespaceContext());
            assertTrue(cursor.getLocation().getLineNumber() > 0);
            cursor.next();
            assertEquals("漢字", new String(cursor.getTextCharacters(), cursor.getTextStart(), cursor.getTextLength()));
        } finally {
            cursor.close();
        }
    }

    @Test void constructedEventsPreserveQualifiedAttributes() throws Exception {
        var factory = XMLEventFactory.newDefaultFactory();
        var data = new StringWriter();
        var writer = output.createXMLEventWriter(new StreamResult(data));
        writer.setDefaultNamespace("urn:default");
        writer.setPrefix("p", "urn:part");
        assertEquals("p", writer.getPrefix("urn:part"));
        var context = writer.getNamespaceContext();
        var namespace = factory.createNamespace("p", "urn:part");
        var attributes = List.of(factory.createAttribute("p", "urn:part", "key", "a<b"));
        var start = factory.createStartElement("p", "urn:part", "row", attributes.iterator(),
                List.of(namespace).iterator(), context);
        writer.add(start);
        writer.add(factory.createEndElement("p", "urn:part", "row", List.of(namespace).iterator()));
        writer.close();
        var reader = input.createXMLStreamReader(new StringReader(data.toString()));
        try {
            reader.nextTag();
            assertEquals("a<b", reader.getAttributeValue("urn:part", "key"));
            assertEquals("urn:part", reader.getNamespaceURI());
        } finally {
            reader.close();
        }
    }

    @Test void internalEntityDeclarationsRetainTextAndNotation() throws Exception {
        input.setProperty(XMLInputFactory.IS_REPLACING_ENTITY_REFERENCES, false);
        input.setProperty(XMLInputFactory.IS_SUPPORTING_EXTERNAL_ENTITIES, false);
        String document = """
                <!DOCTYPE row [
                <!NOTATION png SYSTEM "urn:image">
                <!ENTITY icon SYSTEM "urn:icon" NDATA png>
                <!ENTITY name "Ada">
                ]><row>&name;</row>
                """;
        var events = input.createXMLEventReader("urn:row", new StringReader(document));
        try {
            var start = (StartDocument) events.nextEvent();
            assertEquals("urn:row", start.getSystemId());
            var dtd = (DTD) events.nextEvent();
            assertNull(dtd.getProcessedDTD());
            var notation = dtd.getNotations().getFirst();
            assertEquals("png", notation.getName());
            assertNull(notation.getPublicId());
            assertEquals("urn:image", notation.getSystemId());
            var icon = dtd.getEntities().stream().filter(e -> e.getName().equals("icon")).findFirst().orElseThrow();
            assertEquals("png", icon.getNotationName());
            assertEquals("urn:icon", icon.getSystemId());
            assertNull(icon.getPublicId());
            assertEquals("urn:row", icon.getBaseURI());
            events.nextTag();
            EntityReference reference = (EntityReference) events.nextEvent();
            assertEquals("Ada", reference.getDeclaration().getReplacementText());
        } finally {
            events.close();
        }
    }

    @Test void cursorAndEventWritersUseTheSuppliedNamespaceContext() throws Exception {
        var source = input.createXMLStreamReader(new StringReader("<x xmlns:q='urn:part'/>"));
        try {
            source.nextTag();
            var context = source.getNamespaceContext();
            var cursor = output.createXMLStreamWriter(new StringWriter());
            var events = output.createXMLEventWriter(new StringWriter());
            try {
                cursor.setNamespaceContext(context);
                events.setNamespaceContext(context);
                assertEquals("q", cursor.getPrefix("urn:part"));
                assertEquals("q", events.getPrefix("urn:part"));
            } finally {
                cursor.close();
                events.close();
            }
        } finally {
            source.close();
        }
    }

    static class Tags implements XMLEventAllocator {
        final XMLEventFactory factory = XMLEventFactory.newDefaultFactory();
        public XMLEventAllocator newInstance() { return new Tags(); }
        public XMLEvent allocate(XMLStreamReader reader) throws XMLStreamException {
            if (!reader.isStartElement()) throw new XMLStreamException("expected start", reader.getLocation());
            return factory.createStartElement(reader.getName(), null, null);
        }
        public void allocate(XMLStreamReader reader, XMLEventConsumer target) throws XMLStreamException {
            target.add(allocate(reader));
        }
    }

    @Test void filteredCursorAllocatesIndependentEventsAndReportsRejectedInput() throws Exception {
        input.setEventAllocator(new Tags());
        var allocator = input.getEventAllocator().newInstance();
        var reader = input.createXMLStreamReader(new StringReader("<root><row/>text</root>"));
        var messages = new ArrayList<String>();
        input.setXMLReporter((message, type, data, location) -> messages.add(type + "@" + location.getLineNumber()));
        StreamFilter starts = XMLStreamReader::isStartElement;
        EventFilter rows = event -> event.isStartElement() && "row".equals(event.asStartElement().getName().getLocalPart());
        try {
            var failure = assertThrows(XMLStreamException.class, () -> allocator.allocate(reader));
            input.getXMLReporter().report(failure.getMessage(), "tag", null, failure.getLocation());
            assertEquals(List.of("tag@1"), messages);
            var filtered = input.createFilteredReader(reader, starts);
            var first = allocator.allocate(filtered);
            assertFalse(rows.accept(first));
            filtered.next();
            assertTrue(starts.accept(filtered));
            var events = new ArrayList<XMLEvent>();
            allocator.allocate(filtered, events::add);
            assertTrue(rows.accept(events.getFirst()));
            assertEquals("root", first.asStartElement().getName().getLocalPart());
        } finally {
            reader.close();
        }
    }
}
