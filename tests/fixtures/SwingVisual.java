import java.awt.*;
import javax.accessibility.*;
import javax.swing.*;

public class SwingVisual extends JComponent implements Accessible {
    int layouts, paints;
    public void revalidate() { layouts++; }
    public void repaint() { paints++; }
    public AccessibleContext getAccessibleContext() {
        if (accessibleContext == null) accessibleContext = new AccessibleJComponent() {};
        return accessibleContext;
    }
    void report() {
        System.out.println(layouts+"/"+paints);
        layouts = paints = 0;
    }
    public static void main(String[] args) {
        SwingVisual v = new SwingVisual();
        v.layouts = v.paints = 0;
        v.setBackground(new Color(10,20,30));
        v.setBackground(new Color(10,20,30));
        v.report();
        v.getAccessibleContext().addPropertyChangeListener(e -> {
            if (AccessibleContext.ACCESSIBLE_VISIBLE_DATA_PROPERTY.equals(e.getPropertyName()))
                System.out.println(e.getPropertyName()+"/"+(e.getOldValue()==null)+"/"+(e.getNewValue()==null));
        });
        v.setBackground(null);
        v.setForeground(Color.RED);
        v.setForeground(new Color(255,0,0));
        v.setForeground(null);
        v.report();
        Font f = new Font("Dialog",Font.PLAIN,12);
        v.setFont(f);
        v.setFont(f);
        v.setFont(new Font("Dialog",Font.PLAIN,12));
        v.report();
        v.setBounds(1,2,3,4);
        System.out.println(v.getWidth()+"/"+v.getHeight());
    }
}
