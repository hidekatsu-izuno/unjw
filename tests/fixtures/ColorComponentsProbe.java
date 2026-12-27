import java.awt.image.*;
import java.util.Arrays;

public class ColorComponentsProbe {
    static String format(Object pixel) {
        return Arrays.deepToString(new Object[]{pixel});
    }

    static String bits(float[] components) {
        int[] raw = new int[components.length];
        for (int i=0; i<raw.length; i++) raw[i]=Float.floatToIntBits(components[i]);
        return Arrays.toString(raw);
    }

    static void check(ColorModel cm, Object pixel, int raw) {
        int n = cm.getNumComponents();
        int[] dst = new int[n+3];
        Arrays.fill(dst,-1);
        System.out.println((cm.getComponents(pixel,dst,1)==dst)+" "+Arrays.toString(dst));
        try { System.out.println(Arrays.toString(cm.getComponents(raw,null,2))); }
        catch (IllegalArgumentException ex) { System.out.println("multi"); }
        float[] normalized = new float[n+4];
        Arrays.fill(normalized,-2.0f);
        System.out.println((cm.getNormalizedComponents(dst,1,normalized,2)==normalized)+" "+bits(normalized));
        System.out.println(bits(cm.getNormalizedComponents(pixel,null,1)));
        System.out.println(Arrays.toString(cm.getUnnormalizedComponents(normalized,2,null,1)));
        Object data = cm.getDataElements(dst,1,null);
        System.out.println(format(data)+" "+(cm.getDataElements(dst,1,data)==data));
        System.out.println(format(cm.getDataElements(normalized,2,data)));
        try { System.out.println(cm.getDataElement(normalized,2)); }
        catch (IllegalArgumentException ex) { System.out.println("multi"); }
        float[] input = { -1.0f, 0.125f, 0.625f, 0.875f, 0.5f };
        System.out.println((cm.getUnnormalizedComponents(input,1,dst,1)==dst)+" "+Arrays.toString(dst));
        System.out.println(format(cm.getDataElements(input,1,null)));
        try { cm.getNormalizedComponents(new int[n-1],0,null,0); }
        catch (IllegalArgumentException ex) { System.out.println("short"); }
    }

    public static void main(String[] args) {
        for (int type=1; type<=13; type++) {
            ColorModel cm = new BufferedImage(2,1,type).getColorModel();
            System.out.println("type "+type);
            if (cm.getTransferType()==DataBuffer.TYPE_INT) {
                check(cm,new int[]{0x87431af2},0x87431af2);
            } else if (cm.getTransferType()==DataBuffer.TYPE_USHORT) {
                check(cm,new short[]{(short)0xa789},0xa789);
            } else {
                check(cm,new byte[]{27,-43,13,-110},27);
            }
            if (cm.isAlphaPremultiplied()) {
                float[] edge = {11.0f/14.0f,0,0,7.0f/255.0f};
                System.out.println(format(cm.getDataElements(edge,0,null)));
                System.out.println(Arrays.toString(cm.getUnnormalizedComponents(edge,0,null,0)));
                int[] zero = {17,29,3,0};
                System.out.println(bits(cm.getNormalizedComponents(zero,0,null,0)));
                System.out.println(bits(cm.getNormalizedComponents(cm.getDataElements(zero,0,null),null,0)));
            }
        }
        IndexColorModel palette = new IndexColorModel(2,3,new byte[]{0,70,90},new byte[]{3,40,0},
            new byte[]{0,30,0},new byte[]{0,100,-1});
        check(palette,new byte[]{1},1);
        System.out.println(Arrays.toString(palette.getComponents(1,new int[3],0)));
        ColorModel rgb=ColorModel.getRGBdefault();
        System.out.println(format(rgb.getDataElements(new int[]{42,11,55,99},0,new int[1])));
        try { rgb.getComponents(new byte[1],null,0); }
        catch (ClassCastException ex) { System.out.println("cast"); }
        try { rgb.getComponents(0,new int[2],0); }
        catch (ArrayIndexOutOfBoundsException ex) { System.out.println("bounds"); }
        try { rgb.getComponents(null,null,0); }
        catch (NullPointerException ex) { System.out.println("null"); }
    }
}
