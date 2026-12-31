import javax.swing.*;
import javax.swing.event.*;

public class SwingSpinnerWidget {
    public static void main(String[] args) throws Exception {
        JSpinner s = new JSpinner();
        JSpinner.NumberEditor first = (JSpinner.NumberEditor)s.getEditor();
        SpinnerNumberModel numbers = first.getModel();
        System.out.println(s.getUIClassID() + "/" + (s.getUI() != null) + "/" + s.isOpaque());
        System.out.println((first.getSpinner() == s) + "/" + (s.getModel() == numbers));
        System.out.println(s.getPreviousValue() + "/" + s.getValue() + "/" + s.getNextValue());
        ChangeListener listener = e -> System.out.println("change/" + (e.getSource() == s) + "/" + s.getValue());
        s.addChangeListener(listener);
        s.setValue(12);
        s.setValue(12);
        System.out.println(first.getTextField().getText() + "/" + first.getTextField().isEditable());
        SpinnerListModel names = new SpinnerListModel(new String[]{"one", "two", "three"});
        s.setModel(names);
        JSpinner.ListEditor second = (JSpinner.ListEditor)s.getEditor();
        System.out.println((first.getSpinner() == null) + "/" + (second.getModel() == names));
        System.out.println(s.getChangeListeners().length + "/" + numbers.getChangeListeners().length);
        numbers.setValue(7);
        second.getTextField().setText("two");
        s.commitEdit();
        System.out.println(s.getValue() + "/" + s.getNextValue());
        s.removeChangeListener(listener);
        names.setValue("three");
        System.out.println(second.getTextField().getText());
        JPanel custom = new JPanel();
        s.setEditor(custom);
        s.setModel(numbers);
        s.commitEdit();
        System.out.println((s.getEditor() == custom) + "/" + s.getValue());
        try { s.setModel(null); } catch (IllegalArgumentException e) { System.out.println(e.getMessage()); }
        try { s.setEditor(null); } catch (IllegalArgumentException e) { System.out.println(e.getMessage()); }
        try { new JSpinner(null); } catch (NullPointerException e) { System.out.println(e.getMessage()); }
    }
}
