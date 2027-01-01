import java.awt.Color;
import java.awt.event.ActionEvent;
import javax.swing.*;
import javax.swing.text.*;

public class SwingStyledActions extends StyledEditorKit.StyledTextAction {
    SwingStyledActions() { super("custom"); }
    public void actionPerformed(ActionEvent e) {
        JEditorPane pane = getEditor(e);
        if (pane == null) { System.out.println("not editor"); return; }
        try { getStyledDocument(pane); } catch (IllegalArgumentException ex) {
            System.out.println(ex.getMessage());
        }
        try { getStyledEditorKit(pane); } catch (IllegalArgumentException ex) {
            System.out.println(ex.getMessage());
        }
    }
    static void run(Action action, JTextComponent source, String cmd) {
        action.actionPerformed(new ActionEvent(source, ActionEvent.ACTION_PERFORMED, cmd));
    }
    static Action find(Action[] list, String name) {
        for (Action a : list) if (name.equals(a.getValue(Action.NAME))) return a;
        throw new AssertionError(name);
    }
    public static void main(String[] args) throws Exception {
        StyledEditorKit kit = new StyledEditorKit();
        Action[] actions = kit.getActions();
        Action bold = find(actions, "font-bold");
        System.out.println(actions.length + "/" + (bold == find(kit.getActions(),"font-bold"))
            + "/" + (find(actions,"insert-break") instanceof StyledEditorKit.StyledTextAction));
        JTextPane pane = new JTextPane();
        pane.setText("test");
        System.out.println(pane.getActions().length);
        pane.select(1,3);
        run(bold,pane,null);
        StyledDocument doc = pane.getStyledDocument();
        System.out.println(StyleConstants.isBold(doc.getCharacterElement(1).getAttributes())
            + "/" + StyleConstants.isBold(pane.getInputAttributes()));
        run(bold,pane,null);
        System.out.println(StyleConstants.isBold(pane.getInputAttributes()));
        run(new StyledEditorKit.ItalicAction(),pane,null);
        run(new StyledEditorKit.UnderlineAction(),pane,null);
        run(new StyledEditorKit.FontFamilyAction("family","Serif"),pane,"Mono");
        run(new StyledEditorKit.FontSizeAction("size",12),pane,"21");
        run(new StyledEditorKit.ForegroundAction("fg",Color.RED),pane,"#123456");
        AttributeSet attrs = pane.getInputAttributes();
        System.out.println(StyleConstants.getFontFamily(attrs) + "/" + StyleConstants.getFontSize(attrs)
            + "/" + StyleConstants.getForeground(attrs).getRGB() + "/" + StyleConstants.isItalic(attrs)
            + "/" + StyleConstants.isUnderline(attrs));
        run(new StyledEditorKit.AlignmentAction("align",StyleConstants.ALIGN_CENTER),pane,"bad");
        System.out.println(StyleConstants.getAlignment(pane.getParagraphAttributes()));
        run(new SwingStyledActions(),new JTextField(),"");
        run(new SwingStyledActions(),new JEditorPane(),"");
    }
}
