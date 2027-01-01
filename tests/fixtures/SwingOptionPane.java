import java.awt.HeadlessException;
import javax.accessibility.AccessibleRole;
import javax.swing.*;

public class SwingOptionPane {
    public static void main(String[] args) {
        JOptionPane pane = new JOptionPane();
        System.out.println(pane.getMessage() + "/" + pane.getOptionType() + "/" + pane.getMessageType()
            + "/" + pane.getUIClassID() + "/" + pane.getMaxCharactersPerLineCount());
        System.out.println((pane.getValue() == JOptionPane.UNINITIALIZED_VALUE)
            + "/" + (pane.getInputValue() == JOptionPane.UNINITIALIZED_VALUE)
            + "/" + pane.getWantsInput() + "/" + (pane.getOptions() == null));
        System.out.println(pane.getAccessibleContext().getAccessibleRole() == AccessibleRole.OPTION_PANE);
        pane.setMessageType(JOptionPane.ERROR_MESSAGE);
        System.out.println(pane.getAccessibleContext().getAccessibleRole() == AccessibleRole.ALERT);
        pane.setMessageType(JOptionPane.QUESTION_MESSAGE);
        System.out.println(pane.getAccessibleContext().getAccessibleRole() == AccessibleRole.OPTION_PANE);
        String[] options = {"first", "last"};
        pane = new JOptionPane("choice", JOptionPane.INFORMATION_MESSAGE,
            JOptionPane.YES_NO_OPTION, null, options, options[1]);
        options[0] = "changed";
        Object[] snapshot = pane.getOptions();
        snapshot[1] = null;
        System.out.println(pane.getOptions()[0] + "/" + pane.getOptions()[1]
            + "/" + (snapshot instanceof String[]) + "/" + pane.getInitialValue());
        try { pane.setMessageType(4); } catch (RuntimeException e) {
            System.out.println(pane.getMessageType() + "/" + e.getMessage());
        }
        try { pane.setOptionType(-2); } catch (RuntimeException e) {
            System.out.println(pane.getOptionType() + "/" + e.getMessage());
        }
        try { JOptionPane.showMessageDialog(null, "headless"); }
        catch (HeadlessException e) { System.out.println("headless"); }
        try { JOptionPane.getRootFrame(); }
        catch (HeadlessException e) { System.out.println("root"); }
    }
}
