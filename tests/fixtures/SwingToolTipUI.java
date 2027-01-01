import java.awt.*;
import javax.swing.*;
import javax.swing.border.EmptyBorder;
import javax.swing.plaf.basic.BasicToolTipUI;
import javax.swing.plaf.metal.MetalToolTipUI;

public class SwingToolTipUI {
    static void measure(JToolTip tip) {
        tip.setBorder(new EmptyBorder(1, 2, 3, 4));
        tip.setFont(new Font("Dialog", Font.PLAIN, 14));
        System.out.println(tip.getUI().getClass().getName());
        for (String value : new String[]{null, "", "hello"}) {
            tip.setTipText(value);
            Dimension d = tip.getUI().getPreferredSize(tip);
            FontMetrics fm = tip.getFontMetrics(tip.getFont());
            int w = value == null ? 0 : fm.stringWidth(value);
            int h = value == null ? 0 : fm.getHeight();
            System.out.println((d.width - w) + "/" + (d.height - h));
        }
    }
    public static void main(String[] args) throws Exception {
        JToolTip tip = new JToolTip();
        System.out.println(tip.getUI() == MetalToolTipUI.createUI(tip));
        System.out.println(BasicToolTipUI.createUI(tip) == BasicToolTipUI.createUI(tip));
        tip.addPropertyChangeListener(e -> {
            if ("tiptext".equals(e.getPropertyName()) || "component".equals(e.getPropertyName()))
                System.out.println(e.getPropertyName());
        });
        tip.setComponent(new JLabel());
        measure(tip);
        UIManager.setLookAndFeel("javax.swing.plaf.nimbus.NimbusLookAndFeel");
        tip.updateUI();
        measure(tip);
    }
}
