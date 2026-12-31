import javax.swing.*;
import javax.swing.text.*;
import java.text.ParseException;

public class SwingMask {
    public static void main(String[] args) throws Exception {
        MaskFormatter f = new MaskFormatter();
        System.out.println(f.getMask() + "/" + f.getAllowsInvalid() + "/" + f.getOverwriteMode());
        f.setMask("UU-##'H");
        f.setValueContainsLiteralCharacters(false);
        f.setPlaceholderCharacter('_');
        System.out.println(f.valueToString("ab1"));
        System.out.println(f.stringToValue("ab-12H"));
        f.setPlaceholder("..89");
        System.out.println(f.valueToString("cd"));
        f.setValidCharacters("ACD12345");
        f.setInvalidCharacters("D");
        for (String text : new String[]{"ac-34H", "AD-34H", "AA-82H", "short"}) {
            try { System.out.println(f.stringToValue(text)); }
            catch (ParseException ex) { System.out.println(ex.getMessage() + "/" + ex.getErrorOffset()); }
        }
        MaskFormatter hex = new MaskFormatter("HH:HH");
        System.out.println(hex.valueToString("ab:01"));
        try { hex.valueToString("x0:12"); }
        catch (ParseException ex) { System.out.println(ex.getMessage() + "/" + ex.getErrorOffset()); }
        JFormattedTextField field = new JFormattedTextField(hex);
        field.setValue("fa:20");
        System.out.println(field.getText());
        field.setText("12:34");
        field.commitEdit();
        System.out.println(field.getValue());
    }
}
