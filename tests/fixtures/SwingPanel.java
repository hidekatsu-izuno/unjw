import java.awt.FlowLayout;
import java.util.Locale;
import javax.swing.*;
import javax.swing.plaf.*;

public class SwingPanel {
    public static void main(String[] args) throws Exception {
        Locale old = JComponent.getDefaultLocale();
        JComponent.setDefaultLocale(Locale.JAPANESE);
        JPanel p = new JPanel();
        JComponent.setDefaultLocale(null);
        System.out.println(Locale.getDefault().equals(JComponent.getDefaultLocale()));
        System.out.println(Locale.JAPANESE.equals(p.getLocale()));
        JComponent.setDefaultLocale(old);
        System.out.println(p.getLayout().getClass().getName() + " " + p.isDoubleBuffered() + " " + p.isOpaque());
        JPanel off = new JPanel(false);
        System.out.println((off.getLayout() instanceof FlowLayout) + " " + off.isDoubleBuffered());
        FlowLayout layout = new FlowLayout(FlowLayout.RIGHT);
        System.out.println(new JPanel(layout).getLayout() == layout);
        System.out.println(new JPanel(null, false).getLayout() == null);
        PanelUI custom = new PanelUI() {};
        p.setUI(custom);
        System.out.println(p.getUI() == custom);
        p.setUI(null);
        System.out.println(p.getUI() == null);
        JSeparator s = new JSeparator(JSeparator.VERTICAL);
        System.out.println(s.getOrientation() + " " + s.isFocusable());
        s.setOrientation(JSeparator.HORIZONTAL);
        System.out.println(s.getOrientation() == new JSeparator().getOrientation());
        try { s.setOrientation(8); }
        catch (IllegalArgumentException e) { System.out.println(e.getMessage()); }
        try { new JSeparator(-1); }
        catch (IllegalArgumentException e) { System.out.println(e.getMessage()); }
        System.out.println(s.getOrientation());
        p.setToolTipText("panel");
        JToolTip tip = p.createToolTip();
        System.out.println((tip.getComponent() == p) + " " + tip.getTipText());
        tip.setComponent(s);
        tip.setTipText("<html>text</html>");
        System.out.println((tip.getComponent() == s) + " " + tip.getTipText());
        for (UIManager.LookAndFeelInfo info : UIManager.getInstalledLookAndFeels()) {
            UIManager.setLookAndFeel(info.getClassName());
            p.updateUI();
            s.updateUI();
            tip.updateUI();
            System.out.println(p.getUIClassID() + " " + p.getUI().getClass().getName());
            System.out.println(s.getUIClassID() + " " + s.getUI().getClass().getName());
            System.out.println(tip.getUIClassID() + " " + tip.getUI().getClass().getName());
        }
    }
}
