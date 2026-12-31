import javax.swing.*;
import java.awt.*;

public class SwingToolBarChildren {
    static void size(JToolBar.Separator s) {
        Dimension d=s.getSeparatorSize();
        System.out.println(s.getOrientation()+"/"+d.width+"x"+d.height+"/"+s.getUIClassID()+"/"+
            (d!=s.getPreferredSize())+"/"+s.getMinimumSize().width+"/"+s.getMaximumSize().height);
    }
    public static void main(String[] args) {
        JToolBar b=new JToolBar();
        JButton button=new JButton("go");
        JSeparator ordinary=new JSeparator();
        b.add(button);
        b.add(ordinary);
        b.addSeparator();
        Dimension d=new Dimension(6,13);
        b.addSeparator(d);
        System.out.println(button.isDefaultCapable()+"/"+b.getComponentCount()+"/"+b.getComponentIndex(button)+"/"+b.getComponentIndex(null));
        System.out.println((b.getComponentAtIndex(-1)==null)+"/"+(b.getComponentAtIndex(4)==null));
        JToolBar.Separator s=(JToolBar.Separator)b.getComponentAtIndex(3);
        System.out.println(d==s.getSeparatorSize());
        size((JToolBar.Separator)b.getComponentAtIndex(2));
        size(s);
        b.setOrientation(JToolBar.VERTICAL);
        size(s);
        System.out.println(ordinary.getOrientation()+"/"+d.width+"x"+d.height);
        b.setOrientation(JToolBar.HORIZONTAL);
        size(s);
        b.remove(button);
        System.out.println(b.getComponentIndex(button)+"/"+b.getComponentIndex(s));
    }
}
