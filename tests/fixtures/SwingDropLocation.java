import java.awt.Point;
import javax.swing.TransferHandler;

public class SwingDropLocation extends TransferHandler.DropLocation {
    SwingDropLocation(Point point) { super(point); }
    public static void main(String[] args) {
        Point p = new Point(23, -6);
        SwingDropLocation loc = new SwingDropLocation(p);
        p.x = 0;
        loc.getDropPoint().y = 0;
        System.out.println(loc.getDropPoint().x + "/" + loc.getDropPoint().y);
        System.out.println(loc.toString());
        try { new SwingDropLocation(null); } catch (IllegalArgumentException e) { System.out.println("null"); }
    }
}
