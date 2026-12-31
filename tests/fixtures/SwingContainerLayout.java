import java.awt.*;
import javax.swing.*;

public class SwingContainerLayout {
    static class Child extends JComponent {
        int n;
        Child(int n) { this.n=n; }
        public Dimension getPreferredSize(){return new Dimension(n,20);}
        public Dimension getMinimumSize(){return new Dimension(3,5);}
        public Dimension getMaximumSize(){return new Dimension(n+12,40);}
        public float getAlignmentX(){return n==15?0.25f:0.5f;}
        public float getAlignmentY(){return n==15?0.75f:0.5f;}
    }
    static void show(Component c){
        System.out.println(c.getX()+"/"+c.getY()+"/"+c.getWidth()+"/"+c.getHeight());
    }
    static void check(int axis) {
        JPanel p = new JPanel(null);
        p.setSize(80,60);
        p.setBorder(BorderFactory.createEmptyBorder(2,3,4,5));
        Child a = new Child(15), b = new Child(20);
        p.add(a);
        p.add(b);
        LayoutManager2 layout = axis<0?new OverlayLayout(p):new BoxLayout(p,axis);
        Dimension d=layout.preferredLayoutSize(p);
        System.out.println(d.width+"/"+d.height+"/"+layout.minimumLayoutSize(p).width+"/"+layout.maximumLayoutSize(p).height);
        System.out.println(layout.getLayoutAlignmentX(p)+"/"+layout.getLayoutAlignmentY(p));
        layout.layoutContainer(p);
        show(a);
        show(b);
        a.n=42;
        System.out.println(layout.preferredLayoutSize(p).width);
        b.setVisible(false);
        layout.invalidateLayout(p);
        System.out.println(layout.preferredLayoutSize(p).width);
        try {layout.preferredLayoutSize(new JPanel());}
        catch(AWTError e) {System.out.println(e.getMessage());}
    }
    public static void main(String[] args) {
        check(-1);
        check(BoxLayout.X_AXIS);
        check(BoxLayout.PAGE_AXIS);
        JButton b = new JButton();
        b.add(new JLabel());
        System.out.println(b.getLayout() instanceof OverlayLayout);
        JButton manual = new JButton();
        manual.setLayout(null);
        manual.add(new JLabel());
        System.out.println(manual.getLayout()==null);
    }
}
