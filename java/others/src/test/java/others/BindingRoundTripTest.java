// SPDX-License-Identifier: Apache-2.0

package others;

import jakarta.xml.bind.*;
import jakarta.xml.bind.annotation.*;
import jakarta.xml.bind.annotation.adapters.*;
import jakarta.xml.bind.helpers.*;
import java.io.*;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import javax.xml.parsers.DocumentBuilderFactory;
import javax.xml.stream.*;
import javax.xml.transform.dom.DOMResult;
import javax.xml.transform.stream.StreamSource;
import javax.xml.validation.SchemaFactory;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.io.TempDir;
import org.xml.sax.helpers.DefaultHandler;
import static org.junit.jupiter.api.Assertions.*;

class BindingRoundTripTest {
    @XmlRootElement(name = "item")
    public static class Item {
        @XmlAttribute public int id;
        @XmlValue public String value;
    }

    private final Item item = new Item();
    private final JAXBContext context;
    private final AbstractMarshallerImpl writer;
    private final AbstractUnmarshallerImpl reader;

    BindingRoundTripTest() throws JAXBException {
        // GlassFish also bundles MOXy. Select the JAXB RI for its abstract helper implementations.
        context = new org.glassfish.jaxb.runtime.v2.JAXBContextFactory()
                .createContext(new Class<?>[]{Item.class}, java.util.Map.of());
        writer = (AbstractMarshallerImpl) context.createMarshaller();
        reader = (AbstractUnmarshallerImpl) context.createUnmarshaller();
        item.id = 17;
        item.value = "A & B";
    }

    private static void verify(Object value) {
        Item result = assertInstanceOf(Item.class, value);
        assertEquals(17, result.id);
        assertEquals("A & B", result.value);
    }

    @Test
    void xmlFilesStreamsAndTypedSourcesPreserveEntities(@TempDir Path root) throws Exception {
        File data = root.resolve("data.xml").toFile();
        writer.marshal(item, data);
        verify(reader.unmarshal(data));
        var bytes = new ByteArrayOutputStream();
        writer.marshal(item, bytes);
        verify(reader.unmarshal(new StreamSource(new ByteArrayInputStream(bytes.toByteArray())), Item.class).getValue());
        var chars = new StringWriter();
        writer.marshal(item, chars);
        assertTrue(chars.toString().contains("A &amp; B"));
        StringBuilder text = new StringBuilder();
        writer.marshal(item, new DefaultHandler() {
            public void characters(char[] data, int offset, int length) { text.append(data, offset, length); }
        });
        assertEquals(item.value, text.toString());
    }

    @Test
    void eventAndCursorStreamsRetainRootType() throws Exception {
        XMLInputFactory input = XMLInputFactory.newDefaultFactory();
        XMLOutputFactory output = XMLOutputFactory.newDefaultFactory();
        var text = new StringWriter();
        XMLEventWriter events = output.createXMLEventWriter(text);
        writer.marshal(item, events);
        events.close();
        String xml = text.toString();
        verify(reader.unmarshal(input.createXMLEventReader(new StringReader(xml))));
        verify(reader.unmarshal(input.createXMLEventReader(new StringReader(xml)), Item.class).getValue());
        var buffer = new StringWriter();
        XMLStreamWriter cursor = output.createXMLStreamWriter(buffer);
        writer.marshal(item, cursor);
        cursor.close();
        verify(reader.unmarshal(input.createXMLStreamReader(new StringReader(buffer.toString()))));
        verify(reader.unmarshal(input.createXMLStreamReader(new StringReader(buffer.toString())), Item.class).getValue());
    }

    @Test
    void domResultExposesTheMarshalledElement() throws Exception {
        var document = DocumentBuilderFactory.newDefaultNSInstance().newDocumentBuilder().newDocument();
        writer.marshal(item, document);
        var element = document.getDocumentElement();
        assertEquals("17", element.getAttribute("id"));
        verify(reader.unmarshal(document, Item.class).getValue());
        Unmarshaller api = reader;
        verify(api.unmarshal(element));
        verify(api.unmarshal(element, Item.class).getValue());
        W3CDomHandler handler = new W3CDomHandler();
        assertSame(element, handler.getElement(new DOMResult(document)));
        assertNotNull(handler.marshal(element, api.getEventHandler()));
    }

    @Test
    void schemaRejectsInvalidTypedAttribute() throws Exception {
        var schema = SchemaFactory.newDefaultInstance().newSchema(new StreamSource(new StringReader("""
                <xs:schema xmlns:xs="http://www.w3.org/2001/XMLSchema">
                  <xs:element name="item">
                    <xs:complexType mixed="true">
                      <xs:attribute name="id" type="xs:int" use="required"/>
                    </xs:complexType>
                  </xs:element>
                </xs:schema>
                """)));
        writer.setSchema(schema);
        assertSame(schema, writer.getSchema());
        reader.setSchema(schema);
        Unmarshaller api = reader;
        assertSame(schema, api.getSchema());
        var binder = context.createBinder();
        binder.setSchema(schema);
        assertSame(schema, binder.getSchema());
        List<ValidationEvent> errors = new ArrayList<>();
        ValidationEventHandler handler = event -> {
            errors.add(event);
            return false;
        };
        api.setEventHandler(handler);
        assertSame(handler, api.getEventHandler());
        assertThrows(UnmarshalException.class, () -> api.unmarshal(new StringReader("<item id='NaN'/>")));
        ValidationEvent error = errors.getFirst();
        assertTrue(error.getSeverity() >= ValidationEvent.ERROR);
        assertFalse(error.getMessage().isEmpty());
        assertNotNull(error.getLinkedException());
        assertEquals(1, error.getLocator().getLineNumber());
        assertTrue(error.getLocator().getColumnNumber() > 0);
    }

    @Test
    void providerSettingsAndAdaptersCanBeReadBack() throws Exception {
        writer.setProperty(Marshaller.JAXB_FORMATTED_OUTPUT, true);
        assertEquals(true, writer.getProperty(Marshaller.JAXB_FORMATTED_OUTPUT));
        assertThrows(PropertyException.class, () -> reader.setProperty("unknown", "value"));
        assertThrows(PropertyException.class, () -> reader.getProperty("unknown"));
        HexBinaryAdapter hex = new HexBinaryAdapter();
        writer.setAdapter(hex);
        reader.setAdapter(HexBinaryAdapter.class, hex);
        assertSame(hex, writer.getAdapter(HexBinaryAdapter.class));
        assertSame(hex, reader.getAdapter(HexBinaryAdapter.class));
        assertEquals("00FF", hex.marshal(new byte[]{0, -1}));
        assertArrayEquals(new byte[]{0, -1}, hex.unmarshal("00ff"));
        assertThrows(IllegalArgumentException.class, () -> hex.unmarshal("FFF"));
        writer.setAdapter(HexBinaryAdapter.class, null);
        reader.setAdapter(hex);
        assertNull(writer.getAdapter(HexBinaryAdapter.class));
        assertSame(hex, reader.getAdapter(HexBinaryAdapter.class));
        writer.setAttachmentMarshaller(null);
        reader.setAttachmentUnmarshaller(null);
        assertNull(writer.getAttachmentMarshaller());
        assertNull(reader.getAttachmentUnmarshaller());
        ValidationEventHandler handler = event -> false;
        writer.setEventHandler(handler);
        assertSame(handler, writer.getEventHandler());
        assertThrows(UnsupportedOperationException.class, () -> writer.getNode(item));
    }

    @Test
    void listenersSurroundConversion() throws Exception {
        List<String> events = new ArrayList<>();
        Marshaller.Listener beforeWrite = new Marshaller.Listener() {
            public void beforeMarshal(Object value) { events.add("start"); }
            public void afterMarshal(Object value) { events.add("end"); }
        };
        writer.setListener(beforeWrite);
        assertSame(beforeWrite, writer.getListener());
        var xml = new StringWriter();
        writer.marshal(item, xml);
        assertEquals("start", events.getFirst());
        assertEquals("end", events.getLast());
        events.clear();
        Unmarshaller.Listener beforeRead = new Unmarshaller.Listener() {
            public void beforeUnmarshal(Object value, Object parent) { events.add("before"); }
            public void afterUnmarshal(Object value, Object parent) { events.add("after"); }
        };
        reader.setListener(beforeRead);
        assertSame(beforeRead, reader.getListener());
        verify(reader.unmarshal(new StringReader(xml.toString())));
        assertEquals(List.of("before", "after"), events);
    }
}
