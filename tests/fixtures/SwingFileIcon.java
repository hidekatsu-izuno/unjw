import java.awt.*;
import java.awt.image.BufferedImage;
import java.io.File;
import javax.swing.*;
import javax.swing.filechooser.FileSystemView;

public class SwingFileIcon {
    public static void main(String[] args) {
        File file = new File("/sample");
        BufferedImage image = new BufferedImage(4, 5, BufferedImage.TYPE_INT_ARGB);
        ImageIcon icon = new ImageIcon(image);
        FileSystemView view = new SwingImageIcon.CustomView(icon);
        System.out.println(icon == view.getSystemIcon(file, 4, 5));
        Icon scaled = view.getSystemIcon(file, 12, 10);
        System.out.println(scaled.getIconWidth() + "/" + scaled.getIconHeight());
        FileSystemView vanished = new SwingImageIcon.CustomView(icon) {
            public boolean isLink(File path) { return true; }
        };
        try { vanished.getLinkLocation(new File("missing-swing-link")); }
        catch (java.io.FileNotFoundException ex) {
            System.out.println(ex.getMessage());
            System.out.println(ex.getCause() instanceof java.io.IOException);
        }
        try { view.isLink(null); }
        catch (NullPointerException ex) { System.out.println(ex.getMessage()); }
        try { view.getSystemIcon(null, 0, 2); }
        catch (IllegalArgumentException ex) { System.out.println(ex.getMessage()); }
        try { view.getSystemIcon(null, 1, 2); }
        catch (IllegalArgumentException ex) { System.out.println(ex.getMessage()); }
    }
}
