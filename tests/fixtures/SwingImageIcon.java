import java.awt.*;
import java.awt.image.BufferedImage;
import java.io.File;
import javax.accessibility.*;
import javax.swing.*;
import javax.swing.filechooser.FileSystemView;

public class SwingImageIcon {
    static class CustomView extends FileSystemView {
        Icon icon;
        CustomView(Icon icon) { this.icon = icon; }
        public File createNewFolder(File dir) { throw new UnsupportedOperationException(); }
        public Icon getSystemIcon(File path) { return icon; }
    }
    public static void main(String[] args) {
        ImageIcon blank = new ImageIcon();
        System.out.println(blank.getIconWidth() + "/" + blank.getIconHeight() + "/" + blank.getImageLoadStatus());
        BufferedImage source = new BufferedImage(6, 4, BufferedImage.TYPE_INT_ARGB);
        source.setRGB(2, 2, Color.GREEN.getRGB());
        ImageIcon image = new ImageIcon(source, "test image");
        System.out.println((image.getImage() == source) + "/" + image + "/" + image.getImageLoadStatus());
        Canvas observer = new Canvas();
        image.setImageObserver(observer);
        System.out.println(image.getImageObserver() == observer);
        BufferedImage canvas = new BufferedImage(20, 20, BufferedImage.TYPE_INT_ARGB);
        Graphics2D graphics = canvas.createGraphics();
        image.paintIcon(null, graphics, 2, 3);
        graphics.dispose();
        System.out.println(canvas.getRGB(4, 5) + "/" + canvas.getRGB(3, 4));
        AccessibleContext context = image.getAccessibleContext();
        AccessibleIcon icon = (AccessibleIcon)context;
        System.out.println((context == image.getAccessibleContext()) + "/" + (context.getAccessibleRole() == AccessibleRole.ICON));
        System.out.println(icon.getAccessibleIconDescription() + "/" + icon.getAccessibleIconWidth() + "/" + icon.getAccessibleIconHeight());
        icon.setAccessibleIconDescription("updated");
        image.setImage(canvas);
        System.out.println(image.getDescription() + "/" + icon.getAccessibleIconWidth() + "/" + icon.getAccessibleIconHeight());
        System.out.println(context.getAccessibleIndexInParent() + "/" + context.getAccessibleChildrenCount());
    }
}
