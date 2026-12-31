// SPDX-License-Identifier: Apache-2.0
package others;

import java.io.*;
import java.util.*;
import javax.xml.datatype.DatatypeFactory;
import javax.xml.namespace.QName;
import javax.xml.parsers.DocumentBuilderFactory;
import javax.xml.transform.Result;
import javax.xml.transform.stream.StreamResult;
import javax.xml.transform.stream.StreamSource;
import javax.xml.validation.SchemaFactory;
import jakarta.xml.bind.*;
import jakarta.xml.bind.annotation.*;
import jakarta.xml.bind.annotation.adapters.*;
import jakarta.xml.bind.helpers.ValidationEventLocatorImpl;
import org.junit.jupiter.api.Test;
import others.binding.Inventory;
import static org.junit.jupiter.api.Assertions.*;

public class BindingSchemaBehaviorTest {
    private final BindingAnnotations model = new BindingAnnotations();
    private final JAXBContext context = model.context(Inventory.class);
    private final XmlSchema schema = Inventory.class.getPackage().getAnnotation(XmlSchema.class);

    BindingSchemaBehaviorTest() throws JAXBException {}

    private static Inventory inventory() throws Exception {
        var source = new Inventory();
        var item = new Inventory.Item();
        item.id = "fruit";
        item.label = "A & B";
        source.code = new Inventory.Code("23");
        source.items = new ArrayList<>(List.of(item));
        source.featured = item;
        source.quantities = List.of(4, 5, 6);
        source.extra.put(new QName("origin"), "west");
        source.cache = "unpublished";
        source.date = DatatypeFactory.newInstance().newXMLGregorianCalendar("2025-04-06");
        return source;
    }

    @Test void qualifiedElementsAndUnqualifiedAttributesFollowPackageDefaults() throws Exception {
        var doc = DocumentBuilderFactory.newDefaultNSInstance().newDocumentBuilder().newDocument();
        var source = inventory();
        context.createMarshaller().marshal(source, doc);
        var root = doc.getDocumentElement();
        assertEquals(XmlNsForm.QUALIFIED, schema.elementFormDefault());
        assertEquals(XmlNsForm.UNQUALIFIED, schema.attributeFormDefault());
        assertEquals(schema.namespace(), root.getNamespaceURI());
        XmlNs ns = schema.xmlns()[0];
        assertEquals(ns.namespaceURI(), root.lookupNamespaceURI(ns.prefix()));
        var attribute = Inventory.class.getField("code").getAnnotation(XmlAttribute.class);
        assertTrue(attribute.required());
        assertEquals("C-23", root.getAttributeNS(attribute.namespace().isEmpty() ? null : attribute.namespace(),
                attribute.name()));
        var adapters = Inventory.class.getPackage().getAnnotation(XmlJavaTypeAdapters.class).value();
        assertEquals(Inventory.CodeAdapter.class, adapters[0].value());
        var items = Inventory.class.getField("items").getAnnotation(XmlElementWrapper.class);
        assertTrue(items.required());
        var group = root.getElementsByTagNameNS(items.namespace(), items.name());
        assertEquals(1, group.getLength());
        model.used(XmlValue.class);
        assertEquals("A & B", group.item(0).getTextContent());
        model.used(XmlList.class);
        assertEquals("4 5 6", root.getElementsByTagNameNS(schema.namespace(), "quantities").item(0).getTextContent());
        model.used(XmlID.class);
        assertEquals("fruit", root.getElementsByTagNameNS(schema.namespace(), "featured").item(0).getTextContent());
        model.used(XmlAnyAttribute.class);
        assertEquals("west", root.getAttribute("origin"));
        model.used(XmlTransient.class);
        assertFalse(root.getTextContent().contains(source.cache));
        var copy = (Inventory) context.createUnmarshaller().unmarshal(doc);
        assertEquals(source.code, copy.code);
        model.used(XmlIDREF.class);
        assertSame(copy.items.getFirst(), copy.featured);
        assertEquals(source.extra, copy.extra);
        assertEquals(source.quantities, copy.quantities);
        assertNull(copy.cache);
        assertEquals(source.date, copy.date);
    }

    @Test void generatedSchemaRejectsMissingRequiredAttributesButAcceptsANilWrapper() throws Exception {
        var schemaText = new StringWriter();
        var namespaces = new ArrayList<String>();
        class Capture extends SchemaOutputResolver {
            Capture() { super(); }
            public Result createOutput(String namespace, String suggested) {
                namespaces.add(namespace);
                var result = new StreamResult(schemaText);
                result.setSystemId("file:/schema/" + suggested);
                return result;
            }
        }
        assertEquals("##generate", schema.location());
        SchemaOutputResolver sink = new Capture();
        context.generateSchema(new SchemaOutputResolver() {
            public Result createOutput(String namespace, String suggested) throws IOException {
                assertTrue(suggested.endsWith(".xsd"));
                return sink.createOutput(namespace, suggested);
            }
        });
        assertEquals(List.of(schema.namespace()), namespaces);
        var type = Inventory.class.getPackage().getAnnotation(XmlSchemaTypes.class).value()[0];
        assertTrue(schemaText.toString().contains(":" + type.name() + "\""));
        var validator = SchemaFactory.newDefaultInstance().newSchema(
                new StreamSource(new StringReader(schemaText.toString()))).newValidator();
        var source = inventory();
        source.items = null;
        source.featured = null;
        var unqualified = new StringWriter();
        context.createMarshaller().marshal(source, unqualified);
        var error = assertThrows(org.xml.sax.SAXParseException.class, () ->
                validator.validate(new StreamSource(new StringReader(unqualified.toString()))));
        assertTrue(error.getMessage().contains("origin"));
        source.extra.clear();
        source.extra.put(new QName("urn:metadata", "origin"), "west");
        var result = new StringWriter();
        context.createMarshaller().marshal(source, result);
        String xml = result.toString();
        assertTrue(Inventory.class.getField("items").getAnnotation(XmlElementWrapper.class).nillable());
        assertTrue(xml.contains(":nil=\"true\""));
        validator.validate(new StreamSource(new StringReader(xml)));
        String missing = xml.replace("code=\"C-23\"", "");
        assertThrows(org.xml.sax.SAXException.class,
                () -> validator.validate(new StreamSource(new StringReader(missing))));
    }

    @Test void nestedCallbacksBracketTheSameChildAndResolveItsParent() throws Exception {
        var original = inventory();
        var events = new ArrayList<String>();
        class Writing extends Marshaller.Listener {
            Writing() { super(); }
            public void beforeMarshal(Object object) {
                super.beforeMarshal(object);
                if (object instanceof Inventory.Item) {
                    assertSame(original.featured, object);
                    events.add("start");
                }
            }
            public void afterMarshal(Object object) {
                super.afterMarshal(object);
                if (object instanceof Inventory.Item) events.add("end");
            }
        }
        class Reading extends Unmarshaller.Listener {
            Reading() { super(); }
            public void beforeUnmarshal(Object child, Object parent) {
                super.beforeUnmarshal(child, parent);
                if (child instanceof Inventory.Item item) {
                    assertInstanceOf(Inventory.class, parent);
                    assertNull(item.label);
                    events.add("empty");
                }
            }
            public void afterUnmarshal(Object child, Object parent) {
                super.afterUnmarshal(child, parent);
                if (child instanceof Inventory.Item item) events.add(item.label);
            }
        }
        var writer = context.createMarshaller();
        writer.setListener(new Writing());
        var text = new StringWriter();
        writer.marshal(original, text);
        var reader = context.createUnmarshaller();
        reader.setListener(new Reading());
        var result = (Inventory) reader.unmarshal(new StringReader(text.toString()));
        assertEquals(List.of("start", "end", "empty", "A & B"), events);
        assertSame(result.featured, result.items.getFirst());
        var locator = new ValidationEventLocatorImpl(result.featured);
        assertEquals(-1, locator.getOffset());
        assertSame(result.featured, locator.getObject());
    }

    @Test void whitespaceNormalizationReplacesEachControlCharacterWithoutCollapsingSpaces() throws Exception {
        var adapter = new NormalizedStringAdapter();
        var check = NormalizedStringAdapter.class.getDeclaredMethod("isWhiteSpaceExceptSpace", char.class);
        check.setAccessible(true);
        for (char c : new char[]{'\r', '\n', '\t', ' ', '\u00a0', 'A'}) {
            boolean replace = (boolean) check.invoke(adapter, c);
            InvocationEvidence.record(check);
            assertEquals(c == '\t' || c == '\r' || c == '\n', replace);
            assertEquals(replace ? " " : String.valueOf(c), adapter.unmarshal(String.valueOf(c)));
        }
        assertEquals(" a   b\u00a0", adapter.unmarshal("\ta\r\n b\u00a0"));
    }

    @XmlRootElement(name = "parcel")
    @XmlType(propOrder = {"code", "description", "date"})
    public static class Parcel implements jakarta.xml.bind.Element {
        @XmlElement(name = "tracking")
        @XmlJavaTypeAdapter(Inventory.CodeAdapter.class)
        public Inventory.Code code;
        @XmlElementRef public Description description;
        @XmlSchemaType(name = "date") public javax.xml.datatype.XMLGregorianCalendar date;
    }

    @XmlRootElement(name = "label")
    public static class Description {
        @XmlAttribute public String language;
        @XmlValue public String value;
    }

    @Test void implicitTypesUseFieldTypesAndTheReferencedRootName() throws Exception {
        var bindings = model.context(Parcel.class, Description.class);
        var reader = bindings.createUnmarshaller();
        String xml = "<parcel><tracking>C-42</tracking><label language=\"en\">pear</label><date>2026-03-17</date></parcel>";
        var result = reader.unmarshal(new StringReader(xml));
        var element = InvocationEvidence.observed(jakarta.xml.bind.Element.class, result);
        var parcel = assertInstanceOf(Parcel.class, element);
        assertEquals("42", parcel.code.text());
        assertEquals("pear", parcel.description.value);
        assertEquals("en", parcel.description.language);
        assertEquals(17, parcel.date.getDay());
        parcel.date.setHour(12);
        parcel.date.setMinute(30);
        parcel.date.setSecond(0);
        var writer = new StringWriter();
        var marshaller = bindings.createMarshaller();
        marshaller.setProperty(Marshaller.JAXB_FRAGMENT, true);
        marshaller.marshal(element, writer);
        assertEquals(xml, writer.toString());
        InvocationEvidence.observedType(XmlType.DEFAULT.class, model.used(XmlType.class).factoryClass());
        InvocationEvidence.observedType(XmlElement.DEFAULT.class, model.used(XmlElement.class).type());
        InvocationEvidence.observedType(XmlElementRef.DEFAULT.class, model.used(XmlElementRef.class).type());
        InvocationEvidence.observedType(XmlSchemaType.DEFAULT.class, model.used(XmlSchemaType.class).type());
        InvocationEvidence.observedType(XmlJavaTypeAdapter.DEFAULT.class, model.used(XmlJavaTypeAdapter.class).type());
    }

    @XmlRegistry
    public static class Registry {
        @XmlElementDecl(namespace = "urn:labels", name = "caption", defaultValue = "unspecified")
        public JAXBElement<String> createCaption(String label) {
            return new JAXBElement<>(new QName("urn:labels", "caption"), String.class, label);
        }
    }

    @Test void registryMapsEmptyElementsToTheDeclaredDefaultButPreservesExplicitValues() throws Exception {
        var declarations = model.context(Registry.class);
        var registry = new Registry();
        var method = Registry.class.getMethod("createCaption", String.class);
        var declaration = method.getAnnotation(XmlElementDecl.class);
        var element = registry.createCaption("pear");
        var encoded = new StringWriter();
        declarations.createMarshaller().marshal(element, encoded);
        var reader = declarations.createUnmarshaller();
        var actual = (JAXBElement<?>) reader.unmarshal(new StringReader(encoded.toString()));
        assertEquals(declaration.namespace(), actual.getName().getNamespaceURI());
        assertEquals(element.getName(), actual.getName());
        assertEquals("pear", actual.getValue());
        var empty = (JAXBElement<?>) reader.unmarshal(new StringReader("<caption xmlns='urn:labels'/>"));
        model.used(XmlRegistry.class);
        assertEquals(declaration.defaultValue(), empty.getValue());
        assertTrue(empty.isGlobalScope());
        InvocationEvidence.observedType(JAXBElement.GlobalScope.class, empty.getScope());
        InvocationEvidence.observedType(XmlElementDecl.GLOBAL.class, model.used(XmlElementDecl.class).scope());
        assertThrows(UnmarshalException.class, () -> reader.unmarshal(new StringReader("<caption/>")));
    }
}
