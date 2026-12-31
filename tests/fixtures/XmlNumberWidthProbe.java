import java.io.StringReader;
import java.io.StringWriter;
import java.util.Arrays;
import javax.xml.transform.Transformer;
import javax.xml.transform.TransformerFactory;
import javax.xml.transform.stream.StreamResult;
import javax.xml.transform.stream.StreamSource;

public class XmlNumberWidthProbe {
    public static void main(String[] args) throws Exception {
        // A runtime pattern avoids classfile string constant size limits.
        String sheet = "<xsl:stylesheet xmlns:xsl='http://www.w3.org/1999/XSL/Transform' version='1.0'>"
            + "<xsl:output method='text'/><xsl:param name='fmt'/><xsl:template match='/'>"
            + "<xsl:number value='42' format='{$fmt}'/>"
            + "<xsl:text>|</xsl:text>"
            + "<xsl:number value='42' format='{$fmt}' grouping-size='3' grouping-separator=','/>"
            + "</xsl:template></xsl:stylesheet>";
        Transformer t = TransformerFactory.newInstance().newTransformer(new StreamSource(new StringReader(sheet)));
        for (int width : new int[] {65535, 65536, 70000, 7, 3, 1}) {
            char[] digits = new char[width];
            Arrays.fill(digits, width == 70000 || width == 7 ? '٠' : '0');
            digits[width - 1] = (char) (digits[0] + 1);
            t.setParameter("fmt", new String(digits));
            StringWriter output = new StringWriter();
            t.transform(new StreamSource(new StringReader("<r/>")), new StreamResult(output));
            String result = output.toString();
            System.out.println(width + " " + result.length() + " " + result.hashCode() + " " + result.substring(result.length() - 2));
        }
    }
}
