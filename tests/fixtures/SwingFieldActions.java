import javax.swing.*;
import javax.swing.text.*;
import java.awt.*;
import java.awt.event.*;

public class SwingFieldActions {
    static class Field extends JTextField {
        Field(){super("line",7);}
        protected int getColumnWidth(){return 9;}
        protected Document createDefaultModel(){return new PlainDocument();}
    }
    public static void main(String[] args){
        Field f = new Field();
        f.setBorder(BorderFactory.createEmptyBorder(1,3,1,4));
        System.out.println(f.getPreferredSize().width);
        f.setText("two\nlines");
        ActionListener one=e->System.out.println((e.getSource()==f)+"/"+e.getID()+"/"+e.getActionCommand());
        f.addActionListener(one);
        f.addActionListener(e->System.out.println("second/"+e.getActionCommand()));
        System.out.println(f.getActionListeners().length);
        f.postActionEvent();
        f.setActionCommand("save");
        f.postActionEvent();
        f.removeActionListener(one);
        f.setActionCommand(null);
        f.setText("last");
        f.postActionEvent();
        BoundedRangeModel model=f.getHorizontalVisibility();
        model.setRangeProperties(10,20,0,90,false);
        for(int x:new int[]{6,-3,24,7}){
            f.scrollRectToVisible(new Rectangle(x,0,5,4));
            System.out.println(f.getScrollOffset());
        }
        System.out.println(f.isValidateRoot());
        JViewport v=new JViewport();
        v.setView(f);
        System.out.println(f.isValidateRoot());
    }
}
