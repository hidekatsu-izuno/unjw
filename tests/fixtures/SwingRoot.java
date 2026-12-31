import javax.swing.*;
import javax.accessibility.AccessibleRole;
import java.awt.*;

public class SwingRoot {
    static void show(Component c) {
        System.out.println(c.getX()+"/"+c.getY()+"/"+c.getWidth()+"/"+c.getHeight());
    }
    public static void main(String[] args) {
        JRootPane r=new JRootPane();
        System.out.println(r.isValidateRoot()+"/"+r.isOptimizedDrawingEnabled()+"/"+r.isDoubleBuffered());
        System.out.println(r.getUIClassID()+"/"+r.getUI().getClass().getName());
        System.out.println(r.getAccessibleContext().getAccessibleRole()==AccessibleRole.ROOT_PANE);
        System.out.println(r.getGlassPane()==r.getComponent(0));
        System.out.println(r.getContentPane().getParent()==r.getLayeredPane());
        JPanel body=new JPanel(null);
        body.setPreferredSize(new Dimension(80,40));
        r.setContentPane(body);
        JMenuBar bar = new JMenuBar();
        bar.setPreferredSize(new Dimension(50,12));
        r.setJMenuBar(bar);
        r.setSize(100,80);
        r.setBorder(BorderFactory.createEmptyBorder(1,2,3,4));
        r.getLayout().layoutContainer(r);
        show(r.getGlassPane());
        show(r.getLayeredPane());
        show(body);
        show(bar);
        Dimension d=r.getLayout().preferredLayoutSize(r);
        System.out.println(d.width+"/"+d.height);
        r.getGlassPane().setVisible(true);
        r.setGlassPane(new JPanel());
        System.out.println(r.getGlassPane().isVisible()+"/"+r.isOptimizedDrawingEnabled());
        JButton b=new JButton("Default");
        body.add(b);
        System.out.println(b.getRootPane()==r && SwingUtilities.getRootPane(b)==r);
        r.setDefaultButton(b);
        System.out.println(b.isDefaultButton());
        r.setDefaultButton(null);
        System.out.println(b.isDefaultButton());
        try {r.setWindowDecorationStyle(10);} catch(IllegalArgumentException e) {System.out.println(e.getMessage());}
        try {r.setContentPane(null);} catch(IllegalComponentStateException e) {System.out.println("null");}
    }
}
