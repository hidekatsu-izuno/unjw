import java.awt.*;
import javax.swing.*;
import javax.accessibility.*;

public class SwingBox {
    static void show(Component c) {
        Dimension min=c.getMinimumSize(), pref=c.getPreferredSize(), max=c.getMaximumSize();
        System.out.println(min.width+"/"+min.height+"/"+pref.width+"/"+pref.height+"/"+max.width+"/"+max.height);
    }
    public static void main(String[] args) {
        Box box=Box.createHorizontalBox();
        BoxLayout layout=(BoxLayout)box.getLayout();
        System.out.println((layout.getTarget()==box)+"/"+layout.getAxis()+"/"+((BoxLayout)Box.createVerticalBox().getLayout()).getAxis());
        try {box.setLayout(null);} catch(AWTError e) {System.out.println(e.getMessage());}
        show(Box.createHorizontalGlue());
        show(Box.createVerticalGlue());
        show(Box.createGlue());
        show(Box.createHorizontalStrut(8));
        show(Box.createVerticalStrut(5));
        Box.Filler f=(Box.Filler)Box.createRigidArea(new Dimension(3,7));
        show(f);
        f.changeShape(new Dimension(1,1),new Dimension(4,6),new Dimension(9,10));
        show(f);
        System.out.println(f.isFocusable()+"/"+(f.getAccessibleContext().getAccessibleRole()==AccessibleRole.FILLER));
        System.out.println(box.getAccessibleContext().getAccessibleRole()==AccessibleRole.FILLER);
        box.add(f);
        box.add(Box.createHorizontalGlue());
        box.setSize(75,40);
        layout.layoutContainer(box);
        System.out.println(f.getX()+"/"+f.getY()+"/"+f.getWidth()+"/"+f.getHeight());
    }
}
