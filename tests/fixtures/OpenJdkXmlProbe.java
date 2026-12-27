import java.io.ByteArrayInputStream;
import java.io.StringReader;
import java.io.StringWriter;
import javax.xml.namespace.QName;
import javax.xml.parsers.DocumentBuilder;
import javax.xml.parsers.DocumentBuilderFactory;
import javax.xml.stream.XMLEventReader;
import javax.xml.stream.XMLInputFactory;
import javax.xml.stream.XMLOutputFactory;
import javax.xml.stream.XMLStreamReader;
import javax.xml.stream.events.Attribute;
import javax.xml.stream.events.DTD;
import javax.xml.stream.events.XMLEvent;
import javax.xml.transform.OutputKeys;
import javax.xml.transform.Transformer;
import javax.xml.transform.TransformerFactory;
import javax.xml.transform.stax.StAXResult;
import javax.xml.transform.stream.StreamSource;
import org.w3c.dom.Element;
import org.xml.sax.InputSource;
import org.xml.sax.SAXException;

public class OpenJdkXmlProbe {
    static void check(boolean ok, String message) {
        if (!ok) throw new AssertionError(message);
    }

    static void encoding(boolean events) throws Exception {
        Transformer transformer = TransformerFactory.newInstance().newTransformer();
        transformer.setOutputProperty(OutputKeys.ENCODING, "ISO-8859-1");
        XMLOutputFactory factory = XMLOutputFactory.newFactory();
        StringWriter text = new StringWriter();
        StAXResult result = events ? new StAXResult(factory.createXMLEventWriter(text))
            : new StAXResult(factory.createXMLStreamWriter(text));
        transformer.transform(new StreamSource(new StringReader("<root/>")), result);
        check(text.toString().contains("encoding=\"ISO-8859-1\""), "JDK-8241711 " + text);
    }

    static void doctype() throws Exception {
        String declaration = "<!DOCTYPE package PUBLIC '+//abc//123//EN' 'missing-6785375.dtd'>";
        String xml = "<?xml version='1.0'?>\n<!--before😀-->" + declaration + "<?after test?><package/>";
        XMLInputFactory factory = XMLInputFactory.newFactory();
        XMLEventReader reader = factory.createXMLEventReader(new StringReader(xml));
        check(reader.nextEvent().isStartDocument() && reader.nextEvent().getEventType() == XMLEvent.COMMENT,
            "JDK-6785375 prolog");
        XMLEvent peeked = reader.peek();
        XMLEvent event = reader.nextEvent();
        check(event == peeked && event instanceof DTD
            && declaration.equals(((DTD)event).getDocumentTypeDeclaration()), "JDK-6785375 declaration");
        check(reader.nextEvent().isProcessingInstruction() && reader.nextEvent().isStartElement(),
            "JDK-6785375 following events");
        reader.close();
        XMLStreamReader cursor = factory.createXMLStreamReader(new ByteArrayInputStream(xml.getBytes("UTF-8")));
        check(cursor.next() == XMLEvent.COMMENT && cursor.next() == XMLEvent.DTD
            && cursor.hasText() && declaration.equals(cursor.getText())
            && cursor.next() == XMLEvent.PROCESSING_INSTRUCTION, "JDK-6785375 cursor");
        cursor.close();
    }

    static void attributes() throws Exception {
        String xml = "<!DOCTYPE r [<!ATTLIST x a CDATA #FIXED 'v' b CDATA 'default'>]>"
            + "<r><x/><x b='explicit'>text</x><x a='v'/></r>";
        XMLInputFactory factory = XMLInputFactory.newFactory();
        XMLEventReader events = factory.createXMLEventReader(new StringReader(xml));
        int count = 0;
        while (events.hasNext()) {
            XMLEvent e = events.nextEvent();
            if (!e.isStartElement() || !"x".equals(e.asStartElement().getName().getLocalPart())) continue;
            Attribute a = e.asStartElement().getAttributeByName(new QName("a"));
            Attribute b = e.asStartElement().getAttributeByName(new QName("b"));
            check(a != null && "v".equals(a.getValue()) && a.isSpecified() == (count == 2),
                "JDK-8145963 fixed " + count);
            check(b != null && (count == 1 ? "explicit" : "default").equals(b.getValue())
                && b.isSpecified() == (count == 1), "JDK-8145963 default " + count);
            count++;
        }
        check(count == 3, "JDK-8145963 event count");
        XMLStreamReader cursor = factory.createXMLStreamReader(new StringReader(xml));
        check(cursor.next() == XMLEvent.DTD && xml.startsWith(cursor.getText()),
            "JDK-6785375 internal subset");
        cursor.nextTag();
        cursor.nextTag();
        check(cursor.getAttributeCount() == 2 && !cursor.isAttributeSpecified(0)
            && "v".equals(cursor.getAttributeValue(null, "a")), "JDK-8145963 cursor");
        cursor.close();
    }

    static Element parse(DocumentBuilder parser, String xml) throws Exception {
        return parser.parse(new InputSource(new StringReader(xml))).getDocumentElement();
    }

    static void names() throws Exception {
        DocumentBuilderFactory factory = DocumentBuilderFactory.newInstance();
        factory.setNamespaceAware(true);
        DocumentBuilder parser = factory.newDocumentBuilder();
        check("😀".equals(parse(parser, "<😀/>").getNodeName()), "JDK-8156925 root");
        String xml = "<𐀀:😀 xmlns:𐀀='urn:x' 𐀀:a😀='😀' _unjw0_0='ok'>"
            + "<!-- <😀/> --><![CDATA[<😀/>]]></𐀀:😀>";
        Element e = parse(parser, xml);
        check("𐀀:😀".equals(e.getNodeName()) && "urn:x".equals(e.getNamespaceURI())
            && "😀".equals(e.getAttributeNS("urn:x", "a😀"))
            && "ok".equals(e.getAttribute("_unjw0_0")) && "<😀/>".equals(e.getTextContent()),
            "JDK-8156925 names and content");
        for (String invalid : new String[] {"<😀></😁>", "<\udb80\udc00/>", "<1😀/>"}) {
            try {
                parse(parser, invalid);
                throw new AssertionError("JDK-8156925 accepted " + invalid);
            } catch (SAXException expected) {}
        }
    }

    public static void main(String[] args) throws Exception {
        encoding(false);
        encoding(true);
        doctype();
        attributes();
        names();
    }
}
