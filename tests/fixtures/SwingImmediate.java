import java.awt.*;
import javax.swing.*;

public class SwingImmediate {
    static class Root extends JComponent {
        boolean capture;
        boolean origin;
        public void repaint(int x,int y,int w,int h) {
            if (capture) System.out.println("paint "+x+","+y+","+w+","+h);
        }
        public void paintImmediately(int x,int y,int w,int h) {
            if (capture) System.out.println("now "+x+","+y+","+w+","+h);
        }
        public void revalidate() { if (capture) System.out.println("layout root"); }
        protected boolean isPaintingOrigin() {return origin;}
    }
    static class Child extends JComponent {
        public boolean isValidateRoot() {return true;}
        public boolean isShowing() {return isVisible();}
        public void revalidate() {if (getParent()!=null) System.out.println("layout child");}
    }
    public static void main(String[] args) {
        Root root=new Root();
        Child child=new Child();
        root.add(child);
        child.setBounds(10,15,30,45);
        root.capture=true;
        root.origin=true;
        child.paintImmediately(new Rectangle(2,3,4,5));
        child.setVisible(false);
        child.setVisible(false);
        child.paintImmediately(5,6,7,8);
        child.setVisible(true);
        child.setVisible(true);
        child.paintImmediately(1,2,3,4);
    }
}
