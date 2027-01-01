import java.io.*;
import javax.swing.text.*;
public class SwingEditorKit {
    static String escaped(String s) { return s.replace("\r", "R").replace("\n", "N"); }
    static class ShortReader extends StringReader {
        ShortReader(String text) { super(text); }
        public int read(char[] b, int offset, int n) throws IOException {
            return super.read(b, offset, Math.min(2, n));
        }
    }
    public static void main(String[] args) throws Exception {
        EditorKit k = new DefaultEditorKit();
        System.out.println(k.getContentType()+"/"+k.getViewFactory()+"/"+k.createCaret()+"/"+(k.clone()!=k));
        for (String input : new String[]{"ab\rc\r", "a\r\nb\rc\n", "😀\n\n", "x\r\r\ny", ""}) {
            Document doc = k.createDefaultDocument();
            k.read(new ShortReader(input), doc, 0);
            System.out.println(escaped(doc.getText(0,doc.getLength())) + "/" +
                escaped((String)doc.getProperty(DefaultEditorKit.EndOfLineStringProperty)));
            StringWriter out = new StringWriter();
            k.write(out, doc, 0, doc.getLength());
            System.out.println(escaped(out.toString()));
            try { k.write(out, doc, 1, doc.getLength()); }
            catch (BadLocationException e) { System.out.println(e.getMessage() + "/" + e.offsetRequested()); }
        }
        Document doc = k.createDefaultDocument();
        k.read(new ByteArrayInputStream(new byte[]{65,13,10,66}),doc,0);
        ByteArrayOutputStream out = new ByteArrayOutputStream();
        k.write(out,doc,0,3);
        System.out.println(escaped(out.toString("UTF-8")));
        StyledEditorKit sk = new StyledEditorKit();
        StyleConstants.setBold(sk.getInputAttributes(),true);
        StyledDocument styled = (StyledDocument)sk.createDefaultDocument();
        sk.read(new StringReader("bold"),styled,0);
        System.out.println(StyleConstants.isBold(styled.getCharacterElement(2).getAttributes()));
        System.out.println(StyleConstants.isBold(((StyledEditorKit)sk.clone()).getInputAttributes()));
    }
}
