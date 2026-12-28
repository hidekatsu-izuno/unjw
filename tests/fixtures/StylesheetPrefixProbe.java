import java.io.StringReader;
import javax.xml.transform.*;
import javax.xml.transform.stream.StreamSource;

public class StylesheetPrefixProbe {
    private static StreamSource sheet(String exclude) {
        return new StreamSource(new StringReader(
                "<xsl:stylesheet xmlns:xsl='http://www.w3.org/1999/XSL/Transform' version='1.0' "
                + "xmlns:d='urn:data' exclude-result-prefixes='" + exclude + "'>"
                + "<xsl:template match='/'><result/></xsl:template></xsl:stylesheet>"));
    }

    public static void main(String[] args) throws Exception {
        TransformerFactory f = TransformerFactory.newInstance();
        f.newTemplates(sheet("d"));
        try {
            f.newTemplates(sheet("d missing"));
            throw new AssertionError("undeclared prefix");
        } catch (TransformerConfigurationException expected) {}
        f.newTransformer(sheet("d"));
    }
}
