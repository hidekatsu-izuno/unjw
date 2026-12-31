import javax.swing.*;
import javax.swing.text.*;

public class SwingCaret {
    static void show(JTextComponent text) {
        System.out.println(text.getCaretPosition() + "/" + text.getSelectionStart()
            + "/" + text.getSelectionEnd() + " " + text.getSelectedText());
    }
    public static void main(String[] args) throws Exception {
        JTextField field = new JTextField("a\ud83d\ude03bcd");
        show(field);
        field.setCaretPosition(4);
        field.moveCaretPosition(1);
        show(field);
        field.setSelectionStart(3);
        show(field);
        field.setSelectionEnd(2);
        show(field);
        field.select(-2, 30);
        show(field);
        field.select(1, 3);
        field.replaceSelection("hi\nx");
        System.out.println(field.getText());
        show(field);
        field.selectAll();
        field.replaceSelection(null);
        show(field);
        JTextArea area = new JTextArea("abcdef");
        area.select(1,5);
        area.getDocument().remove(2,4);
        show(area);
        try { area.setCaretPosition(-1); }
        catch (IllegalArgumentException e) { System.out.println("bad caret"); }
        try { area.moveCaretPosition(3); }
        catch (IllegalArgumentException e) { System.out.println("bad move"); }
        show(area);
        area.setText("abc");
        show(area);
    }
}
