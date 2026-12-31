import java.awt.*;
import javax.swing.*;
import static java.awt.Component.BaselineResizeBehavior.*;

public class SwingGroupBaseline {
    static class Cell extends JComponent {
        final int base;
        final BaselineResizeBehavior behavior;
        Cell(int b,BaselineResizeBehavior r){base=b;behavior=r;}
        public int getBaseline(int w,int h){return behavior==CONSTANT_DESCENT?h-10+base:base;}
        public BaselineResizeBehavior getBaselineResizeBehavior(){return behavior;}
        public Dimension getMinimumSize(){return new Dimension(10,7);}
        public Dimension getPreferredSize(){return new Dimension(10,10);}
        public Dimension getMaximumSize(){return new Dimension(10,20);}
    }
    static void baseline(boolean top, boolean infer){
        JPanel p=new JPanel();
        GroupLayout l=new GroupLayout(p);
        p.setLayout(l);
        p.setSize(20,15);
        Cell a=new Cell(5,top?CONSTANT_ASCENT:CONSTANT_DESCENT), b=new Cell(7,OTHER);
        l.setHorizontalGroup(l.createSequentialGroup().addComponent(a).addComponent(b));
        GroupLayout.ParallelGroup group = infer ? l.createParallelGroup(GroupLayout.Alignment.BASELINE)
            : l.createBaselineGroup(true,top);
        l.setVerticalGroup(group.addComponent(a).addComponent(b));
        SwingGroups.show(p,l,a,b);
    }
    public static void main(String[] args){
        baseline(true,false);
        baseline(false,false);
        baseline(false,true);
        JPanel p=new JPanel();
        GroupLayout l=new GroupLayout(p);
        GroupLayout.SequentialGroup group=l.createSequentialGroup();
        try{group.addGap(-1,2,3);}catch(IllegalArgumentException e){System.out.println(e.getMessage());}
        try{group.addGap(1,-1,3);}catch(IllegalArgumentException e){System.out.println(e.getMessage());}
        try{group.addComponent(p,3,2,4);}catch(IllegalArgumentException e){System.out.println(e.getMessage());}
        try{group.addPreferredGap(LayoutStyle.ComponentPlacement.INDENT);}catch(IllegalArgumentException e){System.out.println(e.getMessage());}
        try{l.setHorizontalGroup(null);}catch(IllegalArgumentException e){System.out.println(e.getMessage());}
        try{l.preferredLayoutSize(new JPanel());}catch(IllegalArgumentException e){System.out.println(e.getMessage());}
        l.setHorizontalGroup(group.addComponent(new JPanel()));
        try{l.preferredLayoutSize(p);}catch(IllegalStateException e){System.out.println("missing axis");}
    }
}
