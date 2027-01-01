import java.awt.*;
import java.awt.event.*;
import javax.swing.*;
import javax.swing.border.EmptyBorder;
import javax.swing.plaf.basic.*;

public class SwingBasicSpinner {
    static class UI extends BasicSpinnerUI {
        protected Component createNextButton() {
            JButton b = new JButton("+");
            b.setPreferredSize(new Dimension(12, 9));
            installNextButtonListeners(b);
            return b;
        }
        protected Component createPreviousButton() {
            JButton b = new JButton("-");
            b.setPreferredSize(new Dimension(16, 11));
            installPreviousButtonListeners(b);
            return b;
        }
    }
    static void bounds(Component c) {
        System.out.println(c.getX() + "/" + c.getY() + "/" + c.getWidth() + "/" + c.getHeight());
    }
    public static void main(String[] args) {
        JSpinner spinner = new JSpinner(new SpinnerNumberModel(2, 0, 4, 1));
        spinner.setUI(new UI());
        spinner.setBorder(new EmptyBorder(2, 4, 6, 8));
        spinner.setSize(91, 37);
        JPanel editor = new JPanel();
        editor.setPreferredSize(new Dimension(41, 15));
        spinner.setEditor(editor);
        System.out.println(spinner.getComponentCount() + "/" + (editor.getParent() == spinner));
        Dimension size = spinner.getLayout().preferredLayoutSize(spinner);
        System.out.println(size.width + "/" + size.height);
        spinner.doLayout();
        for (int i = 0; i < spinner.getComponentCount(); ++i) bounds(spinner.getComponent(i));
        spinner.setComponentOrientation(ComponentOrientation.RIGHT_TO_LEFT);
        spinner.doLayout();
        bounds(editor);
        JButton up = (JButton)spinner.getComponent(0);
        up.doClick(0);
        System.out.println(spinner.getValue());
        Action action = spinner.getActionMap().get("decrement");
        action.actionPerformed(new ActionEvent(spinner, ActionEvent.ACTION_PERFORMED, "step"));
        System.out.println(spinner.getValue());
        spinner.setEnabled(false);
        System.out.println(up.isEnabled() + "/" + editor.isEnabled());
        spinner.setUI(null);
        System.out.println(spinner.getComponentCount() + "/" + (spinner.getLayout() == null));
    }
}
