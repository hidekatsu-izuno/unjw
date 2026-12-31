// SPDX-License-Identifier: Apache-2.0
package others;

import java.io.*;
import java.util.*;
import javax.xml.XMLConstants;
import javax.xml.transform.*;
import javax.xml.transform.stream.StreamSource;
import javax.xml.transform.sax.SAXResult;
import javax.xml.validation.*;
import org.w3c.dom.TypeInfo;
import org.w3c.dom.ls.LSResourceResolver;
import org.xml.sax.*;
import org.xml.sax.helpers.DefaultHandler;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class SchemaProviderTest {
    static class Factory extends SchemaFactory {
        final SchemaFactory delegate;
        Factory(SchemaFactory delegate) { super(); this.delegate = delegate; }
        public boolean isSchemaLanguageSupported(String schemaLanguage) {
            return delegate.isSchemaLanguageSupported(schemaLanguage);
        }
        public void setErrorHandler(ErrorHandler errorHandler) { delegate.setErrorHandler(errorHandler); }
        public ErrorHandler getErrorHandler() { return delegate.getErrorHandler(); }
        public void setResourceResolver(LSResourceResolver resourceResolver) {
            delegate.setResourceResolver(resourceResolver);
        }
        public LSResourceResolver getResourceResolver() { return delegate.getResourceResolver(); }
        public Schema newSchema(Source[] schemas) throws SAXException { return delegate.newSchema(schemas); }
        public Schema newSchema() throws SAXException { return delegate.newSchema(); }
    }

    static class Rules extends Schema {
        final Schema delegate;
        Rules(Schema delegate) { super(); this.delegate = delegate; }
        public Validator newValidator() { return delegate.newValidator(); }
        public ValidatorHandler newValidatorHandler() { return delegate.newValidatorHandler(); }
    }

    static class Check extends Validator {
        final Validator delegate;
        Check(Validator delegate) { super(); this.delegate = delegate; }
        public void reset() { delegate.reset(); }
        public void validate(Source source, Result result) throws SAXException, IOException {
            delegate.validate(source, result);
        }
        public void setErrorHandler(ErrorHandler errorHandler) { delegate.setErrorHandler(errorHandler); }
        public ErrorHandler getErrorHandler() { return delegate.getErrorHandler(); }
        public void setResourceResolver(LSResourceResolver resourceResolver) {
            delegate.setResourceResolver(resourceResolver);
        }
        public LSResourceResolver getResourceResolver() { return delegate.getResourceResolver(); }
    }

    static class Sink extends ValidatorHandler {
        final ValidatorHandler delegate;
        Sink(ValidatorHandler delegate) { super(); this.delegate = delegate; }
        public void setContentHandler(ContentHandler receiver) { delegate.setContentHandler(receiver); }
        public ContentHandler getContentHandler() { return delegate.getContentHandler(); }
        public void setErrorHandler(ErrorHandler errorHandler) { delegate.setErrorHandler(errorHandler); }
        public ErrorHandler getErrorHandler() { return delegate.getErrorHandler(); }
        public void setResourceResolver(LSResourceResolver resourceResolver) {
            delegate.setResourceResolver(resourceResolver);
        }
        public LSResourceResolver getResourceResolver() { return delegate.getResourceResolver(); }
        public TypeInfoProvider getTypeInfoProvider() { return delegate.getTypeInfoProvider(); }
        public void setDocumentLocator(Locator locator) { delegate.setDocumentLocator(locator); }
        public void startDocument() throws SAXException { delegate.startDocument(); }
        public void endDocument() throws SAXException { delegate.endDocument(); }
        public void startPrefixMapping(String prefix, String uri) throws SAXException {
            delegate.startPrefixMapping(prefix, uri);
        }
        public void endPrefixMapping(String prefix) throws SAXException { delegate.endPrefixMapping(prefix); }
        public void startElement(String uri, String localName, String qName, Attributes atts) throws SAXException {
            delegate.startElement(uri, localName, qName, atts);
        }
        public void endElement(String uri, String localName, String qName) throws SAXException {
            delegate.endElement(uri, localName, qName);
        }
        public void characters(char ch[], int start, int length) throws SAXException {
            delegate.characters(ch, start, length);
        }
        public void ignorableWhitespace(char ch[], int start, int length) throws SAXException {
            delegate.ignorableWhitespace(ch, start, length);
        }
        public void processingInstruction(String target, String data) throws SAXException {
            delegate.processingInstruction(target, data);
        }
        public void skippedEntity(String name) throws SAXException { delegate.skippedEntity(name); }
    }

    static class Types extends TypeInfoProvider {
        final TypeInfoProvider delegate;
        Types(TypeInfoProvider delegate) { super(); this.delegate = delegate; }
        public TypeInfo getElementTypeInfo() { return delegate.getElementTypeInfo(); }
        public TypeInfo getAttributeTypeInfo(int index) { return delegate.getAttributeTypeInfo(index); }
        public boolean isIdAttribute(int index) { return delegate.isIdAttribute(index); }
        public boolean isSpecified(int index) { return delegate.isSpecified(index); }
    }

    @SuppressWarnings("deprecation")
    static class Loader extends SchemaFactoryLoader {
        Loader() { super(); }
        public SchemaFactory newFactory(String language) {
            var provider = SchemaFactory.newDefaultInstance();
            return provider.isSchemaLanguageSupported(language) ? new Factory(provider) : null;
        }
    }

    @Test void schemaAddsDefaultAttributesAndReportsTheirOriginOnlyDuringCallbacks() throws Exception {
        var loader = new Loader();
        assertNull(loader.newFactory("urn:unknown"));
        var factory = loader.newFactory(XMLConstants.W3C_XML_SCHEMA_NS_URI);
        var rules = new Rules(factory.newSchema(new StreamSource(new StringReader("""
                <xs:schema xmlns:xs="http://www.w3.org/2001/XMLSchema">
                  <xs:element name="row">
                    <xs:complexType>
                      <xs:attribute name="n" type="xs:int" default="9"/>
                    </xs:complexType>
                  </xs:element>
                </xs:schema>
                """))));
        var check = new Check(rules.newValidator());
        assertThrows(SAXException.class, () -> check.validate(new StreamSource(new StringReader("<row n='bad'/>"))));
        check.reset();
        check.validate(new StreamSource(new StringReader("<row/>")));
        var sink = new Sink(rules.newValidatorHandler());
        var types = new Types(sink.getTypeInfoProvider());
        assertThrows(IllegalStateException.class, types::getElementTypeInfo);
        var observed = new ArrayList<String>();
        sink.setContentHandler(new DefaultHandler() {
            public void startElement(String uri, String local, String name, Attributes attributes) {
                int index = attributes.getIndex("n");
                assertNotNull(types.getElementTypeInfo());
                assertFalse(types.isIdAttribute(index));
                observed.add(types.getAttributeTypeInfo(index).getTypeName() + "=" + attributes.getValue(index)
                        + "/" + types.isSpecified(index));
            }
        });
        for (String xml : List.of("<row/>", "<row n='3'/>")) {
            TransformerFactory.newDefaultInstance().newTransformer().transform(
                    new StreamSource(new StringReader(xml)), new SAXResult(sink));
        }
        assertEquals(List.of("int=9/false", "int=3/true"), observed);
        assertThrows(IllegalStateException.class, () -> types.isSpecified(0));
    }
}
