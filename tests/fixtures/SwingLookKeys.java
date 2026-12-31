import javax.swing.*;
import javax.swing.plaf.UIResource;
import javax.swing.text.JTextComponent;

public class SwingLookKeys {
    public static void main(String[] args) {
        KeyStroke a = KeyStroke.getKeyStroke("ctrl A");
        KeyStroke b = KeyStroke.getKeyStroke("shift B");
        Object[] keys = {"ctrl A", "alpha", b, "beta"};
        JTextComponent.KeyBinding[] bindings = LookAndFeel.makeKeyBindings(keys);
        System.out.println(bindings.length + "/" + a.equals(bindings[0].key) + "/" + bindings[0].actionName);
        System.out.println(b.equals(bindings[1].key) + "/" + bindings[1].actionName);
        System.out.println(LookAndFeel.makeKeyBindings(new Object[]{a, "ok", b}).length);
        for (Object[] pair : new Object[][]{{a, 42}, {42, "bad"}}) {
            try {
                LookAndFeel.makeKeyBindings(pair);
            } catch (ClassCastException expected) {
                System.out.println("wrong type");
            }
        }
        InputMap map = LookAndFeel.makeInputMap(keys);
        LookAndFeel.loadKeyBindings(map, new Object[]{a, "replace"});
        System.out.println((map instanceof UIResource) + "/" + map.get(a) + "/" + map.get(b));
        JPanel panel = new JPanel();
        ComponentInputMap local = LookAndFeel.makeComponentInputMap(panel, keys);
        System.out.println((local instanceof UIResource) + "/" + (local.getComponent() == panel) + "/" + local.get(a));
        Object fallback = new Object();
        System.out.println(LookAndFeel.getDesktopPropertyValue("unjw.missing", fallback) == fallback);
        for (LookAndFeel laf : new LookAndFeel[]{new javax.swing.plaf.metal.MetalLookAndFeel(),
                                                new javax.swing.plaf.nimbus.NimbusLookAndFeel()}) {
            System.out.println(laf.toString() + "/" + laf.getSupportsWindowDecorations());
        }
    }
}
