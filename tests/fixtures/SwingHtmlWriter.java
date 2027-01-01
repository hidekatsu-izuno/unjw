import java.io.*;
import javax.swing.text.*;
import javax.swing.text.html.*;

public class SwingHtmlWriter extends AbstractWriter {
    SwingHtmlWriter(Writer out, Document doc) { super(out, doc, 1, 4); }
    public void write() throws IOException, BadLocationException {
        Element root = getElementIterator().first();
        System.out.println(getStartOffset() + "/" + getEndOffset() + "/" + (root == getDocument().getDefaultRootElement())
            + "/" + inRange(root) + "/" + getLineLength() + "/" + getIndentSpace()
            + "/" + getCanWrapLines() + "/" + isLineEmpty());
        setLineSeparator("|");
        setLineLength(10);
        setIndentSpace(2);
        incrIndent();
        indent();
        write("one two three\nx");
        writeLineSeparator();
        decrIndent();
        setCanWrapLines(false);
        write("abc\ndef");
        write(NEWLINE);
        text(root);
        System.out.println(getCurrentLineLength() + "/" + getIndentLevel() + "/" + isLineEmpty());
    }
    static void show(StringWriter writer) {
        System.out.println(writer.toString().replace('\n', '|'));
    }
    public static void main(String[] args) throws Exception {
        PlainDocument plain = new PlainDocument();
        plain.insertString(0,"abcdef",null);
        StringWriter out = new StringWriter();
        new SwingHtmlWriter(out, plain).write();
        show(out);
        DefaultStyledDocument styled = new DefaultStyledDocument();
        SimpleAttributeSet attributes = new SimpleAttributeSet();
        StyleConstants.setBold(attributes, true);
        styled.insertString(0, "hello", attributes);
        out = new StringWriter();
        MinimalHTMLWriter minimal = new MinimalHTMLWriter(out, styled);
        minimal.write();
        show(out);
        HTMLDocument html = new HTMLDocument();
        html.insertString(0, "A<&>\"\u65e5", null);
        out = new StringWriter();
        HTMLWriter writer = new HTMLWriter(out, html);
        writer.write();
        show(out);
    }
}
