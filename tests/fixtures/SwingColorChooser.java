import java.awt.Color;
import javax.swing.*;
import javax.swing.colorchooser.*;

public class SwingColorChooser {
    static class Panel extends AbstractColorChooserPanel {
        int builds, updates;
        Color last;
        protected void buildChooser() { builds++; }
        public void updateChooser() {
            updates++;
            last = getColorFromModel();
        }
        public String getDisplayName() { return "Extra"; }
        public Icon getLargeDisplayIcon() { return null; }
        public Icon getSmallDisplayIcon() { return null; }
        void report() {
            System.out.println(builds + "/" + updates + "/" + last.getRGB());
        }
    }

    public static void main(String[] args) {
        JColorChooser chooser = new JColorChooser();
        System.out.println(chooser.getUIClassID() + "/" + chooser.getColor().getRGB());
        AbstractColorChooserPanel[] panels = chooser.getChooserPanels();
        for (AbstractColorChooserPanel panel : panels) {
            System.out.println(panel.getDisplayName() + "/" + panel.getMnemonic()
                + "/" + panel.getDisplayedMnemonicIndex());
        }
        panels[0] = null;
        System.out.println(chooser.getChooserPanels()[0] != null);
        Panel panel = new Panel();
        chooser.addChooserPanel(panel);
        panel.report();
        chooser.setEnabled(false);
        System.out.println(panel.isEnabled());
        chooser.setEnabled(true);
        System.out.println(panel.isEnabled());
        chooser.setColor(3, 4, 5);
        panel.report();
        System.out.println(chooser.getPreviewPanel().getForeground().getRGB());
        ColorSelectionModel old = panel.getColorSelectionModel();
        chooser.setSelectionModel(new DefaultColorSelectionModel(Color.BLUE));
        panel.report();
        old.setSelectedColor(Color.GREEN);
        chooser.setColor(0x123456);
        panel.report();
        System.out.println(chooser.removeChooserPanel(panel) == panel);
        System.out.println(panel.getColorSelectionModel() == null);
        chooser.setEnabled(false);
        System.out.println(panel.isEnabled());
        chooser.setColor(Color.BLACK);
        panel.report();
    }
}
