import javax.xml.transform.*;
import javax.xml.transform.stream.*;
import java.io.*;
public class StylesheetSpaceProbe implements URIResolver {
    static StreamSource sheet(String body, String name) {
        return new StreamSource(new StringReader(
                "<xsl:stylesheet xmlns:xsl='http://www.w3.org/1999/XSL/Transform' version='1.0'>"
                + body + "</xsl:stylesheet>"), "file:/s/" + name);
    }
    public Source resolve(String href, String base) {
        return sheet("<xsl:preserve-space elements='" + (href.equals("exact.xsl") ? "r" : "*") + "'/>", href);
    }
    public static void main(String[] args) throws Exception {
        TransformerFactory f = TransformerFactory.newInstance();
        f.setURIResolver(new StylesheetSpaceProbe());
        for (String name : new String[]{"exact.xsl", "all.xsl", "local"}) {
            String rules = name.equals("local") ? "<xsl:preserve-space elements='r'/>"
                    : "<xsl:import href='" + name + "'/>";
            Transformer t = f.newTransformer(sheet(rules + "<xsl:strip-space elements='*'/>"
                    + "<xsl:output method='text'/><xsl:template match='/'><xsl:value-of select='count(/r/text())'/>"
                    + "</xsl:template>", "main.xsl"));
            StringWriter out = new StringWriter();
            t.transform(new StreamSource(new StringReader("<r>  <e/>  </r>")), new StreamResult(out));
            String expected = name.equals("local") ? "2" : "0";
            if (!expected.equals(out.toString())) throw new AssertionError(name + "=" + out);
        }
    }
}
