import javax.swing.*;
import javax.swing.plaf.nimbus.*;
import javax.swing.plaf.synth.*;

public class SwingNimbusStates {
    static final class Busy extends State<JButton> {
        Busy() { super("Busy"); }
        protected boolean isInState(JButton button) {
            return Boolean.TRUE.equals(button.getClientProperty("demo.busy"));
        }
    }
    static void inspect(JButton button, int mask) {
        NimbusStyle style = NimbusLookAndFeel.getStyle(button, Region.BUTTON);
        SynthContext context = new SynthContext(button, Region.BUTTON, style, mask);
        System.out.println(style.get(context, "Button.notice") + "/" +
                style.get(context, "shortcut"));
    }
    public static void main(String[] args) throws Exception {
        UIManager.setLookAndFeel(new NimbusLookAndFeel());
        JButton button = new JButton("save");
        UIDefaults keys = new UIDefaults();
        keys.put("Button.States", "Enabled,Disabled,Focused,Busy");
        keys.put("Button.Busy", new Busy());
        keys.put("Button.notice", "ordinary");
        keys.put("Button[Disabled].notice", "off");
        keys.put("Button[Enabled].notice", "ready");
        keys.put("Button[Enabled+Focused].notice", "current");
        keys.put("Button[Busy+Focused+Enabled].notice", "saving");
        keys.put("Button.shortcut", "none");
        keys.put("Button[Busy].shortcut", "cancel");
        button.putClientProperty("Nimbus.Overrides", keys);
        button.putClientProperty("Nimbus.Overrides.InheritDefaults", false);
        int focused = SynthConstants.ENABLED | SynthConstants.FOCUSED;
        inspect(button, SynthConstants.ENABLED);
        inspect(button, focused);
        button.putClientProperty("demo.busy", Boolean.TRUE);
        inspect(button, SynthConstants.ENABLED);
        inspect(button, focused);
        button.putClientProperty("Nimbus.State", "Disabled");
        inspect(button, focused);
        button.putClientProperty("Nimbus.State", "Enabled+Busy+Focused");
        inspect(button, SynthConstants.DISABLED);
    }
}
