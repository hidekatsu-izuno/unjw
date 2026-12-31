import java.awt.Canvas;
import java.awt.event.InputEvent;
import java.awt.event.KeyEvent;
import javax.swing.KeyStroke;

public class SwingKeyStroke {
    @SuppressWarnings("deprecation")
    public static void main(String[] args) {
        KeyStroke ctrl = KeyStroke.getKeyStroke(KeyEvent.VK_C, InputEvent.CTRL_DOWN_MASK);
        System.out.println(ctrl == KeyStroke.getKeyStroke("ctrl pressed C"));
        System.out.println(ctrl == KeyStroke.getKeyStroke(KeyEvent.VK_C, InputEvent.CTRL_MASK, false));
        KeyStroke typed = KeyStroke.getKeyStroke('q');
        System.out.println(typed == KeyStroke.getKeyStroke(Character.valueOf('q'), 0));
        System.out.println(typed == KeyStroke.getKeyStroke("typed q"));
        System.out.println(typed != KeyStroke.getKeyStroke('q', false));
        for (String s : new String[]{null, "", "bad key", "ctrl released A", "shift typed x", "F12"}) {
            KeyStroke k = KeyStroke.getKeyStroke(s);
            if (k == null) {
                System.out.println("none");
            } else {
                System.out.println(k.getKeyCode() + "/" + (int)k.getKeyChar() + "/" +
                                   k.getModifiers() + "/" + k.isOnKeyRelease());
            }
        }
        KeyEvent event = new KeyEvent(new Canvas(), KeyEvent.KEY_RELEASED, 9L,
                InputEvent.CTRL_DOWN_MASK, KeyEvent.VK_C, 'c');
        System.out.println(KeyStroke.getKeyStrokeForEvent(event) == KeyStroke.getKeyStroke("ctrl released C"));
    }
}
