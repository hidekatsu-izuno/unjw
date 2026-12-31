import java.awt.Color;
import javax.swing.JColorChooser;
import javax.swing.colorchooser.AbstractColorChooserPanel;

public class SwingTransparency {
    public static void main(String[] args) {
        JColorChooser chooser = new JColorChooser(new Color(0x33123456, true));
        for (AbstractColorChooserPanel p : chooser.getChooserPanels()) {
            p.addPropertyChangeListener(AbstractColorChooserPanel.TRANSPARENCY_ENABLED_PROPERTY,
                e -> System.out.println(e.getOldValue() + "/" + e.getNewValue()));
            p.setColorTransparencySelectionEnabled(false);
            p.setColorTransparencySelectionEnabled(false);
            System.out.println(p.isColorTransparencySelectionEnabled() + "/" +
                               Integer.toHexString(chooser.getColor().getRGB()));
        }
    }
}
