import java.util.Locale;
import javax.swing.*;
import javax.swing.plaf.*;
import javax.swing.plaf.basic.*;
import javax.swing.plaf.metal.*;
import javax.swing.plaf.multi.*;
import javax.swing.plaf.synth.*;

public class SwingThemes {
    public static void main(String[] args) throws Exception {
        System.out.println(UIManager.getCrossPlatformLookAndFeelClassName());
        System.out.println(UIManager.getSystemLookAndFeelClassName());
        for (UIManager.LookAndFeelInfo info : UIManager.getInstalledLookAndFeels()) {
            UIManager.setLookAndFeel(info.getClassName());
            LookAndFeel active = UIManager.getLookAndFeel();
            System.out.println(info.getName() + " " + info.getClassName() + " " +
                active.getID() + " " + active.getDescription() + " " +
                active.isSupportedLookAndFeel() + " " + active.isNativeLookAndFeel());
            System.out.println(new JButton("OK").getUI().getClass().getName());
            System.out.println(new JCheckBox().getUI().getClass().getName());
            System.out.println(new JLabel("label").getUI().getClass().getName());
            for (Locale locale : new Locale[]{Locale.ENGLISH, Locale.JAPANESE, Locale.GERMAN, Locale.SIMPLIFIED_CHINESE}) {
                System.out.println(UIManager.getString("FileChooser.cancelButtonText", locale) + " " +
                    UIManager.getString("ColorChooser.cmykText", locale) + " " +
                    UIManager.getString("ColorChooser.cmykMnemonic", locale));
            }
            UIManager.put("local.label", "custom");
            System.out.println(UIManager.getString("local.label"));
            UIManager.put("local.label", null);
            System.out.println(UIManager.getString("local.label"));
        }
        System.out.println(new SynthLookAndFeel().getID());
        UIManager.setLookAndFeel(new MetalLookAndFeel());
        final BasicButtonUI extra = new BasicButtonUI();
        LookAndFeel auxiliary = new MetalLookAndFeel() {
            public UIDefaults getDefaults() {
                return new UIDefaults() {
                    public ComponentUI getUI(JComponent c) {
                        return c instanceof JButton ? extra : null;
                    }
                };
            }
        };
        UIManager.addAuxiliaryLookAndFeel(auxiliary);
        MultiButtonUI multi = (MultiButtonUI)new JButton().getUI();
        System.out.println(multi.getUIs().length + " " + (multi.getUIs()[1] == extra));
        System.out.println(UIManager.getAuxiliaryLookAndFeels().length);
        System.out.println(UIManager.removeAuxiliaryLookAndFeel(auxiliary));
        System.out.println(new JButton().getUI() instanceof MultiButtonUI);
    }
}
