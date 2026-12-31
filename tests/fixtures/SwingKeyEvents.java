import java.awt.event.*;
import javax.swing.*;

public class SwingKeyEvents {
    static class View extends JComponent {
        protected void processComponentKeyEvent(KeyEvent e) {
            System.out.println("component " + e.getID());
            if (e.getKeyCode() == KeyEvent.VK_B && e.getID() == KeyEvent.KEY_PRESSED) e.consume();
        }
        void send(int id, int code) {
            KeyEvent event = new KeyEvent(this, id, 42, 0, code, 'a');
            processKeyEvent(event);
            System.out.println(event.isConsumed());
        }
    }
    public static void main(String[] args) {
        View v = new View();
        v.addKeyListener(new KeyAdapter() {
            public void keyPressed(KeyEvent e) {
                System.out.println("listener " + e.getKeyCode());
                if (e.getKeyCode() == KeyEvent.VK_C) e.consume();
            }
        });
        for (String stroke : new String[]{"A", "released A", "B", "released B", "C", "released C", "typed a"}) {
            v.registerKeyboardAction(e -> System.out.println(e.getActionCommand()), stroke,
                                     KeyStroke.getKeyStroke(stroke), JComponent.WHEN_FOCUSED);
        }
        v.send(402, 65);
        v.send(401, 65);
        v.send(401, 65);
        v.send(402, 65);
        v.send(402, 65);
        v.send(401, 66);
        v.send(402, 66);
        v.send(401, 67);
        v.send(402, 67);
        v.send(400, 0);
    }
}
