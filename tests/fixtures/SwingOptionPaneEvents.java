import java.beans.*;
import javax.swing.*;

public class SwingOptionPaneEvents {
    public static void main(String[] args) {
        final JOptionPane pane = new JOptionPane("before");
        final String[] values = {"x", "y"};
        pane.addPropertyChangeListener(new PropertyChangeListener() {
            public void propertyChange(PropertyChangeEvent event) {
                String key = event.getPropertyName();
                if (key.equals("selectionValues") || key.equals("options")) {
                    System.out.println(key + "/" + (event.getNewValue() == values) + "/" + pane.getWantsInput());
                } else if (key.equals("message") || key.equals("wantsInput") ||
                    key.equals("messageType") || key.equals("optionType") ||
                    key.equals("initialValue") || key.equals("initialSelectionValue") ||
                    key.equals("value") || key.equals("inputValue")) {
                    System.out.println(key + "/" + event.getOldValue() + "/" + event.getNewValue());
                }
            }
        });
        pane.setMessage("after");
        pane.setMessage("after");
        pane.setInitialValue("x");
        pane.setOptions(values);
        pane.setOptionType(JOptionPane.OK_CANCEL_OPTION);
        pane.setMessageType(JOptionPane.WARNING_MESSAGE);
        pane.setInitialSelectionValue("y");
        pane.setSelectionValues(values);
        values[0] = "modified";
        pane.getSelectionValues()[1] = "modified";
        System.out.println(pane.getSelectionValues()[0] + "/" + pane.getSelectionValues()[1]);
        pane.setInputValue("y");
        pane.setValue(null);
        pane.setSelectionValues(null);
        System.out.println(pane.getWantsInput());
        pane.setWantsInput(false);
    }
}
