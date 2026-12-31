import java.awt.Rectangle;
import javax.swing.SwingUtilities;
import java.util.Arrays;
public class SwingGeometry {
    public static void main(String[] args) {
        Rectangle area = new Rectangle(0, 0, 6, 5);
        for (int x = -3; x <= 7; x++) {
            for (int y = -3; y <= 6; y++) {
                Rectangle other = new Rectangle(x, y, 3, 4);
                Rectangle copy = new Rectangle(area);
                if (copy != SwingUtilities.computeIntersection(x, y, 3, 4, copy))
                    throw new AssertionError("identity");
                System.out.println(copy + " " + SwingUtilities.computeUnion(x, y, 3, 4, new Rectangle(area))
                    + " " + SwingUtilities.isRectangleContainingRectangle(area, other)
                    + " " + Arrays.toString(SwingUtilities.computeDifference(area, other)));
            }
        }
        System.out.println(SwingUtilities.computeDifference(area, null).length);
    }
}
