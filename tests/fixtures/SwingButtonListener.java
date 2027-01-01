import java.awt.event.*;
import javax.swing.*;
import javax.swing.plaf.basic.*;

public class SwingButtonListener implements ActionListener {
    int clicks;
    public void actionPerformed(ActionEvent e) { clicks++; }
    static MouseEvent event(JButton b, int id, long time, int button) {
        return new MouseEvent(b, id, time, 0, 5, 6, 1, false, button);
    }
    void report(JButton b) {
        ButtonModel m = b.getModel();
        System.out.println(m.isArmed() + "/" + m.isPressed() + "/" + m.isRollover() + "/" + clicks);
    }
    void run() {
        JButton b = new JButton("button");
        b.setSize(100,30);
        b.setRequestFocusEnabled(false);
        b.setRolloverEnabled(true);
        b.setMultiClickThreshhold(100);
        b.addActionListener(this);
        BasicButtonListener listener = new BasicButtonListener(b);
        listener.mousePressed(event(b, MouseEvent.MOUSE_PRESSED, 1000, 1));
        report(b);
        listener.mouseExited(event(b, MouseEvent.MOUSE_EXITED, 1010, 0));
        report(b);
        listener.mouseEntered(event(b, MouseEvent.MOUSE_ENTERED, 1020, 0));
        report(b);
        listener.mouseReleased(event(b, MouseEvent.MOUSE_RELEASED, 1030, 1));
        report(b);
        listener.mousePressed(event(b, MouseEvent.MOUSE_PRESSED, 1050, 1));
        listener.mouseReleased(event(b, MouseEvent.MOUSE_RELEASED, 1060, 1));
        report(b);
        listener.mousePressed(event(b, MouseEvent.MOUSE_PRESSED, 1200, 1));
        listener.focusLost(new FocusEvent(b, FocusEvent.FOCUS_LOST));
        report(b);
        for (String key : new String[]{"pressed","released"}) {
            b.getActionMap().get(key).actionPerformed(new ActionEvent(b, ActionEvent.ACTION_PERFORMED, key));
            report(b);
        }
        b.setMnemonic(KeyEvent.VK_B);
        InputMap mnemonics = b.getInputMap(JComponent.WHEN_IN_FOCUSED_WINDOW);
        System.out.println(mnemonics.get(KeyStroke.getKeyStroke(KeyEvent.VK_B, 0, true)));
    }
    public static void main(String[] args) { new SwingButtonListener().run(); }
}
