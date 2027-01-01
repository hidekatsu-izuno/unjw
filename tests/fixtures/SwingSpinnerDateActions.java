import java.awt.event.ActionEvent;
import java.util.Calendar;
import java.util.Date;
import java.util.Locale;
import java.util.TimeZone;
import javax.swing.*;
import javax.swing.plaf.basic.BasicSpinnerUI;

public class SwingSpinnerDateActions {
    public static void main(String[] args) {
        Locale.setDefault(Locale.US);
        TimeZone.setDefault(TimeZone.getTimeZone("UTC"));
        SpinnerDateModel model = new SpinnerDateModel(new Date(0), null, null, Calendar.DATE);
        JSpinner spinner = new JSpinner(model);
        spinner.setUI(new BasicSpinnerUI());
        JSpinner.DateEditor editor = new JSpinner.DateEditor(spinner, "yyyy-MM-dd HH:mm");
        spinner.setEditor(editor);
        JFormattedTextField field = editor.getTextField();
        field.select(5, 7);
        spinner.getActionMap().get("increment").actionPerformed(
                new ActionEvent(spinner, ActionEvent.ACTION_PERFORMED, "increment"));
        System.out.println(field.getText() + "/" + model.getCalendarField() + "/" + field.getSelectedText());
        field.select(14, 16);
        spinner.getActionMap().get("decrement").actionPerformed(
                new ActionEvent(spinner, ActionEvent.ACTION_PERFORMED, "decrement"));
        System.out.println(field.getText() + "/" + model.getCalendarField() + "/" + field.getSelectedText());
    }
}
