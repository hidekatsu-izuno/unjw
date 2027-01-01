import javax.swing.*;
import javax.swing.plaf.*;
import javax.swing.plaf.metal.*;

public class SwingMetalTheme {
    static class Custom extends DefaultMetalTheme {
        final ColorUIResource focus = new ColorUIResource(1, 2, 3);
        public String getName() { return "custom"; }
        protected ColorUIResource getPrimary2() { return focus; }
        public void addCustomEntriesToTable(UIDefaults d) { d.put("Custom.color", focus); }
    }
    public static void main(String[] args) {
        MetalTheme original = MetalLookAndFeel.getCurrentTheme();
        System.out.println(original.getName());
        for (MetalTheme theme : new MetalTheme[]{new DefaultMetalTheme(),new OceanTheme(), new Custom()}) {
            MetalLookAndFeel.setCurrentTheme(theme);
            System.out.println(theme.getName() + ":" + (theme == MetalLookAndFeel.getCurrentTheme()));
            System.out.println(MetalLookAndFeel.getFocusColor().getRGB() + ":" + MetalLookAndFeel.getMenuSelectedBackground().getRGB());
            System.out.println(MetalLookAndFeel.getControlTextColor().getRGB() + ":" + theme.getDesktopColor().getRGB());
            System.out.println(MetalLookAndFeel.getInactiveControlTextColor().getRGB() + ":" + theme.getMenuDisabledForeground().getRGB());
            System.out.println(theme.getWindowTitleFont().getStyle() + ":" + theme.getSubTextFont().getSize() + ":" + (theme.getControlTextFont() == MetalLookAndFeel.getControlTextFont()));
            UIDefaults d = new MetalLookAndFeel().getDefaults();
            System.out.println(d.getColor("control").getRGB() + ":" + d.getColor("desktop").getRGB() + ":" + (d.get("Custom.color") != null));
        }
        try { MetalLookAndFeel.setCurrentTheme(null); }
        catch (NullPointerException e) { System.out.println("null"); }
        MetalLookAndFeel.setCurrentTheme(original);
    }
}
