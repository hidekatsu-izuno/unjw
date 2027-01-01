import java.awt.event.*;
import java.awt.font.TextHitInfo;
import java.awt.im.*;
import java.text.*;
import javax.swing.*;
public class SwingTextIme extends JTextArea {
    static String string(AttributedCharacterIterator it) {
        if(it==null) return "-";
        StringBuilder s=new StringBuilder();
        for(char c=it.first();c!=CharacterIterator.DONE;c=it.next()) s.append(c);
        return s.toString();
    }
    void type(String text, int count) {
        InputMethodEvent e = new InputMethodEvent(this,InputMethodEvent.INPUT_METHOD_TEXT_CHANGED,
            new AttributedString(text).getIterator(),count,TextHitInfo.leading(0),null);
        processInputMethodEvent(e);
        System.out.println(e.isConsumed()+"/"+getText());
    }
    void check() {
        setSize(240, 80);
        setText("ab");
        InputMethodRequests req=getInputMethodRequests();
        System.out.println(req==getInputMethodRequests());
        select(1,2);
        System.out.println(string(req.getSelectedText(null)));
        setCaretPosition(1);
        type("Xかな",1);
        System.out.println(req.getInsertPositionOffset()+"/"+req.getCommittedTextLength());
        System.out.println(string(req.getCommittedText(0,req.getCommittedTextLength(),null)));
        type("仮名",2);
        System.out.println(string(req.cancelLatestCommittedText(null))+"/"+getText());
        System.out.println(string(req.cancelLatestCommittedText(null)));
        setEditable(false);
        type("!",1);
    }
    public static void main(String[] a) {
        SwingUtilities.invokeLater(()->new SwingTextIme().check());
    }
}
