import javax.swing.*;
import javax.swing.text.*;
import javax.accessibility.*;

public class SwingAccessibleText {
    static void read(JTextComponent text) {
        AccessibleContext ac = text.getAccessibleContext();
        AccessibleText a = ac.getAccessibleText();
        System.out.println((ac == text.getAccessibleContext()) + "/" + (ac.getAccessibleRole()==AccessibleRole.TEXT)
            + "/" + (ac.getAccessibleRole()==AccessibleRole.PASSWORD_TEXT));
        AccessibleStateSet states = ac.getAccessibleStateSet();
        System.out.println(states.contains(AccessibleState.EDITABLE) + "/"
            + states.contains(AccessibleState.SINGLE_LINE) + "/" + states.contains(AccessibleState.MULTI_LINE));
        System.out.println(a.getCharCount()+"/"+a.getAtIndex(1,1)+"/"+a.getAfterIndex(1,1)+"/"+a.getBeforeIndex(1,1));
        System.out.println(a.getAtIndex(2,1)+"/"+a.getAtIndex(1,-1));
        AccessibleExtendedText ex = (AccessibleExtendedText)a;
        AccessibleTextSequence seq = ex.getTextSequenceAt(1,1);
        System.out.println(seq.startIndex+"/"+seq.endIndex+"/"+seq.text);
        System.out.println(ex.getTextRange(4,1)+"/"+ex.getTextRange(3,3));
    }
    public static void main(String[] args) {
        JTextArea area = new JTextArea("one two");
        read(area);
        AccessibleEditableText a = area.getAccessibleContext().getAccessibleEditableText();
        a.selectText(1,4);
        System.out.println(a.getSelectionStart()+"/"+a.getSelectionEnd()+"/"+a.getSelectedText()+"/"+a.getCaretPosition());
        a.replaceText(0,3,"three");
        a.insertTextAtIndex(5,"!");
        a.delete(2,0);
        System.out.println(area.getText());
        a.setTextContents("reset");
        area.setEditable(false);
        a.delete(0,1);
        System.out.println(area.getText());
        read(new JTextField("one two"));
        JPasswordField password = new JPasswordField("one two");
        password.setEchoChar('#');
        read(password);
    }
}
