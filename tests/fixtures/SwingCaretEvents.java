import javax.swing.*;
import javax.swing.event.*;
import javax.swing.text.*;

public class SwingCaretEvents {
    public static void main(String[] args) throws Exception {
        JTextArea text = new JTextArea("abcd");
        DefaultCaret c = new DefaultCaret();
        text.setCaret(c);
        ChangeListener changes = e -> System.out.println("changed " + (e.getSource() == c));
        CaretListener log = e -> System.out.println((e.getSource() == text) + "/" + e.getDot() + "/" + e.getMark());
        c.addChangeListener(changes);
        text.addCaretListener(log);
        System.out.println(c.getChangeListeners().length + "/" + text.getCaretListeners().length);
        text.select(1, 3);
        text.setCaretPosition(2);
        c.setUpdatePolicy(DefaultCaret.ALWAYS_UPDATE);
        Document doc = text.getDocument();
        doc.insertString(1,"xx",null);
        doc.remove(1,1);
        c.setUpdatePolicy(DefaultCaret.NEVER_UPDATE);
        doc.insertString(0,"abc",null);
        System.out.println(c.getDot() + "/" + c.getMark());
        c.removeChangeListener(changes);
        text.removeCaretListener(log);
        text.setCaretPosition(1);
        System.out.println(c.getChangeListeners().length + "/" + text.getCaretListeners().length);
    }
}
