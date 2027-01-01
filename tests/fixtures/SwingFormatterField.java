import java.awt.event.FocusEvent;
import javax.swing.*;
import javax.swing.text.*;

public class SwingFormatterField {
    static class Field extends JFormattedTextField {
        Field(DefaultFormatter editor) { super(editor); }
        void lost(boolean temporary) { processFocusEvent(new FocusEvent(this, FocusEvent.FOCUS_LOST, temporary)); }
    }
    public static void main(String[] args) throws Exception {
        DefaultFormatter editor = new DefaultFormatter();
        Field f = new Field(editor);
        f.setValue("old");
        int reset = 0, commit = 0;
        for (Action a : f.getActions()) {
            if ("reset-field-edit".equals(a.getValue(Action.NAME))) ++reset;
            if ("notify-field-accept".equals(a.getValue(Action.NAME))) ++commit;
        }
        System.out.println(reset + "/" + commit);
        f.setText("new");
        f.lost(true);
        System.out.println(f.getValue() + "/" + f.getText());
        f.lost(false);
        System.out.println(f.getValue() + "/" + f.getText());
        f.setFocusLostBehavior(JFormattedTextField.REVERT);
        f.setText("not saved");
        f.lost(false);
        System.out.println(f.getValue() + "/" + f.getText());
        editor.setCommitsOnValidEdit(true);
        f.setText("saved");
        System.out.println(f.getValue() + "/" + f.isEditValid());
    }
}
