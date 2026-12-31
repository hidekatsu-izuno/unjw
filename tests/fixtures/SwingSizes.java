import javax.swing.SizeRequirements;
import java.util.Arrays;
public class SwingSizes {
    public static void main(String[] args) {
        SizeRequirements[] sizes = {
            new SizeRequirements(2, 5, 9, -1),
            new SizeRequirements(4, 6, 12, 0.75f),
            new SizeRequirements(1, 2, 10, 2)
        };
        System.out.println(new SizeRequirements());
        for (SizeRequirements size : sizes) System.out.println(size);
        SizeRequirements tiled = SizeRequirements.getTiledSizeRequirements(sizes);
        SizeRequirements aligned = SizeRequirements.getAlignedSizeRequirements(sizes);
        System.out.println(tiled);
        System.out.println(aligned);
        int[] offsets = new int[3], spans = new int[3];
        for (int width : new int[]{3, 9, 13, 22, 40}) {
            for (boolean forward : new boolean[]{true, false}) {
                SizeRequirements.calculateTiledPositions(width, null, sizes, offsets, spans, forward);
                System.out.println(Arrays.toString(offsets) + " " + Arrays.toString(spans));
                SizeRequirements.calculateAlignedPositions(width, aligned, sizes, offsets, spans, forward);
                System.out.println(Arrays.toString(offsets) + " " + Arrays.toString(spans));
            }
        }
        SizeRequirements.calculateAlignedPositions(7, aligned, sizes, offsets, spans);
        SizeRequirements.calculateTiledPositions(12, tiled, sizes, offsets, spans);
        System.out.println(Arrays.toString(spans));
        System.out.println(SizeRequirements.adjustSizes(7, sizes).length);
        sizes[2].maximum = Integer.MAX_VALUE;
        System.out.println(SizeRequirements.getTiledSizeRequirements(sizes));
        sizes[0] = null;
        try { SizeRequirements.getAlignedSizeRequirements(sizes); }
        catch (NullPointerException expected) { System.out.println("null child"); }
    }
}
