import java.awt.*;
import javax.swing.*;

public class SwingBounds {
    static class View extends JComponent {
        public int getX() { return 11; }
        public int getWidth() { return 42; }
    }
    public static void main(String[] args) {
        View v = new View();
        v.setBounds(3,4,5,6);
        Rectangle r = new Rectangle();
        Point p = new Point();
        Dimension d = new Dimension();
        System.out.println(v.getBounds(r)==r && v.getSize(d)==d && v.getLocation(p)==p);
        System.out.println(r.x+"/"+r.y+"/"+r.width+"/"+r.height);
        System.out.println(p.x+"/"+p.y+"/"+d.width+"/"+d.height);
        System.out.println(r.equals(v.getBounds(null)));
        System.out.println(p.equals(v.getLocation(null)));
        System.out.println(d.equals(v.getSize(null)));
        System.out.println(v.getTopLevelAncestor()==null);
        System.out.println(JComponent.isLightweightComponent(v));
        v.addPropertyChangeListener(e -> {
            if(e.getPropertyName().startsWith("alignment"))
                System.out.println(e.getPropertyName()+"/"+e.getOldValue()+"/"+e.getNewValue());
        });
        v.setAlignmentX(-2);
        v.setAlignmentX(-1);
        v.setAlignmentY(2);
        System.out.println(v.getAlignmentX()+"/"+v.getAlignmentY());
        v.setAlignmentY(Float.NaN);
        System.out.println(Float.isNaN(v.getAlignmentY()));
        v.setPreferredSize(new Dimension(12,13));
        v.setMinimumSize(new Dimension(6,7));
        v.setMaximumSize(new Dimension(18,19));
        System.out.println(v.getMinimumSize().width+"/"+v.getPreferredSize().width+"/"+v.getMaximumSize().width);
    }
}
