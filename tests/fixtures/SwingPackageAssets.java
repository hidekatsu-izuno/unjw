import java.io.InputStream;
import java.util.zip.CRC32;
import javax.swing.plaf.basic.BasicLookAndFeel;
import javax.swing.plaf.metal.MetalLookAndFeel;

public class SwingPackageAssets {
    static void check(Class<?> owner, String path) throws Exception {
        try (InputStream in = owner.getResourceAsStream(path)) {
            if (in == null) throw new IllegalStateException(path);
            CRC32 checksum = new CRC32();
            byte[] buffer = new byte[4096];
            int count = 0;
            for (int read; (read = in.read(buffer)) >= 0;) {
                checksum.update(buffer, 0, read);
                count += read;
            }
            System.out.println(path + " " + count + " " + checksum.getValue());
        }
    }
    public static void main(String[] args) throws Exception {
        check(BasicLookAndFeel.class, "icons/JavaCup16.png");
        check(MetalLookAndFeel.class, "icons/Error.gif");
        check(MetalLookAndFeel.class, "sounds/OptionPaneError.wav");
        check(MetalLookAndFeel.class, "/javax/swing/text/rtf/charsets/ansi.txt");
    }
}
