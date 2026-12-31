import javax.swing.*;
import javax.swing.text.*;

public class SwingTextSettings {
    public static void main(String[] args) {
        JTextArea area = new JTextArea();
        System.out.println(area.getTabSize() + "/" + area.getDocument().getProperty("tabSize"));
        PlainDocument next = new PlainDocument();
        next.putProperty("tabSize", 3);
        area.setDocument(next);
        System.out.println(area.getTabSize());
        area.setTabSize(4);
        area.setDocument(new PlainDocument());
        area.setLineWrap(true);
        area.setWrapStyleWord(true);
        System.out.println(area.getTabSize() + "/" + area.getLineWrap() + "/" + area.getWrapStyleWord());
        System.out.println(next.getProperty("tabSize"));
        JTextField field = new JTextField("abcdef");
        System.out.println(field.getHorizontalAlignment());
        field.setHorizontalAlignment(SwingConstants.RIGHT);
        try { field.setHorizontalAlignment(SwingConstants.TOP); }
        catch (IllegalArgumentException ex) { System.out.println(ex.getMessage()); }
        BoundedRangeModel visibility = field.getHorizontalVisibility();
        visibility.setRangeProperties(2, 13, 0, 42, false);
        field.setScrollOffset(32);
        System.out.println(field.getHorizontalAlignment() + "/" + field.getScrollOffset() + "/" + visibility.getValue());
        JPasswordField password = new JPasswordField();
        System.out.println((int)password.getEchoChar() + "/" + password.echoCharIsSet());
        password.setEchoChar((char)0);
        System.out.println(password.echoCharIsSet());
        password.setEchoChar('x');
        System.out.println(password.getEchoChar());
    }
}
