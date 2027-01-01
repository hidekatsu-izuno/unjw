import javax.swing.*;
import javax.swing.event.*;
import javax.swing.text.*;

public class SwingStyleListeners extends DefaultStyledDocument implements DocumentListener {
    public SwingStyleListeners(StyleContext context) { super(context); }
    public void insertUpdate(DocumentEvent e) {}
    public void removeUpdate(DocumentEvent e) {}
    public void changedUpdate(DocumentEvent e) {
        System.out.println("change/" + e.getOffset() + "/" + e.getLength());
    }
    protected void styleChanged(Style s) {
        System.out.println("style/" + s.getName());
        super.styleChanged(s);
    }
    public static void main(String[] args) {
        SwingUtilities.invokeLater(() -> {
            StyleContext context = new StyleContext();
            SwingStyleListeners d = new SwingStyleListeners(context);
            try { d.insertString(0,"abc",null); }
            catch(BadLocationException e){ throw new AssertionError(e); }
            Style s = context.addStyle("old",null);
            d.addDocumentListener(d);
            System.out.println(context.getChangeListeners().length);
            StyleConstants.setBold(s,true);
            Style t = context.addStyle("new",s);
            StyleConstants.setItalic(t,true);
            context.removeStyle("old");
            StyleConstants.setBold(s,false);
            SwingUtilities.invokeLater(() -> {
                d.removeDocumentListener(d);
                System.out.println(context.getChangeListeners().length);
                StyleConstants.setItalic(t,false);
            });
        });
    }
}
