import java.util.Locale;
import javax.swing.*;
import javax.swing.plaf.metal.MetalLookAndFeel;
import javax.swing.plaf.nimbus.NimbusLookAndFeel;

public class SwingDefaultLayers {
    public static void main(String[] args) throws Exception {
        UIManager.setLookAndFeel(new MetalLookAndFeel());
        UIDefaults app = UIManager.getDefaults();
        UIDefaults theme = UIManager.getLookAndFeelDefaults();
        System.out.println((app == theme) + "/" + (app == UIManager.getDefaults()));
        theme.put("layer.example", "metal");
        System.out.println(app.getString("layer.example", Locale.JAPAN));
        System.out.println(UIManager.put("layer.example", "app"));
        System.out.println(UIManager.getString("layer.example") + "/" + theme.get("layer.example"));
        UIManager.setLookAndFeel(new NimbusLookAndFeel());
        UIDefaults next = UIManager.getLookAndFeelDefaults();
        System.out.println((app == UIManager.getDefaults()) + "/" + (theme == next));
        next.put("layer.example", "nimbus");
        System.out.println(UIManager.getString("layer.example") + "/" + app.get("layer.example"));
        System.out.println(UIManager.put("layer.example", null));
        System.out.println(app.get("layer.example") + "/" + next.get("layer.example"));
        app.put("layer.example", "override");
        System.out.println(app.remove("layer.example"));
        System.out.println(next.get("layer.example") + "/" + UIManager.get("layer.example"));
    }
}
