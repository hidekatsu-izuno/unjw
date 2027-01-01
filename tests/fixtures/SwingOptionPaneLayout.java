import java.awt.*;
import javax.swing.*;
import javax.swing.plaf.basic.BasicOptionPaneUI.ButtonAreaLayout;

public class SwingOptionPaneLayout {
    static void layout(JPanel panel) {
        panel.doLayout();
        Dimension d = panel.getLayout().preferredLayoutSize(panel);
        System.out.print(d.width + "/" + d.height);
        for (Component child : panel.getComponents()) {
            System.out.print(" " + child.getX() + "/" + child.getY() + "/"
                + child.getWidth() + "/" + child.getHeight());
        }
        System.out.println();
    }
    public static void main(String[] args) {
        ButtonAreaLayout area = new ButtonAreaLayout(true, 4);
        JPanel panel = new JPanel(area);
        panel.setSize(80, 40);
        panel.setBorder(BorderFactory.createEmptyBorder(2, 1, 4, 3));
        layout(panel);
        JButton first = new JButton();
        JButton second = new JButton();
        first.setPreferredSize(new Dimension(12, 8));
        second.setPreferredSize(new Dimension(16, 5));
        panel.add(first);
        panel.add(second);
        layout(panel);
        panel.setComponentOrientation(ComponentOrientation.RIGHT_TO_LEFT);
        layout(panel);
        area.setCentersChildren(false);
        area.setPadding(2);
        layout(panel);
        area.setSyncAllWidths(false);
        layout(panel);
        System.out.println(area.getCentersChildren() + "/" + area.getSyncAllWidths()
            + "/" + area.getPadding());
    }
}
