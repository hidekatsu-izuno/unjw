import java.io.StringReader;
import javax.xml.parsers.SAXParserFactory;
import org.xml.sax.*;
import org.xml.sax.ext.DefaultHandler2;

public class SaxSubsetProbe extends DefaultHandler2 {
    private final StringBuilder events = new StringBuilder();
    private String root;

    public InputSource getExternalSubset(String name, String base) throws SAXException {
        if (root != null) throw new AssertionError("duplicate subset");
        root = name;
        if ("bad".equals(name)) throw new SAXException("subset");
        if ("empty".equals(name)) return null;
        return source("<!ENTITY i 'v'><!ENTITY e 'a&i;b'>");
    }

    private static InputSource source(String text) {
        return new InputSource(new StringReader(text));
    }

    public InputSource resolveEntity(String name, String pub, String base, String system) {
        events.append('[').append(name).append(']');
        return source(system.endsWith(".dtd") ? "<!ENTITY e SYSTEM 'e.txt'>" : "ok");
    }

    public void startEntity(String name) {
        if (!name.equals("[dtd]")) events.append('+').append(name);
    }

    public void endEntity(String name) {
        if (!name.equals("[dtd]")) events.append('-').append(name);
    }

    public void characters(char[] chars, int start, int count) {
        events.append(chars, start, count);
    }

    private void check(XMLReader reader, String xml, String expectedRoot, String expected) throws Exception {
        events.setLength(0);
        root = null;
        reader.parse(source(xml));
        if (!java.util.Objects.equals(expectedRoot, root) || !expected.contentEquals(events))
            throw new AssertionError(xml + " " + root + " " + events);
    }

    public static void main(String[] args) throws Exception {
        XMLReader reader = SAXParserFactory.newInstance().newSAXParser().getXMLReader();
        SaxSubsetProbe probe = new SaxSubsetProbe();
        reader.setContentHandler(probe);
        reader.setProperty("http://xml.org/sax/properties/lexical-handler", probe);
        probe.check(reader, "<!DOCTYPE x [<!ENTITY e 'v'>]><x>&e;</x>", null, "+ev-e");
        reader.setEntityResolver(probe);
        probe.check(reader, "<empty>plain</empty>", "empty", "plain");
        probe.check(reader, "<?xml version='1.0'?><!--a--><root>&e;</root>", "root", "+ea+iv-ib-e");
        probe.check(reader, "<!DOCTYPE x><x>&e;</x>", "x", "+ea+iv-ib-e");
        probe.check(reader, "<!DOCTYPE x SYSTEM 'x.dtd'><x>&e;</x>", null, "[[dtd]][e]+eok-e");
        try {
            probe.check(reader, "<bad/>", "bad", "");
            throw new AssertionError("missing exception");
        } catch (SAXException ex) {
            if (!"subset".equals(ex.getMessage())) throw ex;
        }
    }
}
