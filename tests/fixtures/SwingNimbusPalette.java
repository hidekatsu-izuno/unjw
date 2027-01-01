import javax.swing.*;
import javax.swing.plaf.UIResource;
import javax.swing.plaf.nimbus.NimbusLookAndFeel;
import java.awt.*;

public class SwingNimbusPalette {
    public static void main(String[] args) throws Exception {
        NimbusLookAndFeel look = new NimbusLookAndFeel();
        UIManager.setLookAndFeel(look);
        UIDefaults table = look.getDefaults();
        System.out.println(table == look.getDefaults());
        for (String key : new String[]{"nimbusBase","nimbusFocus","nimbusOrange","control","text"}) {
            Color color = table.getColor(key);
            System.out.println(key + "/" + color.getRGB() + "/" + (color instanceof UIResource));
        }
        Insets pad = table.getInsets("Button.contentMargins");
        System.out.println(pad.top + "/" + pad.left + "/" + pad.bottom + "/" + pad.right);
        System.out.println(table.get("Button[Enabled].backgroundPainter") instanceof Painter);
        System.out.println(table.get("CheckBox.icon") instanceof Icon);
        System.out.println(look.getDerivedColor("nimbusBase", 0, 0, 0, 0, true).getRGB());
        table.put("nimbusBase", Color.GREEN);
        System.out.println(look.getDefaults().getColor("nimbusBase") == Color.GREEN);
    }
}
