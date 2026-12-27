import java.awt.AlphaComposite;
import java.awt.Color;
import java.awt.CompositeContext;
import java.awt.image.BufferedImage;
import java.awt.image.WritableRaster;

public class OpenJdkColorComposeProbe {
    static void check(int actual, int expected) {
        if (actual != expected) {
            throw new AssertionError(Integer.toHexString(actual) + " expected " + Integer.toHexString(expected));
        }
    }

    static BufferedImage image() {
        return new BufferedImage(3, 3, BufferedImage.TYPE_INT_ARGB);
    }

    public static void main(String[] args) {
        // JDK-4759386
        check(Color.HSBtoRGB(-2e-8f, 1, 1), 0xffff0000);
        check(Color.getHSBColor(-Float.MIN_VALUE, .5f, 1).getRGB(), 0xffff8080);
        check(Color.HSBtoRGB(-.25f, 1, 1), 0xff8000ff);

        BufferedImage src = image(), dst = image(), out = image();
        CompositeContext context = AlphaComposite.Src.createContext(src.getColorModel(), dst.getColorModel(), null);
        src.setRGB(0, 0, 0xffff0000);
        src.setRGB(2, 2, 0xff00ff00);
        dst.setRGB(0, 0, 0xff0000ff);
        // JDK-8400211
        context.compose(src.getRaster(), dst.getRaster(), src.getRaster());
        check(src.getRGB(0, 0), 0xffff0000);
        check(src.getRGB(2, 2), 0xff00ff00);
        check(dst.getRGB(0, 0), 0xff0000ff);

        // JDK-8400265
        WritableRaster a = src.getRaster().createWritableTranslatedChild(1, 1);
        WritableRaster b = dst.getRaster().createWritableTranslatedChild(1, 1);
        context.compose(a, b, b);
        check(dst.getRGB(0, 0), 0xffff0000);
        check(dst.getRGB(2, 2), 0xff00ff00);
        dst.setRGB(0, 0, 0xff0000ff);
        context.compose(a, b.createTranslatedChild(-3, 4), out.getRaster().createWritableTranslatedChild(5, -7));
        check(out.getRGB(0, 0), 0xffff0000);
        check(out.getRGB(2, 2), 0xff00ff00);
        check(dst.getRGB(0, 0), 0xff0000ff);
        context.dispose();
        System.out.println("JDK-4759386 JDK-8400211 JDK-8400265 PASS");
    }
}
