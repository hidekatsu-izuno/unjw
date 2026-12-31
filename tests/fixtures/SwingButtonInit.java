import java.awt.image.BufferedImage;
import javax.swing.*;

public class SwingButtonInit extends JButton {
    protected void init(String text, Icon icon) {
        System.out.println(text + "/" + (icon != null));
        super.init(text, icon);
    }
    SwingButtonInit(String text, Icon icon) { super(text, icon); }

    static boolean update(AbstractButton b, BufferedImage image) {
        return b.imageUpdate(image, 8, 0, 0, 3, 3);
    }
    public static void main(String[] args) {
        BufferedImage a = new BufferedImage(3, 3, BufferedImage.TYPE_INT_ARGB);
        BufferedImage b = new BufferedImage(3, 3, BufferedImage.TYPE_INT_ARGB);
        SwingButtonInit v = new SwingButtonInit("Next", new ImageIcon(a));
        System.out.println(v.getAlignmentX() + "/" + v.getAlignmentY());
        System.out.println(v.isDefaultCapable());
        v.setDefaultCapable(false);
        System.out.println(v.isDefaultCapable());
        System.out.println(update(v, a) + "/" + update(v, b));
        v.setPressedIcon(new ImageIcon(b));
        v.getModel().setArmed(true);
        v.getModel().setPressed(true);
        System.out.println(update(v, a) + "/" + update(v, b));
        v.setEnabled(false);
        v.setDisabledIcon(new ImageIcon(a));
        System.out.println(update(v, a) + "/" + update(v, b));
        JRadioButton x = new JRadioButton("A", true);
        JCheckBox y = new JCheckBox("B", true);
        System.out.println(x.getText()+"/"+x.isSelected()+"/"+y.getText()+"/"+y.isSelected());
    }
}
