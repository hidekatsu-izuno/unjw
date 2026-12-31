import java.awt.*;
import javax.swing.*;
import static javax.swing.LayoutStyle.ComponentPlacement.*;

public class SwingGroupGaps {
    static class Style extends LayoutStyle {
        public int getPreferredGap(JComponent a,JComponent b,ComponentPlacement type,int direction,Container host) {
            return type==RELATED ? 7 : 11;
        }
        public int getContainerGap(JComponent a,int direction,Container host) {
            return 9;
        }
    }
    static void test(int mode){
        JPanel p=new JPanel();
        GroupLayout l=new GroupLayout(p);
        p.setLayout(l);
        Style style=new Style();
        System.out.println(l.getLayoutStyle()==null);
        l.setLayoutStyle(style);
        System.out.println(l.getLayoutStyle()==style);
        JPanel a=SwingGroups.part(13,11),b=SwingGroups.part(17,15);
        GroupLayout.SequentialGroup x=l.createSequentialGroup();
        if(mode==0){
            l.setAutoCreateGaps(true);
            l.setAutoCreateContainerGaps(true);
            x.addComponent(a).addComponent(b);
        }else if(mode==1){
            x.addContainerGap().addComponent(a).addPreferredGap(UNRELATED).addComponent(b).addContainerGap();
        }else{
            x.addComponent(a).addPreferredGap(a,b,RELATED,10,15).addComponent(b);
        }
        l.setHorizontalGroup(x);
        l.setVerticalGroup(l.createParallelGroup().addComponent(a).addComponent(b));
        p.setSize(l.preferredLayoutSize(p));
        SwingGroups.show(p,l,a,b);
    }
    public static void main(String[] args){
        test(0);test(1);test(2);
    }
}
