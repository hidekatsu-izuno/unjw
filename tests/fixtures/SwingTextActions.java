import java.awt.event.ActionEvent;
import javax.swing.*;
import javax.swing.text.*;

public class SwingTextActions extends TextAction {
    public SwingTextActions(String name) { super(name); }
    public void actionPerformed(ActionEvent e) {
        System.out.println(getTextComponent(e) == e.getSource());
    }
    static void run(Action[] list, JTextArea text, String name, String command) {
        for (Action a : list) {
            if (name.equals(a.getValue(Action.NAME))) {
                a.actionPerformed(new ActionEvent(text, 1001, command));
                return;
            }
        }
        throw new AssertionError(name);
    }
    public static void main(String[] args) {
        Action[] list = new DefaultEditorKit().getActions();
        Action[] other = new DefaultEditorKit().getActions();
        System.out.println(list.length + "/" + (list == other) + "/" + (list[0] == other[0]));
        for (Action a : list) System.out.print(a.getValue(Action.NAME) + " ");
        System.out.println();
        JTextArea text = new JTextArea("a\ud83d\ude00b");
        System.out.println(text.getActions().length);
        System.out.println(new JTextField().getActions().length);
        text.setCaretPosition(3);
        run(list,text,DefaultEditorKit.deletePrevCharAction,"");
        System.out.println(text.getText());
        run(list,text,DefaultEditorKit.selectAllAction,"");
        run(list,text,DefaultEditorKit.insertContentAction,"one two");
        run(list,text,DefaultEditorKit.endAction,"");
        run(list,text,DefaultEditorKit.insertBreakAction,"");
        run(list,text,DefaultEditorKit.endAction,"");
        run(list,text,DefaultEditorKit.insertTabAction,"");
        System.out.println(text.getText().replace('\n','|').replace('\t','+'));
        run(list,text,DefaultEditorKit.beginAction,"");
        run(list,text,DefaultEditorKit.selectionEndParagraphAction,"");
        System.out.println(text.getSelectedText());
        run(list,text,DefaultEditorKit.readOnlyAction,"");
        run(list,text,DefaultEditorKit.defaultKeyTypedAction,"x");
        System.out.println(text.isEditable() + "/" + text.getSelectedText());
        run(list,text,DefaultEditorKit.writableAction,"");
        run(list,text,DefaultEditorKit.defaultKeyTypedAction,"x");
        System.out.println(text.isEditable() + "/" + text.getText());
        Action replacement = new SwingTextActions("copy-to-clipboard");
        Action[] merged = augmentList(new Action[]{new DefaultEditorKit.CopyAction()},
                                      new Action[]{replacement});
        System.out.println(merged.length + "/" + (merged[0] == replacement));
        replacement.actionPerformed(new ActionEvent(text,1001,""));
    }
}
