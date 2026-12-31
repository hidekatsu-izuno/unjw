// A titled border created before a look-and-feel change reads current defaults.
import java.awt.Color;
import javax.swing.BorderFactory;
import javax.swing.UIManager;
import javax.swing.border.TitledBorder;
import javax.swing.plaf.metal.MetalLookAndFeel;
import javax.swing.plaf.nimbus.NimbusLookAndFeel;

public class SwingTitled {
    public static void main(String[] args) throws Exception {
        String key = "TitledBorder.titleColor";
        UIManager.setLookAndFeel(new MetalLookAndFeel());
        TitledBorder title = BorderFactory.createTitledBorder("settings");
        UIManager.getLookAndFeelDefaults().put(key, Color.BLUE);
        System.out.println(title.getTitleColor() == Color.BLUE);
        UIManager.put(key, Color.RED);
        System.out.println(title.getTitleColor() == Color.RED);
        UIManager.setLookAndFeel(new NimbusLookAndFeel());
        UIManager.getLookAndFeelDefaults().put(key, Color.GREEN);
        System.out.println(title.getTitleColor() == Color.RED);
        UIManager.put(key, null);
        System.out.println(title.getTitleColor() == Color.GREEN);
    }
}
