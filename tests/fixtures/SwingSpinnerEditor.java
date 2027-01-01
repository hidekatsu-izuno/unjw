import java.awt.*;
import javax.swing.*;
import javax.swing.border.EmptyBorder;

public class SwingSpinnerEditor {
    public static void main(String[] args) throws Exception {
        JSpinner spinner = new JSpinner();
        spinner.setToolTipText("value");
        JSpinner.NumberEditor editor = new JSpinner.NumberEditor(spinner);
        spinner.setEditor(editor);
        JFormattedTextField field = editor.getTextField();
        System.out.println((editor.getLayout() == editor) + "/" + field.getToolTipText());
        Action increment = field.getActionMap().get("increment");
        System.out.println((increment == field.getActionMap().get("decrement")) + "/" + increment.isEnabled());
        editor.setBorder(new EmptyBorder(2, 3, 4, 5));
        field.setPreferredSize(new Dimension(43, 21));
        field.setMinimumSize(new Dimension(18, 10));
        Dimension size = editor.preferredLayoutSize(editor);
        Dimension minimum = editor.minimumLayoutSize(editor);
        System.out.println(size.width + "/" + size.height + "/" + minimum.width + "/" + minimum.height);
        editor.setSize(80, 31);
        editor.doLayout();
        System.out.println(field.getX() + "/" + field.getY() + "/" + field.getWidth() + "/" + field.getHeight());
        int base = field.getBaseline(72, 25);
        System.out.println((editor.getBaseline(80, 31) == (base < 0 ? -1 : base + 2)) + "/" +
                (editor.getBaselineResizeBehavior() == field.getBaselineResizeBehavior()));
        editor.setComponentOrientation(ComponentOrientation.RIGHT_TO_LEFT);
        System.out.println(field.getHorizontalAlignment());
        editor.setComponentOrientation(ComponentOrientation.LEFT_TO_RIGHT);
        System.out.println(field.getHorizontalAlignment());
        field.setValue(23);
        System.out.println(spinner.getValue());
        field.setText("42");
        editor.commitEdit();
        System.out.println(spinner.getValue());
        JSpinner list = new JSpinner(new SpinnerListModel(new String[] {"left", "right"}));
        JFormattedTextField item = ((JSpinner.DefaultEditor)list.getEditor()).getTextField();
        item.setValue("other");
        System.out.println(item.getValue() + "/" + list.getValue());
    }
}
