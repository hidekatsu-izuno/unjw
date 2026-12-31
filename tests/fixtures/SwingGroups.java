import java.awt.*;
import javax.swing.*;
import static javax.swing.GroupLayout.*;

public class SwingGroups {
    static JPanel part(int w,int h){
        JPanel c = new JPanel();
        c.setMinimumSize(new Dimension(w-3,h-2));
        c.setPreferredSize(new Dimension(w,h));
        c.setMaximumSize(new Dimension(w+15,h+10));
        return c;
    }
    static void dim(Dimension d){
        System.out.print(d.width+"/"+d.height+" ");
    }
    static void show(JPanel p, GroupLayout layout, Component... parts){
        dim(layout.minimumLayoutSize(p));
        dim(layout.preferredLayoutSize(p));
        dim(layout.maximumLayoutSize(p));
        System.out.println();
        layout.layoutContainer(p);
        for(Component c:parts){
            System.out.print(c.getX()+","+c.getY()+" ");
            dim(c.getSize());
        }
        System.out.println();
    }
    public static void main(String[] args){
        JPanel p = new JPanel();
        p.setSize(80,52);
        p.setBorder(BorderFactory.createEmptyBorder(2,3,4,5));
        GroupLayout l = new GroupLayout(p);
        p.setLayout(l);
        System.out.println(l.getHonorsVisibility()+"/"+l.getAutoCreateGaps()+"/"+l.getAutoCreateContainerGaps());
        JPanel a = part(15,10), b = part(22,13), c = part(14,14);
        GroupLayout.Group row = l.createSequentialGroup();
        row.addComponent(a).addGap(4).addComponent(b,DEFAULT_SIZE,25,40);
        l.setHorizontalGroup(l.createParallelGroup(Alignment.TRAILING)
            .addGroup(Alignment.CENTER,row).addComponent(c,Alignment.LEADING));
        l.setVerticalGroup(l.createSequentialGroup()
            .addGroup(l.createParallelGroup(Alignment.CENTER,false).addComponent(a).addComponent(b))
            .addGap(PREFERRED_SIZE,5,20).addComponent(c));
        System.out.println(p.getComponentCount()+"/"+(b.getParent()==p));
        show(p,l,a,b,c);
        p.setComponentOrientation(ComponentOrientation.RIGHT_TO_LEFT);
        l.linkSize(SwingConstants.HORIZONTAL,a,b);
        show(p,l,a,b,c);
        b.setVisible(false);
        show(p,l,a,b,c);
        l.setHonorsVisibility(b,Boolean.FALSE);
        show(p,l,a,b,c);
        l.setHonorsVisibility(b,null);
        l.setHonorsVisibility(false);
        JPanel d=part(11,8);
        l.replace(a,d);
        System.out.println((a.getParent()==null)+"/"+(d.getParent()==p));
        show(p,l,d,b,c);
        p.remove(b);
        show(p,l,d,c);
    }
}
