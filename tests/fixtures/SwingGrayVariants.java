import java.awt.Image;
import java.awt.image.BaseMultiResolutionImage;
import java.awt.image.BufferedImage;
import java.awt.image.MultiResolutionImage;
import javax.swing.GrayFilter;
import javax.swing.ImageIcon;

public class SwingGrayVariants {
    public static void main(String[] args) {
        Image source = new BaseMultiResolutionImage(
            new BufferedImage(2, 3, BufferedImage.TYPE_INT_ARGB),
            new BufferedImage(4, 6, BufferedImage.TYPE_INT_ARGB));
        MultiResolutionImage result = (MultiResolutionImage) GrayFilter.createDisabledImage(source);
        for (Image image : result.getResolutionVariants()) {
            ImageIcon icon = new ImageIcon(image);
            System.out.println(icon.getIconWidth() + "x" + icon.getIconHeight());
        }
    }
}
