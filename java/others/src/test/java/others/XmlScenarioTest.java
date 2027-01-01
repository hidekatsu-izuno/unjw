// SPDX-License-Identifier: Apache-2.0

package others;

import java.util.*;

import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

@SuppressWarnings({"unchecked", "rawtypes", "deprecation", "removal"})
class XmlScenarioTest {

    private static org.w3c.dom.Element xmlElement() throws Exception {
        var doc = javax.xml.parsers.DocumentBuilderFactory.newDefaultInstance().newDocumentBuilder().newDocument();
        var root = doc.createElement("sample");
        doc.appendChild(root);
        root.setAttribute("id", "42");
        root.setTextContent("value");
        return root;
    }

    private static javax.xml.stream.XMLStreamReader reader() throws Exception {
        var stream = javax.xml.stream.XMLInputFactory.newFactory().createXMLStreamReader(
                new java.io.StringReader("<r xmlns:t='urn:test' t:id='42'>hello</r>"));
        stream.nextTag();
        return stream;
    }

    @Test
    void caseDatatypeFactoryNewXMLGregorianCalendar50553() throws Exception {
        javax.xml.datatype.DatatypeFactory value = javax.xml.datatype.DatatypeFactory.newDefaultInstance();
        assertThrows(java.lang.IllegalArgumentException.class, () -> value.newXMLGregorianCalendar(0, 0, 0, 0, 0, 0, 0, 0));
    }

    @Test
    void caseDatatypeFactoryNewXMLGregorianCalendarTime50556() throws Exception {
        javax.xml.datatype.DatatypeFactory value = javax.xml.datatype.DatatypeFactory.newDefaultInstance();
        assertThrows(java.lang.IllegalArgumentException.class, () -> value.newXMLGregorianCalendarTime(0, 0, 0, java.math.BigDecimal.TEN, 0));
    }

    @Test
    void caseDurationGetYears50562() throws Exception {
        javax.xml.datatype.Duration value = javax.xml.datatype.DatatypeFactory.newDefaultInstance().newDuration("P2DT3H");
        assertEquals(0, value.getYears());
    }

    @Test
    void caseDurationGetMonths50563() throws Exception {
        javax.xml.datatype.Duration value = javax.xml.datatype.DatatypeFactory.newDefaultInstance().newDuration("P2DT3H");
        assertEquals(0, value.getMonths());
    }

    @Test
    void caseDurationGetDays50564() throws Exception {
        javax.xml.datatype.Duration value = javax.xml.datatype.DatatypeFactory.newDefaultInstance().newDuration("P2DT3H");
        assertEquals(2, value.getDays());
    }

    @Test
    void caseDurationGetHours50565() throws Exception {
        javax.xml.datatype.Duration value = javax.xml.datatype.DatatypeFactory.newDefaultInstance().newDuration("P2DT3H");
        assertEquals(3, value.getHours());
    }

    @Test
    void caseDurationGetMinutes50566() throws Exception {
        javax.xml.datatype.Duration value = javax.xml.datatype.DatatypeFactory.newDefaultInstance().newDuration("P2DT3H");
        assertEquals(0, value.getMinutes());
    }

    @Test
    void caseDurationIsLongerThan50581() throws Exception {
        javax.xml.datatype.Duration value = javax.xml.datatype.DatatypeFactory.newDefaultInstance().newDuration("P2DT3H");
        assertEquals(false, value.isLongerThan(javax.xml.datatype.DatatypeFactory.newDefaultInstance().newDuration("P2DT3H")));
    }

    @Test
    void caseDurationIsShorterThan50582() throws Exception {
        javax.xml.datatype.Duration value = javax.xml.datatype.DatatypeFactory.newDefaultInstance().newDuration("P2DT3H");
        assertEquals(false, value.isShorterThan(javax.xml.datatype.DatatypeFactory.newDefaultInstance().newDuration("P2DT3H")));
    }

    @Test
    void caseXMLGregorianCalendarSetYear50590() throws Exception {
        javax.xml.datatype.XMLGregorianCalendar value = javax.xml.datatype.DatatypeFactory.newDefaultInstance().newXMLGregorianCalendar("2024-02-29T09:03:04Z");
            value.setYear(java.math.BigInteger.valueOf(7));
        assertEquals(7, value.getYear());
    }

    @Test
    void caseXMLGregorianCalendarSetYear50591() throws Exception {
        javax.xml.datatype.XMLGregorianCalendar value = javax.xml.datatype.DatatypeFactory.newDefaultInstance().newXMLGregorianCalendar("2024-02-29T09:03:04Z");
            value.setYear(0);
        assertEquals(0, value.getYear());
    }

    @Test
    void caseXMLGregorianCalendarSetMonth50592() throws Exception {
        javax.xml.datatype.XMLGregorianCalendar value = javax.xml.datatype.DatatypeFactory.newDefaultInstance().newXMLGregorianCalendar("2024-02-29T09:03:04Z");
        assertThrows(java.lang.IllegalArgumentException.class, () -> { value.setMonth(0); });
    }

    @Test
    void caseXMLGregorianCalendarSetDay50593() throws Exception {
        javax.xml.datatype.XMLGregorianCalendar value = javax.xml.datatype.DatatypeFactory.newDefaultInstance().newXMLGregorianCalendar("2024-02-29T09:03:04Z");
        assertThrows(java.lang.IllegalArgumentException.class, () -> { value.setDay(0); });
    }

    @Test
    void caseXMLGregorianCalendarSetHour50596() throws Exception {
        javax.xml.datatype.XMLGregorianCalendar value = javax.xml.datatype.DatatypeFactory.newDefaultInstance().newXMLGregorianCalendar("2024-02-29T09:03:04Z");
            value.setHour(0);
        assertEquals(0, value.getHour());
    }

    @Test
    void caseXMLGregorianCalendarSetMinute50597() throws Exception {
        javax.xml.datatype.XMLGregorianCalendar value = javax.xml.datatype.DatatypeFactory.newDefaultInstance().newXMLGregorianCalendar("2024-02-29T09:03:04Z");
            value.setMinute(0);
        assertEquals(0, value.getMinute());
    }

    @Test
    void caseXMLGregorianCalendarSetSecond50598() throws Exception {
        javax.xml.datatype.XMLGregorianCalendar value = javax.xml.datatype.DatatypeFactory.newDefaultInstance().newXMLGregorianCalendar("2024-02-29T09:03:04Z");
            value.setSecond(0);
        assertEquals(0, value.getSecond());
    }

    @Test
    void caseXMLGregorianCalendarSetFractionalSecond50600() throws Exception {
        javax.xml.datatype.XMLGregorianCalendar value = javax.xml.datatype.DatatypeFactory.newDefaultInstance().newXMLGregorianCalendar("2024-02-29T09:03:04Z");
        assertThrows(java.lang.IllegalArgumentException.class, () -> { value.setFractionalSecond(java.math.BigDecimal.TEN); });
    }

    @Test
    void caseXMLGregorianCalendarGetMonth50606() throws Exception {
        javax.xml.datatype.XMLGregorianCalendar value = javax.xml.datatype.DatatypeFactory.newDefaultInstance().newXMLGregorianCalendar("2024-02-29T09:03:04Z");
        assertEquals(2, value.getMonth());
    }

    @Test
    void caseXMLGregorianCalendarGetDay50607() throws Exception {
        javax.xml.datatype.XMLGregorianCalendar value = javax.xml.datatype.DatatypeFactory.newDefaultInstance().newXMLGregorianCalendar("2024-02-29T09:03:04Z");
        assertEquals(29, value.getDay());
    }

    @Test
    void caseXMLGregorianCalendarGetHour50609() throws Exception {
        javax.xml.datatype.XMLGregorianCalendar value = javax.xml.datatype.DatatypeFactory.newDefaultInstance().newXMLGregorianCalendar("2024-02-29T09:03:04Z");
        assertEquals(9, value.getHour());
    }

    @Test
    void caseXMLGregorianCalendarGetMinute50610() throws Exception {
        javax.xml.datatype.XMLGregorianCalendar value = javax.xml.datatype.DatatypeFactory.newDefaultInstance().newXMLGregorianCalendar("2024-02-29T09:03:04Z");
        assertEquals(3, value.getMinute());
    }

    @Test
    void caseXMLGregorianCalendarGetSecond50611() throws Exception {
        javax.xml.datatype.XMLGregorianCalendar value = javax.xml.datatype.DatatypeFactory.newDefaultInstance().newXMLGregorianCalendar("2024-02-29T09:03:04Z");
        assertEquals(4, value.getSecond());
    }

    @Test
    void caseXMLStreamReaderIsCharacters50909() throws Exception {
        javax.xml.stream.XMLStreamReader value = reader();
        assertEquals(false, value.isCharacters());
    }

    @Test
    void caseXMLStreamReaderIsWhiteSpace50910() throws Exception {
        javax.xml.stream.XMLStreamReader value = reader();
        value.next();
        assertEquals(false, value.isWhiteSpace());
    }

    @Test
    void caseXMLStreamReaderGetAttributeValue50918() throws Exception {
        javax.xml.stream.XMLStreamReader value = reader();
        assertEquals("42", value.getAttributeValue(0));
    }

    @Test
    void caseXMLStreamReaderGetNamespacePrefix50921() throws Exception {
        javax.xml.stream.XMLStreamReader value = reader();
        assertEquals("t", value.getNamespacePrefix(0));
    }

    @Test
    void caseXMLStreamReaderGetNamespaceURI50922() throws Exception {
        javax.xml.stream.XMLStreamReader value = reader();
        assertEquals("urn:test", value.getNamespaceURI(0));
    }

    @Test
    void caseEndElementGetNamespaces50997() throws Exception {
        javax.xml.stream.events.EndElement value = javax.xml.stream.XMLEventFactory.newFactory().createEndElement("s","urn:test","root");
        assertEquals(false, value.getNamespaces().hasNext());
    }

    @Test
    void caseXMLEventIsEntityReference51040() throws Exception {
        javax.xml.stream.events.XMLEvent value = javax.xml.stream.XMLEventFactory.newFactory().createCharacters("text");
        assertEquals(false, value.isEntityReference());
    }

    @Test
    void caseXMLEventGetSchemaType51048() throws Exception {
        javax.xml.stream.events.XMLEvent value = javax.xml.stream.XMLEventFactory.newFactory().createCharacters("text");
        assertNull(value.getSchemaType());
    }

    @Test
    void caseStreamReaderDelegateIsStartElement51077() throws Exception {
        javax.xml.stream.util.StreamReaderDelegate value = new javax.xml.stream.util.StreamReaderDelegate(reader());
        assertEquals(true, value.isStartElement());
    }

    @Test
    void caseStreamReaderDelegateIsEndElement51078() throws Exception {
        javax.xml.stream.util.StreamReaderDelegate value = new javax.xml.stream.util.StreamReaderDelegate(reader());
        assertEquals(false, value.isEndElement());
    }

    @Test
    void caseStreamReaderDelegateIsCharacters51079() throws Exception {
        javax.xml.stream.util.StreamReaderDelegate value = new javax.xml.stream.util.StreamReaderDelegate(reader());
        assertEquals(false, value.isCharacters());
    }

    @Test
    void caseStreamReaderDelegateIsWhiteSpace51080() throws Exception {
        javax.xml.stream.util.StreamReaderDelegate value = new javax.xml.stream.util.StreamReaderDelegate(reader());
        value.next();
        assertEquals(false, value.isWhiteSpace());
    }

    @Test
    void caseStreamReaderDelegateGetAttributeCount51082() throws Exception {
        javax.xml.stream.util.StreamReaderDelegate value = new javax.xml.stream.util.StreamReaderDelegate(reader());
        assertEquals(1, value.getAttributeCount());
    }

    @Test
    void caseStreamReaderDelegateGetAttributeName51083() throws Exception {
        javax.xml.stream.util.StreamReaderDelegate value = new javax.xml.stream.util.StreamReaderDelegate(reader());
        assertEquals("{urn:test}id", value.getAttributeName(0).toString());
    }

    @Test
    void caseStreamReaderDelegateGetAttributePrefix51084() throws Exception {
        javax.xml.stream.util.StreamReaderDelegate value = new javax.xml.stream.util.StreamReaderDelegate(reader());
        assertEquals("t", value.getAttributePrefix(0));
    }

    @Test
    void caseStreamReaderDelegateGetAttributeNamespace51085() throws Exception {
        javax.xml.stream.util.StreamReaderDelegate value = new javax.xml.stream.util.StreamReaderDelegate(reader());
        assertEquals("urn:test", value.getAttributeNamespace(0));
    }

    @Test
    void caseStreamReaderDelegateGetAttributeLocalName51086() throws Exception {
        javax.xml.stream.util.StreamReaderDelegate value = new javax.xml.stream.util.StreamReaderDelegate(reader());
        assertEquals("id", value.getAttributeLocalName(0));
    }

    @Test
    void caseStreamReaderDelegateGetAttributeType51087() throws Exception {
        javax.xml.stream.util.StreamReaderDelegate value = new javax.xml.stream.util.StreamReaderDelegate(reader());
        assertEquals("CDATA", value.getAttributeType(0));
    }

    @Test
    void caseStreamReaderDelegateGetAttributeValue51088() throws Exception {
        javax.xml.stream.util.StreamReaderDelegate value = new javax.xml.stream.util.StreamReaderDelegate(reader());
        assertEquals("42", value.getAttributeValue(0));
    }

    @Test
    void caseStreamReaderDelegateIsAttributeSpecified51089() throws Exception {
        javax.xml.stream.util.StreamReaderDelegate value = new javax.xml.stream.util.StreamReaderDelegate(reader());
        assertEquals(true, value.isAttributeSpecified(0));
    }

    @Test
    void caseStreamReaderDelegateGetNamespaceCount51090() throws Exception {
        javax.xml.stream.util.StreamReaderDelegate value = new javax.xml.stream.util.StreamReaderDelegate(reader());
        assertEquals(1, value.getNamespaceCount());
    }

    @Test
    void caseStreamReaderDelegateGetNamespacePrefix51091() throws Exception {
        javax.xml.stream.util.StreamReaderDelegate value = new javax.xml.stream.util.StreamReaderDelegate(reader());
        assertEquals("t", value.getNamespacePrefix(0));
    }

    @Test
    void caseStreamReaderDelegateGetNamespaceURI51092() throws Exception {
        javax.xml.stream.util.StreamReaderDelegate value = new javax.xml.stream.util.StreamReaderDelegate(reader());
        assertEquals("urn:test", value.getNamespaceURI(0));
    }

    @Test
    void caseStreamReaderDelegateGetEventType51093() throws Exception {
        javax.xml.stream.util.StreamReaderDelegate value = new javax.xml.stream.util.StreamReaderDelegate(reader());
        assertEquals(1, value.getEventType());
    }

    @Test
    void caseStreamReaderDelegateGetText51094() throws Exception {
        javax.xml.stream.util.StreamReaderDelegate value = new javax.xml.stream.util.StreamReaderDelegate(reader());
        value.next();
        assertEquals("hello", value.getText());
    }

    @Test
    void caseStreamReaderDelegateGetTextStart51097() throws Exception {
        javax.xml.stream.util.StreamReaderDelegate value = new javax.xml.stream.util.StreamReaderDelegate(reader());
        value.next();
        assertEquals(value.getParent().getTextStart(), value.getTextStart());
        assertEquals("hello", new String(value.getTextCharacters(), value.getTextStart(), value.getTextLength()));
    }

    @Test
    void caseStreamReaderDelegateGetTextLength51098() throws Exception {
        javax.xml.stream.util.StreamReaderDelegate value = new javax.xml.stream.util.StreamReaderDelegate(reader());
        value.next();
        assertEquals(5, value.getTextLength());
    }

    @Test
    void caseStreamReaderDelegateGetEncoding51099() throws Exception {
        javax.xml.stream.util.StreamReaderDelegate value = new javax.xml.stream.util.StreamReaderDelegate(reader());
        assertNull(value.getEncoding());
    }

    @Test
    void caseStreamReaderDelegateHasText51100() throws Exception {
        javax.xml.stream.util.StreamReaderDelegate value = new javax.xml.stream.util.StreamReaderDelegate(reader());
        assertEquals(false, value.hasText());
    }

    @Test
    void caseStreamReaderDelegateGetName51102() throws Exception {
        javax.xml.stream.util.StreamReaderDelegate value = new javax.xml.stream.util.StreamReaderDelegate(reader());
        assertEquals("r", value.getName().toString());
    }

    @Test
    void caseStreamReaderDelegateHasName51104() throws Exception {
        javax.xml.stream.util.StreamReaderDelegate value = new javax.xml.stream.util.StreamReaderDelegate(reader());
        assertEquals(true, value.hasName());
    }

    @Test
    void caseStreamReaderDelegateGetNamespaceURI51105() throws Exception {
        javax.xml.stream.util.StreamReaderDelegate value = new javax.xml.stream.util.StreamReaderDelegate(reader());
        assertEquals(value.getParent().getNamespaceURI(), value.getNamespaceURI());
        assertEquals("", value.getName().getNamespaceURI());
        var stream = javax.xml.stream.XMLInputFactory.newFactory().createXMLStreamReader(
                new java.io.StringReader("<t:r xmlns:t='urn:test'/>"));
        value.setParent(stream);
        value.nextTag();
        assertEquals("urn:test", value.getNamespaceURI());
    }

    @Test
    void caseStreamReaderDelegateGetPrefix51106() throws Exception {
        javax.xml.stream.util.StreamReaderDelegate value = new javax.xml.stream.util.StreamReaderDelegate(reader());
        assertEquals("", value.getPrefix());
    }

    @Test
    void caseStreamReaderDelegateGetVersion51107() throws Exception {
        javax.xml.stream.util.StreamReaderDelegate value = new javax.xml.stream.util.StreamReaderDelegate(reader());
        assertNull(value.getVersion());
    }

    @Test
    void caseStreamReaderDelegateIsStandalone51108() throws Exception {
        javax.xml.stream.util.StreamReaderDelegate value = new javax.xml.stream.util.StreamReaderDelegate(reader());
        assertEquals(false, value.isStandalone());
    }

    @Test
    void caseStreamReaderDelegateStandaloneSet51109() throws Exception {
        javax.xml.stream.util.StreamReaderDelegate value = new javax.xml.stream.util.StreamReaderDelegate(reader());
        assertEquals(false, value.standaloneSet());
    }

    @Test
    void caseStreamReaderDelegateGetCharacterEncodingScheme51110() throws Exception {
        javax.xml.stream.util.StreamReaderDelegate value = new javax.xml.stream.util.StreamReaderDelegate(reader());
        assertNull(value.getCharacterEncodingScheme());
    }

    @Test
    void caseStreamReaderDelegateGetPITarget51111() throws Exception {
        javax.xml.stream.util.StreamReaderDelegate value = new javax.xml.stream.util.StreamReaderDelegate(reader());
        assertThrows(java.lang.IllegalStateException.class, () -> value.getPITarget());
    }

    @Test
    void caseStreamReaderDelegateGetPIData51112() throws Exception {
        javax.xml.stream.util.StreamReaderDelegate value = new javax.xml.stream.util.StreamReaderDelegate(reader());
        assertThrows(java.lang.IllegalStateException.class, () -> value.getPIData());
    }

    @Test
    void caseTransformerFactoryGetURIResolver51200() throws Exception {
        javax.xml.transform.TransformerFactory value = javax.xml.transform.TransformerFactory.newDefaultInstance();
        assertNull(value.getURIResolver());
    }

    @Test
    void caseDOMResultSetNextSibling51228() throws Exception {
        javax.xml.transform.dom.DOMResult value = new javax.xml.transform.dom.DOMResult(xmlElement());
        assertThrows(java.lang.IllegalArgumentException.class, () -> { value.setNextSibling(xmlElement()); });
    }

    @Test
    void caseDOMResultGetNextSibling51229() throws Exception {
        javax.xml.transform.dom.DOMResult value = new javax.xml.transform.dom.DOMResult(xmlElement());
        assertNull(value.getNextSibling());
    }

    @Test
    void caseStreamSourceGetInputStream51325() throws Exception {
        javax.xml.transform.stream.StreamSource value = new javax.xml.transform.stream.StreamSource(new java.io.StringReader("<root/>"));
        assertNull(value.getInputStream());
    }

    @Test
    void caseStreamSourceGetPublicId51329() throws Exception {
        javax.xml.transform.stream.StreamSource value = new javax.xml.transform.stream.StreamSource(new java.io.StringReader("<root/>"));
        assertNull(value.getPublicId());
    }

    @Test
    void caseStreamSourceIsEmpty51333() throws Exception {
        javax.xml.transform.stream.StreamSource value = new javax.xml.transform.stream.StreamSource(new java.io.StringReader("<root/>"));
        assertEquals(false, value.isEmpty());
    }

    @Test
    void caseXPathGetXPathVariableResolver51400() throws Exception {
        javax.xml.xpath.XPath value = javax.xml.xpath.XPathFactory.newDefaultInstance().newXPath();
        assertNull(value.getXPathVariableResolver());
    }

    @Test
    void caseXPathGetXPathFunctionResolver51402() throws Exception {
        javax.xml.xpath.XPath value = javax.xml.xpath.XPathFactory.newDefaultInstance().newXPath();
        assertNull(value.getXPathFunctionResolver());
    }

    @Test
    void caseXPathGetNamespaceContext51404() throws Exception {
        javax.xml.xpath.XPath value = javax.xml.xpath.XPathFactory.newDefaultInstance().newXPath();
        assertNull(value.getNamespaceContext());
    }

    @Test
    void caseXPathEvaluate51408() throws Exception {
        javax.xml.xpath.XPath value = javax.xml.xpath.XPathFactory.newDefaultInstance().newXPath();
        assertThrows(javax.xml.xpath.XPathExpressionException.class, () -> value.evaluate("id", new org.xml.sax.InputSource("urn:example"), new javax.xml.namespace.QName("urn:test", "id")));
    }

    @Test
    void caseXPathEvaluateExpression51412() throws Exception {
        javax.xml.xpath.XPath value = javax.xml.xpath.XPathFactory.newDefaultInstance().newXPath();
        assertThrows(javax.xml.xpath.XPathExpressionException.class, () -> value.evaluateExpression("id", new org.xml.sax.InputSource("urn:example"), String.class));
    }

    @Test
    void caseXPathFactoryGetFeature51463() throws Exception {
        javax.xml.xpath.XPathFactory value = javax.xml.xpath.XPathFactory.newDefaultInstance();
        assertThrows(javax.xml.xpath.XPathFactoryConfigurationException.class, () -> value.getFeature("id"));
    }

    @Test
    void caseCharacterDataSubstringData51498() throws Exception {
        org.w3c.dom.CharacterData value = xmlElement().getOwnerDocument().createTextNode("test");
        assertEquals("", value.substringData(0, 0));
    }

    @Test
    void caseDOMStringListItem51560() throws Exception {
        org.w3c.dom.DOMStringList value = xmlElement().getOwnerDocument().getDomConfig().getParameterNames();
        assertEquals("comments", value.item(0));
    }

    @Test
    void caseDOMStringListGetLength51561() throws Exception {
        org.w3c.dom.DOMStringList value = xmlElement().getOwnerDocument().getDomConfig().getParameterNames();
        // Implementations may expose additional configuration parameters.
        var names = new HashSet<String>();
        for (int i = 0; i < value.getLength(); i++) {
            var name = value.item(i);
            assertNotNull(name);
            assertTrue(names.add(name), name);
            assertTrue(value.contains(name), name);
        }
        assertNull(value.item(value.getLength()));
        assertTrue(names.containsAll(List.of("comments", "namespaces", "error-handler",
                "cdata-sections", "entities", "validate", "well-formed")));
    }

    @Test
    void caseElementHasAttributeNS51619() throws Exception {
        org.w3c.dom.Element value = xmlElement();
        assertEquals(false, value.hasAttributeNS("id", "id"));
    }

    @Test
    void caseNamedNodeMapGetNamedItemNS51650() throws Exception {
        org.w3c.dom.NamedNodeMap value = xmlElement().getAttributes();
        assertNull(value.getNamedItemNS("id", "id"));
    }

    @Test
    void caseNodeIsSameNode51701() throws Exception {
        org.w3c.dom.Node value = xmlElement();
        assertEquals(false, value.isSameNode(xmlElement()));
    }

    @Test
    void caseProcessingInstructionGetTarget51716() throws Exception {
        org.w3c.dom.ProcessingInstruction value = xmlElement().getOwnerDocument().createProcessingInstruction("sample","data");
        assertEquals("sample", value.getTarget());
    }

    @Test
    void caseProcessingInstructionGetData51717() throws Exception {
        org.w3c.dom.ProcessingInstruction value = xmlElement().getOwnerDocument().createProcessingInstruction("sample","data");
        assertEquals("data", value.getData());
    }

    @Test
    void caseProcessingInstructionSetData51718() throws Exception {
        org.w3c.dom.ProcessingInstruction value = xmlElement().getOwnerDocument().createProcessingInstruction("sample","data");
            value.setData("id");
        assertEquals("id", value.getData());
    }

    @Test
    void caseLSInputGetCharacterStream51810() throws Exception {
        org.w3c.dom.ls.LSInput value = ((org.w3c.dom.ls.DOMImplementationLS) xmlElement().getOwnerDocument().getImplementation()).createLSInput();
        assertNull(value.getCharacterStream());
    }

    @Test
    void caseLSInputGetByteStream51812() throws Exception {
        org.w3c.dom.ls.LSInput value = ((org.w3c.dom.ls.DOMImplementationLS) xmlElement().getOwnerDocument().getImplementation()).createLSInput();
        assertNull(value.getByteStream());
    }

    @Test
    void caseLSInputGetBaseURI51820() throws Exception {
        org.w3c.dom.ls.LSInput value = ((org.w3c.dom.ls.DOMImplementationLS) xmlElement().getOwnerDocument().getImplementation()).createLSInput();
        assertNull(value.getBaseURI());
    }

    @Test
    void caseLSInputGetEncoding51822() throws Exception {
        org.w3c.dom.ls.LSInput value = ((org.w3c.dom.ls.DOMImplementationLS) xmlElement().getOwnerDocument().getImplementation()).createLSInput();
        assertNull(value.getEncoding());
    }

    @Test
    void caseLSOutputGetCharacterStream51830() throws Exception {
        org.w3c.dom.ls.LSOutput value = ((org.w3c.dom.ls.DOMImplementationLS) xmlElement().getOwnerDocument().getImplementation()).createLSOutput();
        assertNull(value.getCharacterStream());
    }

    @Test
    void caseLSOutputGetByteStream51832() throws Exception {
        org.w3c.dom.ls.LSOutput value = ((org.w3c.dom.ls.DOMImplementationLS) xmlElement().getOwnerDocument().getImplementation()).createLSOutput();
        assertNull(value.getByteStream());
    }

    @Test
    void caseLSSerializerGetNewLine51869() throws Exception {
        org.w3c.dom.ls.LSSerializer value = ((org.w3c.dom.ls.DOMImplementationLS) xmlElement().getOwnerDocument().getImplementation()).createLSSerializer();
        assertEquals("\n", value.getNewLine());
    }

    @Test
    void caseLSSerializerSetNewLine51870() throws Exception {
        org.w3c.dom.ls.LSSerializer value = ((org.w3c.dom.ls.DOMImplementationLS) xmlElement().getOwnerDocument().getImplementation()).createLSSerializer();
            value.setNewLine("id");
        assertEquals("id", value.getNewLine());
    }

    @Test
    void caseInputSourceIsEmpty52043() throws Exception {
        org.xml.sax.InputSource value = new org.xml.sax.InputSource("urn:example");
        assertEquals(false, value.isEmpty());
    }

    @Test
    void caseAttributes2ImplIsDeclared52110() throws Exception {
        org.xml.sax.ext.Attributes2Impl value = new org.xml.sax.ext.Attributes2Impl();
        assertThrows(java.lang.ArrayIndexOutOfBoundsException.class, () -> value.isDeclared(0));
    }

    @Test
    void caseAttributes2ImplIsDeclared52112() throws Exception {
        org.xml.sax.ext.Attributes2Impl value = new org.xml.sax.ext.Attributes2Impl();
        assertThrows(java.lang.IllegalArgumentException.class, () -> value.isDeclared("id"));
    }

    @Test
    void caseAttributes2ImplIsSpecified52113() throws Exception {
        org.xml.sax.ext.Attributes2Impl value = new org.xml.sax.ext.Attributes2Impl();
        assertThrows(java.lang.ArrayIndexOutOfBoundsException.class, () -> value.isSpecified(0));
    }

    @Test
    void caseAttributes2ImplIsSpecified52114() throws Exception {
        org.xml.sax.ext.Attributes2Impl value = new org.xml.sax.ext.Attributes2Impl();
        assertThrows(java.lang.IllegalArgumentException.class, () -> value.isSpecified("id", "id"));
    }

    @Test
    void caseAttributesImplGetURI52180() throws Exception {
        org.xml.sax.helpers.AttributesImpl value = new org.xml.sax.helpers.AttributesImpl();
        assertNull(value.getURI(0));
    }

    @Test
    void caseAttributesImplGetType52183() throws Exception {
        org.xml.sax.helpers.AttributesImpl value = new org.xml.sax.helpers.AttributesImpl();
        assertNull(value.getType(0));
    }

    @Test
    void caseAttributesImplGetIndex52186() throws Exception {
        org.xml.sax.helpers.AttributesImpl value = new org.xml.sax.helpers.AttributesImpl();
        assertEquals(-1, value.getIndex("id"));
    }

    @Test
    void caseAttributesImplGetType52187() throws Exception {
        org.xml.sax.helpers.AttributesImpl value = new org.xml.sax.helpers.AttributesImpl();
        assertNull(value.getType("id", "id"));
    }

    @Test
    void caseXMLFilterImplGetDTDHandler52287() throws Exception {
        org.xml.sax.helpers.XMLFilterImpl value = new org.xml.sax.helpers.XMLFilterImpl();
        assertNull(value.getDTDHandler());
    }

    @Test
    void caseXMLFilterImplGetContentHandler52289() throws Exception {
        org.xml.sax.helpers.XMLFilterImpl value = new org.xml.sax.helpers.XMLFilterImpl();
        assertNull(value.getContentHandler());
    }

    @Test
    void caseXMLFilterImplResolveEntity52294() throws Exception {
        org.xml.sax.helpers.XMLFilterImpl value = new org.xml.sax.helpers.XMLFilterImpl();
        assertNull(value.resolveEntity("id", "id"));
    }
}
