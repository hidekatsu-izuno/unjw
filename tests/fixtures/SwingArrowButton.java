import java.awt.*;
import java.awt.image.BufferedImage;
import javax.swing.*;
import javax.swing.plaf.basic.*;

public class SwingArrowButton {
    public static void main(String[] args) {
        BasicArrowButton b = new BasicArrowButton(SwingConstants.NORTH, Color.WHITE,
                Color.RED, Color.BLACK, Color.BLUE);
        System.out.println(b.getDirection() + "/" + b.isRequestFocusEnabled() + "/" + b.isFocusTraversable());
        System.out.println(b.getPreferredSize().width + "/" + b.getMinimumSize().height + "/" + b.getMaximumSize().width);
        b.setSize(16, 16);
        b.setBorder(null);
        BufferedImage image = new BufferedImage(16, 16, BufferedImage.TYPE_INT_ARGB);
        Graphics g = image.getGraphics();
        g.setColor(Color.GREEN);
        for (int d = 1; d <= 7; d += 2) {
            b.setDirection(d);
            b.paint(g);
            int pixels = 0;
            for (int y = 2; y < 14; y++) for (int x = 2; x < 14; x++)
                if (image.getRGB(x, y) == Color.BLACK.getRGB()) pixels++;
            System.out.println(d + "/" + pixels + "/" + g.getColor().equals(Color.GREEN));
        }
        g.dispose();
        JSpinner spinner = new JSpinner();
        spinner.setUI(new BasicSpinnerUI());
        for (int i = 0; i < 2; ++i) {
            BasicArrowButton arrow = (BasicArrowButton)spinner.getComponent(i);
            System.out.println(arrow.getName() + "/" + arrow.getDirection() + "/" + arrow.getInheritsPopupMenu());
        }
    }
}
