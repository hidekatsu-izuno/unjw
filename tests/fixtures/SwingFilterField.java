import javax.swing.JTextArea;
import javax.swing.JTextField;
import javax.swing.text.*;

public class SwingFilterField extends DocumentFilter {
    public void insertString(FilterBypass fb, int offset, String s, AttributeSet attrs)
            throws BadLocationException {
        System.out.println("insert " + offset + " " + s);
        fb.insertString(offset, s + "\n!", attrs);
    }
    public void replace(FilterBypass fb, int offset, int length, String s, AttributeSet attrs)
            throws BadLocationException {
        System.out.println("replace " + offset + " " + length + " " + s.replace('\n', '|'));
        if (!"skip".equals(s)) fb.replace(offset, length, s, attrs);
    }
    public static void main(String[] args) throws Exception {
        SwingFilterField filter = new SwingFilterField();
        JTextField field = new JTextField();
        AbstractDocument model = (AbstractDocument) field.getDocument();
        model.setDocumentFilter(filter);
        model.insertString(0, "a\nb", null);
        System.out.println(field.getText());
        field.setText("c\nd");
        field.select(0, 2);
        field.replaceSelection("skip");
        System.out.println(field.getText());
        field.replaceSelection("ok");
        System.out.println(field.getText());
        JTextArea area = new JTextArea("1234");
        ((AbstractDocument) area.getDocument()).setDocumentFilter(filter);
        area.replaceRange("a\nb", 1, 3);
        area.append("x");
        System.out.println(area.getText());
    }
}
