import javax.swing.*;
import javax.swing.text.*;
import java.text.ParseException;

public class SwingFormatted {
    static class Brackets extends JFormattedTextField.AbstractFormatter {
        final String prefix;
        Brackets(String prefix) { this.prefix = prefix; }
        public String valueToString(Object value) {
            return prefix + (value == null ? "-" : value.toString());
        }
        public Object stringToValue(String text) throws ParseException {
            if (!text.startsWith(prefix)) throw new ParseException("prefix", 0);
            return text.substring(prefix.length());
        }
        boolean boundTo(JFormattedTextField f) { return getFormattedTextField() == f; }
    }
    static class Field extends JFormattedTextField {
        boolean focus;
        public boolean hasFocus() { return focus; }
    }
    public static void main(String[] args) throws Exception {
        Field f = new Field();
        System.out.println(f.getUIClassID() + "/" + f.getFocusLostBehavior() + "/" + f.isEditValid());
        f.setFocusLostBehavior(JFormattedTextField.PERSIST);
        try { f.setFocusLostBehavior(-1); }
        catch (IllegalArgumentException e) { System.out.println(e.getMessage()); }
        System.out.println(f.getFocusLostBehavior());
        Brackets normal = new Brackets("N:"), display = new Brackets("D:");
        Brackets edit = new Brackets("E:"), empty = new Brackets("Z:");
        DefaultFormatterFactory factory = new DefaultFormatterFactory(normal, display, edit, empty);
        System.out.println(factory.getFormatter(null) == null);
        f.setFormatterFactory(factory);
        System.out.println(f.getText() + "/" + (f.getFormatter() == empty) + "/" + empty.boundTo(f));
        f.setValue("oak");
        System.out.println(f.getText() + "/" + (f.getFormatter() == display));
        f.focus = true;
        f.setValue("pine");
        System.out.println(f.getText() + "/" + (f.getFormatter() == edit));
        f.setText("E:elm");
        f.commitEdit();
        System.out.println(f.getValue() + "/" + f.isEditValid());
        f.setText("bad");
        try { f.commitEdit(); }
        catch (ParseException e) { System.out.println(e.getMessage() + "/" + f.getValue()); }
        factory.setEditFormatter(null);
        f.setValue("maple");
        System.out.println(f.getText() + "/" + (f.getFormatter() == normal));
        f.setFormatterFactory(null);
        System.out.println((f.getFormatter() == null) + "/" + f.getText());
        JFormattedTextField another = new JFormattedTextField(display);
        another.setValue("pine");
        System.out.println(another.getText() + "/" + (another.getFormatterFactory() instanceof DefaultFormatterFactory));
        JFormattedTextField string = new JFormattedTextField("old");
        string.setText("new");
        string.commitEdit();
        System.out.println(string.getValue());
        DefaultFormatter df = new DefaultFormatter();
        System.out.println(df.getAllowsInvalid() + "/" + df.getCommitsOnValidEdit() + "/" + df.getOverwriteMode());
    }
}
