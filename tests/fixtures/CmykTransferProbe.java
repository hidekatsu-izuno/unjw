import java.awt.*;
import java.awt.color.*;
import java.awt.geom.*;
import java.awt.image.*;
import java.util.Arrays;

// Synthetic four-channel color space and a solid paint in the identical model.
// No decoding or RGB access in result sampling. Supports JDK 8 and headless execution.
public final class CmykTransferProbe extends ColorSpace implements Paint, PaintContext {
    private static final long serialVersionUID = 1L;
    final boolean rgbk;
    final byte[] sample;
    final ColorModel model;
    int to, from;
    WritableRaster tile;

    CmykTransferProbe(boolean rgbk) {
        super(TYPE_CMYK,4);
        this.rgbk = rgbk;
        sample = rgbk ? new byte[]{0x10,0x20,0x30,0x50} : new byte[]{0,0,0,(byte)255};
        model = new ComponentColorModel(this, new int[]{8,8,8,8},false,false,
                                        Transparency.OPAQUE,DataBuffer.TYPE_BYTE);
    }
    public float[] toRGB(float[] c) {
        to++;
        if (rgbk) return new float[]{c[0],c[1],c[2]};
        float light = 1-c[3];
        return new float[]{(1-c[0])*light,(1-c[1])*light,(1-c[2])*light};
    }
    public float[] fromRGB(float[] rgb) {
        from++;
        if (rgbk) return new float[]{rgb[0],rgb[1],rgb[2],0};
        // Translate black to a three-ink black with no K, unlike the source.
        return new float[]{1-rgb[0],1-rgb[1],1-rgb[2],0};
    }
    public float[] toCIEXYZ(float[] c) {
        return ColorSpace.getInstance(CS_sRGB).toCIEXYZ(toRGB(c));
    }
    public float[] fromCIEXYZ(float[] xyz) {
        return fromRGB(ColorSpace.getInstance(CS_sRGB).fromCIEXYZ(xyz));
    }
    public int getTransparency() {return Transparency.OPAQUE;}
    public ColorModel getColorModel() {return model;}
    public PaintContext createContext(ColorModel dst,Rectangle device,Rectangle2D user,
                                      AffineTransform tx,RenderingHints hints) {
        return this;
    }
    public void dispose() {tile = null;}
    public Raster getRaster(int x,int y,int w,int h) {
        if (tile == null || tile.getWidth() < w || tile.getHeight() < h)
            tile = raster(w,h,sample);
        return tile;
    }
    WritableRaster raster(int w,int h,byte[] raw) {
        WritableRaster r = model.createCompatibleWritableRaster(w,h);
        for (int y=0;y<h;y++) for (int x=0;x<w;x++) r.setDataElements(x,y,raw);
        return r;
    }
    void check(boolean src) {
        // Explicit RGB round trip is the positive control for loss of K.
        byte[] viaRgb = (byte[])model.getDataElements(model.getRGB(sample),null);
        if (Arrays.equals(sample,viaRgb)) throw new AssertionError("control must be lossy");
        int size = rgbk ? 1 : 50;
        byte[] sentinel = {9,8,7,6};
        WritableRaster out = raster(size,size,sentinel);
        BufferedImage target = new BufferedImage(model,out,false,null);
        BufferedImage input = new BufferedImage(model,raster(1,1,sample),false,null);
        if (target.getColorModel()!=model || input.getColorModel()!=model)
            throw new AssertionError("model identity lost");
        Graphics2D g = target.createGraphics();
        try {
            if (src) g.setComposite(AlphaComposite.Src);
            to = from = 0;
            if (rgbk) {
                if (!g.drawImage(input,0,0,null)) throw new AssertionError("image not ready");
            } else {
                g.setPaint(this);
                g.fillRect(0,0,size,size);
            }
        } finally {g.dispose();}
        byte[] raw = null;
        for (int y=0;y<size;y++) for (int x=0;x<size;x++) {
            raw = (byte[])out.getDataElements(x,y,raw);
            if (!Arrays.equals(raw, sample)) throw new AssertionError(Arrays.toString(raw));
        }
        if (to != 0 || from != 0) throw new AssertionError("RGB conversion");
    }

    public static void main(String[] args) {
        for (boolean src : new boolean[]{false, true}) {
            new CmykTransferProbe(false).check(src); // JDK-8226923
            new CmykTransferProbe(true).check(src);  // JDK-6349627
        }
    }
}
