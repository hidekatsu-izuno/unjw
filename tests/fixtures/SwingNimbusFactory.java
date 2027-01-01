import java.beans.PropertyChangeEvent;
import javax.swing.*;
import javax.swing.plaf.nimbus.*;
import javax.swing.plaf.synth.*;

public class SwingNimbusFactory extends NimbusLookAndFeel {
    static NimbusStyle style(JButton button) {
        return NimbusLookAndFeel.getStyle(button, Region.BUTTON);
    }
    public static void main(String[] args) throws Exception {
        SwingNimbusFactory look = new SwingNimbusFactory();
        look.register(Region.BUTTON, "\"save\"");
        look.register(Region.BUTTON, "\"cancel\"");
        UIManager.setLookAndFeel(look);
        // Naming a button immediately installs its registered Synth style.
        // Give each prefix a base table before testing the per-component overrides.
        UIManager.put("\"save\".notice", "default");
        UIManager.put("\"cancel\".notice", "default");
        JButton a = new JButton();
        JButton b = new JButton();
        NimbusStyle shared = style(a);
        System.out.println(shared == style(b));
        a.setName("save");
        NimbusStyle named = style(a);
        System.out.println((shared != named) + "/" + (named == style(a)));
        b.setName("cancel");
        System.out.println(named != style(b));
        b.setName("save");
        System.out.println(named == style(b));
        UIDefaults table = new UIDefaults();
        table.put("\"save\".notice", "local");
        a.putClientProperty("Nimbus.Overrides", table);
        b.putClientProperty("Nimbus.Overrides", table);
        NimbusStyle local = style(a);
        System.out.println((local != named) + "/" + (local == style(a)) + "/" + (local != style(b)));
        SynthContext ctx = new SynthContext(a, Region.BUTTON, local, SynthConstants.ENABLED);
        System.out.println(local.get(ctx, "notice"));
        look.shouldUpdateStyleOnEvent(new PropertyChangeEvent(a, "name", null, "save"));
        System.out.println(local != style(a));
        try { look.register(Region.BUTTON, null); }
        catch (IllegalArgumentException expected) { System.out.println(expected.getMessage()); }
        try { style(null); }
        catch (IllegalArgumentException expected) { System.out.println(expected.getMessage()); }
    }
}
