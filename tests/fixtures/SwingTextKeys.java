import java.awt.event.ActionEvent;
import java.util.Arrays;
import javax.swing.*;
import javax.swing.text.*;

public class SwingTextKeys {
    static class Command extends AbstractAction {
        Command(String name) { super(name); }
        public void actionPerformed(ActionEvent e) { }
    }
    public static void main(String[] args) {
        Keymap defaults = JTextComponent.getKeymap(JTextComponent.DEFAULT_KEYMAP);
        System.out.println(defaults.getName() + "/" + defaults.getDefaultAction().getValue(Action.NAME));
        Keymap parent = JTextComponent.addKeymap("shared", defaults);
        Keymap map = JTextComponent.addKeymap(null, parent);
        KeyStroke first = KeyStroke.getKeyStroke('x');
        KeyStroke second = KeyStroke.getKeyStroke('y');
        Action one = new Command("a");
        Action two = new Command("b");
        parent.addActionForKeyStroke(first, one);
        System.out.println((map.getAction(first) == one) + "/" + map.isLocallyDefined(first));
        JTextComponent.loadKeymap(map, new JTextComponent.KeyBinding[] {
            new JTextComponent.KeyBinding(first, "b"),
            new JTextComponent.KeyBinding(second, "a")
        }, new Action[]{one, two});
        System.out.println((map.getAction(first) == two) + "/" + map.getBoundKeyStrokes().length
            + "/" + map.getBoundActions().length + "/" + Arrays.toString(map.getKeyStrokesForAction(one)));
        JTextArea area = new JTextArea();
        area.setKeymap(map);
        System.out.println((area.getKeymap() == map) + "/" + (area.getInputMap().get(first) == two)
            + "/" + (area.getActionMap().get(two) == two));
        Action fallback = new Command("fallback");
        map.setDefaultAction(fallback);
        Object key = area.getInputMap().get(KeyStroke.getKeyStroke('z'));
        System.out.println(area.getActionMap().get(key) == fallback);
        map.removeKeyStrokeBinding(first);
        System.out.println(area.getInputMap().get(first) == one);
        area.setKeymap(null);
        System.out.println(area.getKeymap() == null);
        map.removeBindings();
        System.out.println(map.getBoundActions().length + "/" + (JTextComponent.removeKeymap("shared") == parent)
            + "/" + JTextComponent.getKeymap("shared"));
    }
}
