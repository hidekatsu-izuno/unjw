// SPDX-License-Identifier: Apache-2.0
package others;

import java.io.*;
import java.util.*;
import javax.xml.parsers.DocumentBuilderFactory;
import javax.xml.stream.*;
import javax.xml.transform.*;
import javax.xml.transform.stream.*;
import javax.xml.validation.SchemaFactory;
import jakarta.xml.bind.*;
import jakarta.xml.bind.annotation.*;
import jakarta.xml.bind.annotation.adapters.*;
import jakarta.xml.bind.helpers.*;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class XmlSchemaBehaviorTest {
    @XmlRootElement(name = "order")
    public static class Order {
        @XmlAttribute(name = "code", required = true)
        public String id;
        @XmlElementWrapper(name = "lines", required = true)
        @XmlElement(name = "line")
        public List<String> values;
    }

    private final JAXBContext context;
    private final Marshaller writer;
    private final Unmarshaller reader;
    private final Order order = new Order();

    XmlSchemaBehaviorTest() throws JAXBException {
        context = new org.glassfish.jaxb.runtime.v2.JAXBContextFactory()
                .createContext(new Class<?>[]{Order.class}, Map.of());
        writer = context.createMarshaller();
        reader = context.createUnmarshaller();
        order.id = "A11";
        order.values = List.of("x & y", "二");
    }

    @Test void generatedSchemaRejectsMissingRequiredAttributeInBothDirections() throws Exception {
        StringWriter xsd = new StringWriter();
        var namespaces = new ArrayList<String>();
        context.generateSchema(new SchemaOutputResolver() {
            public Result createOutput(String uri, String name) {
                namespaces.add(uri);
                var output = new StreamResult(xsd);
                output.setSystemId("memory:/" + name);
                return output;
            }
        });
        assertEquals(List.of(""), namespaces);
        var schema = SchemaFactory.newDefaultInstance().newSchema(new StreamSource(new StringReader(xsd.toString())));
        writer.setSchema(schema);
        assertSame(schema, writer.getSchema());
        reader.setSchema(schema);
        StringWriter xml = new StringWriter();
        writer.marshal(order, xml);
        assertEquals(order.values, ((Order) reader.unmarshal(new StringReader(xml.toString()))).values);
        order.id = null;
        assertThrows(MarshalException.class, () -> writer.marshal(order, new StringWriter()));
        assertThrows(UnmarshalException.class, () -> reader.unmarshal(new StringReader("<order><lines/></order>")));
        reader.setSchema(null);
        assertNull(((Order) reader.unmarshal(new StringReader("<order><lines/></order>"))).id);
    }

    @Test void eventAndCursorOutputsAreInterchangeable() throws Exception {
        var input = XMLInputFactory.newDefaultFactory();
        var output = XMLOutputFactory.newDefaultFactory();
        var buffer = new StringWriter();
        var events = output.createXMLEventWriter(buffer);
        writer.marshal(order, events);
        events.close();
        var stream = input.createXMLEventReader(new StringReader(buffer.toString()));
        try {
            var result = reader.unmarshal(stream, Order.class);
            assertEquals("order", result.getName().getLocalPart());
            assertEquals(order.values, result.getValue().values);
        } finally {
            stream.close();
        }
        var second = new StringWriter();
        var cursor = output.createXMLStreamWriter(second);
        writer.marshal(order, cursor);
        cursor.close();
        var source = input.createXMLEventReader(new StringReader(second.toString()));
        try {
            assertEquals("A11", ((Order) reader.unmarshal(source)).id);
        } finally {
            source.close();
        }
    }

    @Test void domLocationTracksObjectAndNodeIndependently() throws Exception {
        var doc = DocumentBuilderFactory.newDefaultNSInstance().newDocumentBuilder().newDocument();
        writer.marshal(order, doc);
        var root = doc.getDocumentElement();
        assertEquals("A11", root.getAttribute("code"));
        var position = new ValidationEventLocatorImpl(root);
        assertSame(root, position.getNode());
        position.setObject(order);
        position.setNode(root.getFirstChild());
        assertSame(order, position.getObject());
        assertEquals("lines", position.getNode().getNodeName());
        position.setLineNumber(8);
        position.setColumnNumber(5);
        position.setOffset(42);
        assertEquals(8, position.getLineNumber());
        assertEquals(5, position.getColumnNumber());
        assertTrue(position.toString().contains("42"));
        ValidationEventLocator location = position;
        assertEquals(42, location.getOffset());
        assertSame(order, location.getObject());
        assertSame(root.getFirstChild(), location.getNode());
        assertNull(location.getURL());
    }

    @Test void eventHandlerContinuesOnlyForWarnings() {
        var cause = new IOException("conversion");
        var location = new ValidationEventLocatorImpl(order);
        var collector = new jakarta.xml.bind.util.ValidationEventCollector();
        ValidationEventHandler handler = event -> {
            collector.handleEvent(event);
            return event.getSeverity() == ValidationEvent.WARNING;
        };
        var warning = new ParseConversionEventImpl(ValidationEvent.WARNING, "parse", location);
        assertTrue(handler.handleEvent(warning));
        for (ValidationEventImpl problem : List.of(
                new ValidationEventImpl(ValidationEvent.ERROR, "bad", location, cause),
                new NotIdentifiableEventImpl(ValidationEvent.ERROR, "bad", location, cause),
                new PrintConversionEventImpl(ValidationEvent.ERROR, "bad", location, cause))) {
            assertFalse(handler.handleEvent(problem));
            assertSame(location, problem.getLocator());
            assertEquals(ValidationEvent.ERROR, problem.getSeverity());
            assertEquals("bad", problem.getMessage());
            assertSame(cause, problem.getLinkedException());
            assertTrue(problem.toString().contains("bad"));
        }
        var events = collector.getEvents();
        assertEquals(4, events.length);
        assertSame(location, InvocationEvidence.observed(ParseConversionEvent.class, events[0]).getLocator());
        assertSame(cause, InvocationEvidence.observed(NotIdentifiableEvent.class, events[2]).getLinkedException());
        assertSame(cause, InvocationEvidence.observed(PrintConversionEvent.class, events[3]).getLinkedException());
        collector.reset();
        assertFalse(collector.hasEvents());
    }

    @Test void adapterSurvivesUnknownPropertyErrors() throws Exception {
        var adapter = new NormalizedStringAdapter();
        reader.setAdapter(adapter);
        assertThrows(PropertyException.class, () -> reader.setProperty("others.unknown", 5));
        assertThrows(PropertyException.class, () -> reader.getProperty("others.unknown"));
        assertSame(adapter, reader.getAdapter(NormalizedStringAdapter.class));
        assertEquals("x  y", reader.getAdapter(NormalizedStringAdapter.class).unmarshal("x\t\ny"));
    }
}
