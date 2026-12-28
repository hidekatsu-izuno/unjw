import java.io.StringReader;
import java.io.StringWriter;
import javax.xml.parsers.DocumentBuilderFactory;
import javax.xml.transform.*;
import javax.xml.transform.dom.DOMSource;
import javax.xml.transform.stream.*;
import org.w3c.dom.Document;
import org.xml.sax.InputSource;

public class XmlDeclarationProbe {
    private static String render(Source input, String standalone, String encoding) throws Exception {
        Transformer transformer = TransformerFactory.newInstance().newTransformer();
        if (standalone != null) transformer.setOutputProperty(OutputKeys.STANDALONE, standalone);
        if (encoding != null) transformer.setOutputProperty(OutputKeys.ENCODING, encoding);
        StringWriter output = new StringWriter();
        transformer.transform(input, new StreamResult(output));
        String xml = output.toString();
        return xml.substring(0, xml.indexOf("?>") + 2);
    }

    public static void main(String[] args) throws Exception {
        for (String value : new String[]{"", "yes", "no"}) {
            String attribute = value.isEmpty() ? "" : " standalone=\"" + value + "\"";
            String xml = "<?xml version='1.0' encoding='ISO-8859-1'" + attribute + "?><r/>";
            Document document = DocumentBuilderFactory.newInstance().newDocumentBuilder()
                    .parse(new InputSource(new StringReader(xml)));
            if (document.getXmlStandalone() != value.equals("yes")) throw new AssertionError(value);
            String expected = "<?xml version=\"1.0\" encoding=\"UTF-8\"" + attribute + "?>";
            for (Source source : new Source[]{new DOMSource(document), new StreamSource(new StringReader(xml))}) {
                String result = render(source, null, null);
                if (!expected.equals(result)) throw new AssertionError(result);
            }
            document.setXmlStandalone(true);
            String changed = render(new DOMSource(document), null, null);
            if (!changed.contains("standalone=\"yes\"")) throw new AssertionError(changed);
            String forced = render(new DOMSource(document), "no", "UTF-16");
            if (!forced.contains("encoding=\"UTF-16\" standalone=\"no\"")) throw new AssertionError(forced);
        }
    }
}
