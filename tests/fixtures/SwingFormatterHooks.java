import java.text.*;
import java.util.Locale;
import javax.swing.*;
import javax.swing.text.*;

public class SwingFormatterHooks {
    static class Editor extends DefaultFormatter {
        Object filter() { return getDocumentFilter(); }
        Object nav() { return getNavigationFilter(); }
        Object field() { return getFormattedTextField(); }
    }
    static class Custom extends JFormattedTextField.AbstractFormatter {
        DocumentFilter filter = new DocumentFilter();
        NavigationFilter nav = new NavigationFilter();
        protected DocumentFilter getDocumentFilter() { return filter; }
        protected NavigationFilter getNavigationFilter() { return nav; }
        protected Action[] getActions() {
            return new Action[] {new AbstractAction("custom-command") {
                public void actionPerformed(java.awt.event.ActionEvent e) {}
            }};
        }
        public String valueToString(Object value) { return String.valueOf(value); }
        public Object stringToValue(String s) { return s; }
    }
    public static void main(String[] args) throws Exception {
        Editor editor = new Editor();
        JFormattedTextField f = new JFormattedTextField(editor);
        AbstractDocument document = (AbstractDocument)f.getDocument();
        System.out.println((editor.field() == f) + "/" + (editor.filter() == document.getDocumentFilter())
                + "/" + (editor.nav() == f.getNavigationFilter()));
        Editor clone = (Editor)editor.clone();
        System.out.println((clone.field() == null) + "/" + (clone.filter() != editor.filter()) + "/" +
                (clone.nav() != editor.nav()));
        Custom custom = new Custom();
        f.setFormatterFactory(new DefaultFormatterFactory(custom));
        System.out.println((custom.filter == document.getDocumentFilter()) + "/" + (custom.nav == f.getNavigationFilter())
                + "/" + (f.getActionMap().get("custom-command") != null));
        custom.uninstall();
        System.out.println((document.getDocumentFilter() == null) + "/" + (f.getNavigationFilter() == null) +
                "/" + (f.getActionMap().get("custom-command") == null));
        InternationalFormatter numbers = new InternationalFormatter(NumberFormat.getNumberInstance(Locale.US));
        JFormattedTextField number = new JFormattedTextField(numbers);
        number.setValue(123);
        Format.Field[] fields = numbers.getFields(1);
        System.out.println(fields.length + "/" + (fields[0] == NumberFormat.Field.INTEGER) + "/" + numbers.getFields(-1).length);
    }
}
