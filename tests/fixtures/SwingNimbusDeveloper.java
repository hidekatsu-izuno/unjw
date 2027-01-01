import javax.swing.*;
import javax.swing.plaf.nimbus.*;
import javax.swing.plaf.synth.*;

public class SwingNimbusDeveloper {
    static void inspect(JButton button) {
        NimbusStyle style = NimbusLookAndFeel.getStyle(button, Region.BUTTON);
        for (int state : new int[] {SynthConstants.ENABLED, SynthConstants.DISABLED}) {
            SynthContext ctx = new SynthContext(button, Region.BUTTON, style, state);
            System.out.println(style.get(ctx,"caption") + "/" + style.get(ctx, "label"));
        }
    }
    public static void main(String[] args) throws Exception {
        UIManager.setLookAndFeel(new NimbusLookAndFeel());
        UIManager.put("Button.caption","application");
        UIManager.put("Button[Disabled].caption","inactive");
        UIManager.put("Button.label","inherited");
        inspect(new JButton());
        JButton button = new JButton();
        UIDefaults local = new UIDefaults();
        local.put("Button[Enabled].caption","local");
        button.putClientProperty("Nimbus.Overrides", local);
        inspect(button);
        JButton isolated = new JButton();
        isolated.putClientProperty("Nimbus.Overrides",local);
        isolated.putClientProperty("Nimbus.Overrides.InheritDefaults",false);
        inspect(isolated);
    }
}
