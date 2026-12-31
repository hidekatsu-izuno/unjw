import javax.swing.*;
import javax.swing.text.*;
public class SwingText {
    public static void main(String[] args) throws Exception {
        JTextArea area = new JTextArea("a\nb\n", 4, 8);
        System.out.println(area.getUIClassID() + " " + area.getRows() + " " + area.getColumns());
        area.insert("x", 1);
        area.append("c\n");
        area.replaceRange("\ud83d\ude03", 3, 4);
        System.out.println(area.getLineCount() + " " + area.getText());
        for (int i = 0; i < area.getLineCount(); i++)
            System.out.println(area.getLineStartOffset(i) + "/" + area.getLineEndOffset(i));
        for (int i = 0; i <= area.getDocument().getLength(); i++)
            System.out.print(area.getLineOfOffset(i));
        System.out.println();
        try { area.getLineEndOffset(9); }
        catch (BadLocationException e) { System.out.println("line " + e.offsetRequested()); }
        try { area.insert("x", -1); }
        catch (IllegalArgumentException e) { System.out.println("bad insert"); }
        PlainDocument doc = new PlainDocument();
        JTextField field = new JTextField(doc, "a\nb", 9);
        System.out.println(field.getText() + " " + field.getColumns() + " " + (field.getDocument() == doc));
        doc.insertString(0, "1\n", null);
        field.setEditable(false);
        System.out.println(field.getText() + " " + field.getText(1, 2) + " " + field.isEditable());
        field.setText(null);
        System.out.println(doc.getLength());
        JPasswordField password = new JPasswordField("abc", 6);
        char[] value = password.getPassword();
        value[0] = 'x';
        System.out.println(password.getPassword()[0] + " " + password.getColumns());
    }
}
