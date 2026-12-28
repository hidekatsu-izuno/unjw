import java.awt.geom.CubicCurve2D;
import java.util.Arrays;

// JDK-8221536
public class CubicRepeatedProbe {
    static void check(double scale, int sign) {
        double[] eq = {scale, 5 * scale * sign, 7 * scale, 3 * scale * sign};
        double[] result = new double[3];
        for (double[] dest : new double[][]{result, eq}) {
            if (CubicCurve2D.solveCubic(eq, dest) != 2)
                throw new AssertionError("root count");
            Arrays.sort(dest, 0, 2);
            if (dest[sign > 0 ? 0 : 1] != -sign || dest[sign > 0 ? 1 : 0] != -sign / 3.0)
                throw new AssertionError(Arrays.toString(dest));
        }
    }

    public static void main(String[] args) {
        for (double scale : new double[]{1, -2, 0.125, 1048576}) {
            check(scale, 1);
            check(scale, -1);
        }
        double[] near = {1, 5, 7, 3 - 0.000001};
        if (CubicCurve2D.solveCubic(near) != 3) throw new AssertionError("distinct roots");
    }
}
