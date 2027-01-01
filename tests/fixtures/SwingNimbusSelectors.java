import javax.swing.*;
import javax.swing.plaf.nimbus.*;
import javax.swing.plaf.synth.*;

public class SwingNimbusSelectors {
    static void inspect(JButton b) {
        UIDefaults overrides = new UIDefaults();
        overrides.put("Button.tag", "standalone");
        overrides.put("\"save:copy\".tag", "named");
        overrides.put("Panel:\"save:copy\".tag", "inside");
        overrides.put("\"outer\":Panel:\"save:copy\".tag", "nested");
        b.putClientProperty("Nimbus.Overrides", overrides);
        NimbusStyle style = NimbusLookAndFeel.getStyle(b, Region.BUTTON);
        SynthContext context = new SynthContext(b, Region.BUTTON, style, SynthConstants.ENABLED);
        System.out.println(style.get(context,"tag"));
    }
    public static void main(String[] args) throws Exception {
        NimbusLookAndFeel look = new NimbusLookAndFeel();
        look.register(Region.BUTTON, "\"save:copy\"");
        look.register(Region.BUTTON, "Panel:\"save:copy\"");
        look.register(Region.BUTTON, "\"outer\":Panel:\"save:copy\"");
        UIManager.setLookAndFeel(look);
        // Naming a button immediately installs its registered Synth style.
        // Give each prefix a base table before testing the per-component overrides.
        UIManager.put("\"save:copy\".tag", "default");
        UIManager.put("Panel:\"save:copy\".tag", "default");
        UIManager.put("\"outer\":Panel:\"save:copy\".tag", "default");
        inspect(new JButton());
        JPanel parent = null;
        for (int i=0;i<3;i++) {
            JButton b = new JButton();
            b.setName("save:copy");
            if (parent != null) parent.add(b);
            inspect(b);
            JPanel p = new JPanel();
            if (parent != null) {
                parent.setName("outer");
                parent.add(p);
            }
            parent = p;
        }
    }
}
