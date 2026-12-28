import java.awt.geom.Point2D;
import java.awt.geom.Rectangle2D;

// JDK-6600934
public class NegativeExtentProbe {
    static void check(Rectangle2D actual, Rectangle2D expected) {
        if (!actual.equals(expected)) throw new AssertionError(actual + " != " + expected);
    }

    public static void main(String[] args) {
        Rectangle2D r = new Rectangle2D.Double(10, 20, 2, 3);
        for (Rectangle2D empty : new Rectangle2D[] {
                new Rectangle2D.Float(0, 0, -1, 50),
                new Rectangle2D.Double(40, 60, 30, -1)}) {
            check(r.createUnion(empty), r);
            check(empty.createUnion(r), r);
            if (!r.createIntersection(empty).isEmpty()) throw new AssertionError();
            Rectangle2D copy = (Rectangle2D) r.clone();
            copy.add(empty);
            check(copy, r);
            Rectangle2D.union(empty, r, empty);
            check(empty, r);
        }
        Rectangle2D bounds = new Rectangle2D.Double(100, 100, -1, -1);
        bounds.add(new Point2D.Double(10, 20));
        check(bounds, new Rectangle2D.Double(10, 20, 0, 0));
        bounds.add(12, 23);
        check(bounds, r);
        bounds.add(new Rectangle2D.Double());
        check(bounds, new Rectangle2D.Double(0, 0, 12, 23));
    }
}
