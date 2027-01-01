import java.awt.Color;
import javax.swing.InputMap;
import javax.swing.KeyStroke;
import javax.swing.UIDefaults;
import javax.swing.internal.plaf.DesktopProperty;
import javax.swing.internal.plaf.GTKKeybindings;
import javax.swing.internal.plaf.WindowsKeybindings;
import javax.swing.plaf.ColorUIResource;

public class SwingDesktopDefaults {
    static class Property extends DesktopProperty {
        int calls;
        Object desktop;
        Property(Object fallback) { super("demo", fallback); }
        protected Object getValueFromDesktop() { calls++; return desktop; }
    }
    public static void main(String[] args) {
        Property p = new Property(Color.RED);
        System.out.println(p.createValue(null) instanceof ColorUIResource);
        p.desktop = "next";
        System.out.println(Color.RED.equals(p.createValue(null)) + " " + p.calls);
        p.invalidate(null);
        System.out.println(p.createValue(null) + " " + p.calls);
        Property lazy = new Property((UIDefaults.LazyValue)table -> "lazy");
        System.out.println(lazy.createValue(null));
        UIDefaults defaults = new UIDefaults();
        GTKKeybindings.installKeybindings(defaults);
        InputMap gtk = (InputMap)defaults.get("Button.focusInputMap");
        System.out.println(gtk.get(KeyStroke.getKeyStroke("SPACE")));
        WindowsKeybindings.installKeybindings(defaults);
        InputMap win = (InputMap)defaults.get("TextField.focusInputMap");
        System.out.println(win.get(KeyStroke.getKeyStroke("control C")));
    }
}
