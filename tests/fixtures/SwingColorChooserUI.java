import java.awt.*;
import javax.swing.*;
import javax.swing.colorchooser.*;
import javax.swing.plaf.basic.BasicColorChooserUI;

public class SwingColorChooserUI extends BasicColorChooserUI {
    static class Colors extends AbstractColorChooserPanel {
        int built, changes, removed;
        protected void buildChooser() { built++; }
        public void updateChooser() { changes++; }
        public String getDisplayName() { return "Custom"; }
        public Icon getSmallDisplayIcon() { return null; }
        public Icon getLargeDisplayIcon() { return null; }
        public void uninstallChooserPanel(JColorChooser c) {
            removed++;
            super.uninstallChooserPanel(c);
        }
    }
    final Colors colors = new Colors();
    int install, clear;
    protected AbstractColorChooserPanel[] createDefaultChoosers() {
        return new AbstractColorChooserPanel[]{colors};
    }
    protected void installPreviewPanel() { install++; super.installPreviewPanel(); }
    protected void uninstallPreviewPanel() { clear++; super.uninstallPreviewPanel(); }
    void report() {
        System.out.println((chooser != null) + "/" + (defaultChoosers != null)
                + "/" + (previewListener != null) + "/" + install + "/" + clear);
        System.out.println(colors.built + "/" + colors.changes + "/" + colors.removed);
    }
    public static void main(String[] args) {
        JColorChooser c = new JColorChooser(Color.RED);
        SwingColorChooserUI ui = new SwingColorChooserUI();
        c.setUI(ui);
        ui.report();
        System.out.println(c.getChooserPanels().length + "/" + c.getComponentCount());
        c.setPreviewPanel(new JPanel());
        ui.report();
        System.out.println(c.getComponentCount());
        c.setSelectionModel(new DefaultColorSelectionModel(Color.GREEN));
        c.setColor(Color.BLUE);
        ui.report();
        Colors second = new Colors();
        c.addChooserPanel(second);
        ui.report();
        System.out.println(c.getChooserPanels().length + "/" + (second.getParent() != null));
        c.removeChooserPanel(second);
        ui.report();
        TransferHandler handler = new TransferHandler("color");
        c.setTransferHandler(handler);
        c.setUI(null);
        ui.report();
        System.out.println((c.getTransferHandler() == handler) + "/" + c.getChooserPanels().length);
    }
}
