// SPDX-License-Identifier: Apache-2.0
package others;

import jakarta.xml.bind.*;
import jakarta.xml.bind.annotation.*;
import jakarta.xml.bind.helpers.*;
import java.io.*;
import java.util.*;
import javax.xml.namespace.QName;
import javax.xml.parsers.DocumentBuilderFactory;
import javax.xml.transform.Result;
import javax.xml.transform.sax.SAXSource;
import javax.xml.validation.Schema;
import org.junit.jupiter.api.Test;
import org.w3c.dom.Node;
import org.xml.sax.InputSource;
import org.xml.sax.XMLReader;
import static org.junit.jupiter.api.Assertions.*;

public class BindingProviderTest {
    @XmlRootElement(name = "note")
    @XmlAccessorType(XmlAccessType.FIELD)
    public static class Note {
        @XmlMixed @XmlElementRefs(@XmlElementRef(type = Tag.class))
        public List<Object> body = new ArrayList<>();
    }

    @XmlRootElement(name = "tag")
    public static class Tag {
        @XmlValue public String name;
    }

    static class Writer extends AbstractMarshallerImpl {
        final Marshaller delegate;
        Writer(Marshaller delegate) { super(); this.delegate = delegate; }
        void options(boolean fragment, boolean indent, String withNamespace, String withoutNamespace) {
            super.setFragment(fragment);
            super.setFormattedOutput(indent);
            super.setSchemaLocation(withNamespace);
            super.setNoNSSchemaLocation(withoutNamespace);
        }
        public void marshal(Object value, Result destination) throws JAXBException {
            for (String key : List.of(JAXB_FORMATTED_OUTPUT, JAXB_FRAGMENT, JAXB_SCHEMA_LOCATION,
                    JAXB_NO_NAMESPACE_SCHEMA_LOCATION)) {
                var property = getProperty(key);
                if (property != null) delegate.setProperty(key, property);
            }
            delegate.marshal(value, destination);
        }
    }

    static class Reader extends AbstractUnmarshallerImpl {
        final Unmarshaller delegate;
        Reader(Unmarshaller delegate) { super(); this.delegate = delegate; }
        public Object unmarshal(Node node) throws JAXBException { return delegate.unmarshal(node); }
        public UnmarshallerHandler getUnmarshallerHandler() { return delegate.getUnmarshallerHandler(); }
        protected Object unmarshal(XMLReader reader, InputSource input) throws JAXBException {
            InvocationEvidence.callback();
            return delegate.unmarshal(new SAXSource(reader, input));
        }
    }

    static class Inspector extends JAXBIntrospector {
        final JAXBIntrospector delegate;
        Inspector(JAXBIntrospector delegate) { super(); this.delegate = delegate; }
        public boolean isElement(Object value) { return delegate.isElement(value); }
        public QName getElementName(Object value) { return delegate.getElementName(value); }
    }

    static class Context extends JAXBContext {
        final JAXBContext delegate;
        Context(JAXBContext delegate) { super(); this.delegate = delegate; }
        public Marshaller createMarshaller() throws JAXBException { return new Writer(delegate.createMarshaller()); }
        public Unmarshaller createUnmarshaller() throws JAXBException { return new Reader(delegate.createUnmarshaller()); }
        public JAXBIntrospector createJAXBIntrospector() { return new Inspector(delegate.createJAXBIntrospector()); }
        public Binder<Node> createBinder() { return new Changes(delegate.createBinder()); }
    }

    static class Changes extends Binder<Node> {
        final Binder<Node> delegate;
        int edits;
        Changes(Binder<Node> delegate) { super(); this.delegate = delegate; }
        public Object unmarshal(Node node) throws JAXBException { return delegate.unmarshal(node); }
        public <T> JAXBElement<T> unmarshal(Node node, Class<T> type) throws JAXBException {
            return delegate.unmarshal(node, type);
        }
        public void marshal(Object value, Node node) throws JAXBException { delegate.marshal(value, node); }
        public Node getXMLNode(Object value) { return delegate.getXMLNode(value); }
        public Object getJAXBNode(Node node) { return delegate.getJAXBNode(node); }
        public Node updateXML(Object value) throws JAXBException { return updateXML(value, getXMLNode(value)); }
        public Node updateXML(Object value, Node node) throws JAXBException {
            var changed = delegate.updateXML(value, node);
            edits++;
            return changed;
        }
        public Object updateJAXB(Node node) throws JAXBException {
            var changed = delegate.updateJAXB(node);
            edits++;
            return changed;
        }
        public void setSchema(Schema schema) { delegate.setSchema(schema); }
        public Schema getSchema() { return delegate.getSchema(); }
        public void setEventHandler(ValidationEventHandler handler) throws JAXBException { delegate.setEventHandler(handler); }
        public ValidationEventHandler getEventHandler() throws JAXBException { return delegate.getEventHandler(); }
        public void setProperty(String key, Object value) throws PropertyException { delegate.setProperty(key, value); }
        public Object getProperty(String key) throws PropertyException { return delegate.getProperty(key); }
    }

    @Test void helperPropertiesControlDocumentHeadersAndMixedContentSurvivesSax() throws Exception {
        var model = new BindingAnnotations();
        JAXBContext context = new Context(model.context(Note.class, Tag.class));
        var input = "<note>first<tag>blue</tag>last</note>";
        Note note = (Note) context.createUnmarshaller().unmarshal(new StringReader(input));
        model.used(XmlMixed.class);
        assertEquals(3, note.body.size());
        assertEquals("first", note.body.getFirst());
        assertEquals("blue", ((Tag) note.body.get(1)).name);
        assertEquals("last", note.body.getLast());
        var writer = (Writer) context.createMarshaller();
        writer.options(true, false, "urn:notes notes.xsd", "local.xsd");
        var xml = new StringWriter();
        writer.marshal(note, xml);
        assertTrue(xml.toString().startsWith("<note"));
        assertTrue(xml.toString().contains("schemaLocation=\"urn:notes notes.xsd\""));
        assertTrue(xml.toString().contains("noNamespaceSchemaLocation=\"local.xsd\""));
        assertTrue(xml.toString().endsWith(">first<tag>blue</tag>last</note>"));
        writer.options(false, true, "urn:notes notes.xsd", "local.xsd");
        var document = new StringWriter();
        writer.marshal(note, document);
        assertTrue(document.toString().startsWith("<?xml"));
        assertTrue(document.toString().contains("\n"));
        assertThrows(PropertyException.class, () -> writer.setProperty(Marshaller.JAXB_FRAGMENT, "true"));
    }

    @Test void binderSynchronizesEditsInBothDirectionsAndRetainsTheObject() throws Exception {
        JAXBContext context = new Context(new BindingAnnotations().context(Tag.class));
        var initial = new Tag();
        initial.name = "one";
        var info = context.createJAXBIntrospector();
        assertEquals(new QName("tag"), info.getElementName(initial));
        assertFalse(info.isElement(initial.name));
        var doc = DocumentBuilderFactory.newDefaultNSInstance().newDocumentBuilder().newDocument();
        var binder = (Changes) context.createBinder();
        binder.marshal(initial, doc);
        var tag = (Tag) binder.unmarshal(doc.getDocumentElement());
        assertEquals("one", tag.name);
        assertSame(doc.getDocumentElement(), binder.getXMLNode(tag));
        doc.getDocumentElement().setTextContent("two");
        assertSame(tag, binder.updateJAXB(doc.getDocumentElement()));
        assertEquals("two", tag.name);
        tag.name = "three";
        var updated = binder.updateXML(tag);
        assertSame(doc.getDocumentElement(), updated);
        assertEquals("three", updated.getTextContent());
        assertEquals("three", ((Tag) binder.unmarshal(updated)).name);
        assertEquals(2, binder.edits);
    }
}
