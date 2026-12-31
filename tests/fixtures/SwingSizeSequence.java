import java.util.Arrays;
import javax.swing.SizeSequence;

public class SwingSizeSequence {
    private static void show(SizeSequence seq) {
        int[] sizes = seq.getSizes();
        System.out.println(Arrays.toString(sizes));
        for (int i = -1; i <= sizes.length + 1; ++i) {
            int pos = seq.getPosition(i);
            System.out.println(i + "/" + seq.getSize(i) + "/" + pos + "/" +
                    seq.getIndex(pos) + "/" + seq.getIndex(pos - 1));
        }
    }
    public static void main(String[] args) {
        show(new SizeSequence());
        show(new SizeSequence(3));
        show(new SizeSequence(4, 8));
        int[] input = {2, 0, 7, 5, 0, 4};
        SizeSequence seq = new SizeSequence(input);
        input[0] = 90;
        seq.getSizes()[1] = 30;
        show(seq);
        seq.setSize(1, 12);
        seq.setSize(5, 6);
        seq.insertEntries(2, 3, 8);
        show(seq);
        seq.removeEntries(1, 4);
        show(seq);
        seq.setSizes(new int[]{Integer.MAX_VALUE, 3, -7});
        show(seq);
        try { seq.setSizes(null); }
        catch (NullPointerException expected) { System.out.println("null"); }
        try { new SizeSequence(-1); }
        catch (NegativeArraySizeException expected) { System.out.println("negative"); }
        try { seq.insertEntries(99, 1, 2); }
        catch (ArrayIndexOutOfBoundsException expected) { System.out.println("index"); }
    }
}
