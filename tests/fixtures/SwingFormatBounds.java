import java.text.*;
import java.util.*;
import javax.swing.*;
import javax.swing.text.*;

public class SwingFormatBounds {
    public static void main(String[] args) throws Exception {
        DecimalFormat decimal = new DecimalFormat("0000");
        NumberFormatter format = new NumberFormatter(decimal);
        System.out.println((format.getFormat() == decimal) + "/" + format.getOverwriteMode());
        format.setMinimum(Integer.valueOf(-50));
        format.setMaximum(Integer.valueOf(200));
        System.out.println(format.getValueClass() == Integer.class);
        JFormattedTextField field = new JFormattedTextField(format);
        field.setValue(78);
        System.out.println(field.getText());
        field.setText("0105");
        field.commitEdit();
        System.out.println((field.getValue() instanceof Integer) + "/" + field.getValue());
        for (String s : new String[]{"201", "-51", "bad"}) {
            field.setText(s);
            try { field.commitEdit(); }
            catch (ParseException e) { System.out.println("rejected/" + e.getErrorOffset() + "/" + field.getValue()); }
        }
        format.setMinimum(null);
        format.setMaximum(null);
        format.setValueClass(Byte.class);
        System.out.println(format.stringToValue("130"));
        format.setValueClass(Float.class);
        System.out.println(format.stringToValue("54") instanceof Float);
        JFormattedTextField automatic = new JFormattedTextField(Integer.valueOf(45));
        automatic.setText("31");
        automatic.commitEdit();
        System.out.println((automatic.getFormatter() instanceof NumberFormatter) + "/" + (automatic.getValue() instanceof Integer) + "/" + automatic.getValue());
        JFormattedTextField byPattern = new JFormattedTextField(decimal);
        byPattern.setValue(77);
        System.out.println(byPattern.getText());
        SimpleDateFormat pattern = new SimpleDateFormat("yyyy-MM-dd", Locale.US);
        DateFormatter date = new DateFormatter(pattern);
        Date value = (Date)date.stringToValue("2020-02-29");
        System.out.println(date.valueToString(value));
        JSpinner number = new JSpinner(new SpinnerNumberModel(12, 0, 100, 1));
        JSpinner.NumberEditor editor = new JSpinner.NumberEditor(number, "000");
        number.setEditor(editor);
        System.out.println(editor.getTextField().getText());
        number.setValue(54);
        editor.getTextField().setText("081");
        number.commitEdit();
        System.out.println((number.getValue() instanceof Integer) + "/" + number.getValue());
        ((SpinnerNumberModel)number.getModel()).setMaximum(90);
        editor.getTextField().setText("095");
        try { number.commitEdit(); }
        catch (ParseException e) { System.out.println(e.getMessage() + "/" + number.getValue()); }
        JSpinner dates = new JSpinner(new SpinnerDateModel());
        JSpinner.DateEditor datesEditor = new JSpinner.DateEditor(dates, "yyyy-MM-dd");
        dates.setEditor(datesEditor);
        dates.setValue(value);
        System.out.println(datesEditor.getTextField().getText());
        datesEditor.getTextField().setText("2010-01-03");
        dates.commitEdit();
        System.out.println(datesEditor.getFormat().format(dates.getValue()));
    }
}
