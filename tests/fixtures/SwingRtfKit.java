import java.io.*;
import javax.swing.text.*;
import javax.swing.text.rtf.RTFEditorKit;
public class SwingRtfKit {
    static void dump(StyledDocument d) throws Exception {
        String text=d.getText(0,d.getLength());
        System.out.println(text.replace('\n','|'));
        for (int i=0;i<text.length();i++) {
            if (text.charAt(i)=='\n') continue;
            AttributeSet a=d.getCharacterElement(i).getAttributes();
            System.out.print((StyleConstants.isBold(a)?"B":"-")+(StyleConstants.isItalic(a)?"I":"-"));
        }
        System.out.println("/"+StyleConstants.getAlignment(d.getParagraphElement(0).getAttributes()));
    }
    public static void main(String[] args) throws Exception {
        RTFEditorKit kit = new RTFEditorKit();
        String input="{\\rtf1\\ansi\\qc A{\\b B}{\\i C}\\par}";
        System.out.println(kit.getContentType());
        StyledDocument d=(StyledDocument)kit.createDefaultDocument();
        kit.read(new ByteArrayInputStream(input.getBytes("US-ASCII")),d,0);
        dump(d);
        StyledDocument second=(StyledDocument)kit.createDefaultDocument();
        kit.read(new StringReader(input),second,0);
        dump(second);
        try {kit.write(new StringWriter(),d,0,1);}
        catch(IOException e){System.out.println(e.getMessage());}
        ByteArrayOutputStream bytes = new ByteArrayOutputStream();
        kit.write(bytes,d,1,1);
        System.out.println(bytes.toString("ISO-8859-1").startsWith("{\\rtf1"));
        PlainDocument p = new PlainDocument();
        kit.read(new StringReader("a\r\nb"),p,0);
        System.out.println(p.getText(0,p.getLength()).replace('\n','|'));
    }
}
