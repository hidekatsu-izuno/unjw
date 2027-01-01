import java.awt.event.ActionEvent;
import javax.swing.*;
import javax.swing.plaf.basic.BasicLookAndFeel;

public class SwingBasicLook extends BasicLookAndFeel {
    String calls = "";
    public String getName() { return "Test"; }
    public String getID() { return "Test"; }
    public String getDescription() { return "Test"; }
    public boolean isNativeLookAndFeel() { return false; }
    public boolean isSupportedLookAndFeel() { return true; }
    protected void initClassDefaults(UIDefaults d) { calls += "a"; super.initClassDefaults(d); }
    protected void initSystemColorDefaults(UIDefaults d) { calls += "b"; super.initSystemColorDefaults(d); }
    protected void initComponentDefaults(UIDefaults d) { calls += "c"; super.initComponentDefaults(d); }

    public static void main(String[] args) {
        SwingBasicLook laf = new SwingBasicLook();
        UIDefaults d = laf.getDefaults();
        System.out.println(laf.calls + ":" + d.get("ButtonUI") + ":" + d.getColor("desktop").getRGB());
        laf.loadSystemColors(d, new String[]{"example", "#123456"}, false);
        System.out.println(d.getColor("example").getRGB());
        System.out.println(laf.createAudioAction(null));
        UIManager.put("AuditoryCues.playList", new Object[]{"ok"});
        AbstractAction a = new AbstractAction("ok") {
            public void actionPerformed(ActionEvent e) { System.out.println(e.getID() + ":" + e.getActionCommand()); }
        };
        laf.playSound(a);
        a.putValue(Action.NAME, "ignore");
        laf.playSound(a);
        laf.playSound(null);
        laf.uninitialize();
    }
}
