import java.awt.Component;
import java.awt.Canvas;
import javax.swing.*;
import javax.accessibility.AccessibleRole;

public class SwingLayers {
    static void report(JLayeredPane p) {
        for (Component c:p.getComponents()) {
            System.out.println(c.getName()+"/"+p.getLayer(c)+"/"+p.getPosition(c)+"/"+p.getIndexOf(c));
        }
        System.out.println(p.highestLayer()+"/"+p.lowestLayer()+"/"+p.isOptimizedDrawingEnabled());
    }
    public static void main(String[] args) {
        JLayeredPane p=new JLayeredPane();
        JPanel a=new JPanel(), b=new JPanel(), c=new JPanel();
        a.setName("a"); b.setName("b"); c.setName("c");
        JLayeredPane.putLayer(a, 200);
        p.add(a);
        p.add(b,JLayeredPane.MODAL_LAYER);
        p.add(c,JLayeredPane.FRAME_CONTENT_LAYER);
        report(p);
        p.moveToFront(b);
        System.out.println(p.getComponentsInLayer(200)[0]==b);
        p.setLayer(c,200,1);
        p.moveToBack(b);
        report(p);
        System.out.println(JLayeredPane.getLayeredPaneAbove(c)==p);
        System.out.println(p.getAccessibleContext().getAccessibleRole()==AccessibleRole.LAYERED_PANE);
        Canvas d=new Canvas();
        p.setLayer(d,105);
        p.add(d);
        System.out.println(p.getLayer(d));
        p.remove(p.getIndexOf(d));
        System.out.println(p.getLayer(d));
        p.removeAll();
        report(p);
    }
}
