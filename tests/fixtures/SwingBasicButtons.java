import java.awt.*;
import java.awt.event.*;
import javax.swing.*;
import javax.swing.plaf.basic.*;

public class SwingBasicButtons extends BasicButtonUI {
    int listeners;
    protected BasicButtonListener createButtonListener(AbstractButton b) {
        listeners++;
        return super.createButtonListener(b);
    }
    void run() {
        JButton b = new JButton("go");
        b.setUI(this);
        defaultTextShiftOffset = 3;
        setTextShiftOffset();
        System.out.println(getPropertyPrefix() + listeners + "/" + getDefaultTextIconGap(b) + "/" + getTextShiftOffset());
        clearTextShiftOffset();
        System.out.println(getTextShiftOffset() + "/" + (createUI(b) == createUI(b)));
        System.out.println((BasicToggleButtonUI.createUI(b) == BasicToggleButtonUI.createUI(b)) + "/" +
                (BasicRadioButtonUI.createUI(b) == BasicRadioButtonUI.createUI(b)) + "/" +
                (BasicCheckBoxUI.createUI(b) == BasicCheckBoxUI.createUI(b)));
        System.out.println(new BasicCheckBoxUI().getPropertyPrefix());
        b.setVerticalAlignment(SwingConstants.BOTTOM);
        System.out.println(getBaselineResizeBehavior(b));
        b.setText(null);
        b.setFont(new Font("Dialog", Font.PLAIN, 12));
        b.setBorder(null);
        b.setIcon(new Icon() {
            public int getIconWidth() { return 13; }
            public int getIconHeight() { return 9; }
            public void paintIcon(Component c, Graphics g, int x, int y) {}
        });
        Dimension size = getPreferredSize(b);
        System.out.println(size.width + "/" + size.height + "/" + getBaseline(b,100,24));
        int count = 0;
        for (MouseMotionListener listener : b.getMouseMotionListeners()) {
            if (listener instanceof BasicButtonListener) count++;
        }
        System.out.println(count + "/" + b.getInputMap().get(KeyStroke.getKeyStroke("SPACE")));
        b.setUI(null);
        System.out.println(b.getMouseMotionListeners().length + "/" + (b.getActionMap().get("pressed") == null));
    }
    public static void main(String[] args) { new SwingBasicButtons().run(); }
}
