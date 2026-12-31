import java.awt.image.BufferedImage;
import java.util.Collections;
import java.util.Iterator;
import java.util.Set;
import javax.imageio.ImageReadParam;
import javax.imageio.ImageReader;
import javax.imageio.ImageTypeSpecifier;
import javax.imageio.metadata.IIOMetadata;

public class ImageMetadataSelectionProbe extends ImageReader {
    final IIOMetadata data = new ImageMetadataProbe(new String[]{"extra"});
    int calls;

    ImageMetadataSelectionProbe() { super(null); }
    public int getNumImages(boolean search) { return 2; }
    public int getHeight(int index) { return 1; }
    public int getWidth(int index) { return 1; }
    public Iterator<ImageTypeSpecifier> getImageTypes(int index) { return null; }
    public BufferedImage read(int index, ImageReadParam param) { return null; }
    public IIOMetadata getStreamMetadata() { calls++; return data; }
    public IIOMetadata getImageMetadata(int index) {
        calls++;
        if (index == 1) return data;
        if (index == 0) return null;
        throw new IndexOutOfBoundsException();
    }

    public static void main(String[] args) throws Exception {
        ImageMetadataSelectionProbe r = new ImageMetadataSelectionProbe();
        Set<String> names = Collections.singleton("unrelated");
        for (String format : new String[]{"javax_imageio_1.0", "sample", "extra", "unknown"}) {
            System.out.println(format + " " + (r.getStreamMetadata(format, names) == r.data)
                + " " + (r.getImageMetadata(1, format, names) == r.data)
                + " " + (r.getImageMetadata(0, format, names) == null));
        }
        try {
            r.getStreamMetadata(null, names);
            throw new AssertionError();
        } catch (IllegalArgumentException expected) {
            System.out.println("format " + r.calls);
        }
        try {
            r.getImageMetadata(2, "unknown", null);
            throw new AssertionError();
        } catch (IllegalArgumentException expected) {
            System.out.println("names " + r.calls);
        }
        try {
            r.getImageMetadata(2, "unknown", names);
            throw new AssertionError();
        } catch (IndexOutOfBoundsException expected) {
            System.out.println("index " + r.calls);
        }
    }
}
