import java.io.*;
import javax.swing.text.*;

public class SwingStyleStreams {
    public static void main(String[] args) throws Exception {
        SimpleAttributeSet attrs = new SimpleAttributeSet();
        StyleConstants.setBold(attrs, true);
        StyleConstants.setFontSize(attrs, 15);
        attrs.addAttribute("value", StyleConstants.Underline);
        ByteArrayOutputStream bytes = new ByteArrayOutputStream();
        ObjectOutputStream out = new ObjectOutputStream(bytes);
        StyleContext.writeAttributeSet(out, attrs);
        out.close();
        SimpleAttributeSet copy = new SimpleAttributeSet();
        ObjectInputStream in = new ObjectInputStream(new ByteArrayInputStream(bytes.toByteArray()));
        StyleContext.readAttributeSet(in, copy);
        System.out.println(copy.getAttributeCount() + "/" + StyleConstants.isBold(copy)
            + "/" + StyleConstants.getFontSize(copy) + "/"
            + (copy.getAttribute("value") == StyleConstants.Underline));
        attrs.addAttribute(new Object(), "unregistered");
        try {
            new StyleContext().writeAttributes(new ObjectOutputStream(bytes), attrs);
        } catch (NotSerializableException expected) {
            System.out.println(expected.getMessage());
        }
    }
}
