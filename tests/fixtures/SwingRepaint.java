import java.awt.*;
import javax.swing.*;

public class SwingRepaint {
    static class View extends JComponent {}
    static class Recorder extends RepaintManager {
        int count;
        public void addDirtyRegion(JComponent c,int x,int y,int w,int h) {
            count++;
            System.out.println(x+"/"+y+"/"+w+"/"+h);
            super.addDirtyRegion(c,x,y,w,h);
        }
        public void addInvalidComponent(JComponent c) {
            System.out.println("validate");
            super.addInvalidComponent(c);
        }
    }
    public static void main(String[] args) {
        View v = new View();
        v.setSize(30,20);
        RepaintManager saved=RepaintManager.currentManager(v);
        Recorder r=new Recorder();
        RepaintManager.setCurrentManager(r);
        System.out.println(RepaintManager.currentManager((Component)v)==r);
        System.out.println(r.isDoubleBufferingEnabled());
        r.setDoubleBufferingEnabled(false);
        System.out.println(r.isDoubleBufferingEnabled());
        Dimension dim=new Dimension(133,222);
        r.setDoubleBufferMaximumSize(dim);
        System.out.println(r.getDoubleBufferMaximumSize()==dim);
        r.setDoubleBufferMaximumSize(null);
        System.out.println(r.getDoubleBufferMaximumSize().width);
        v.repaint(new Rectangle(1,2,3,4));
        v.repaint(100L,5,6,7,8);
        r.markCompletelyDirty(v);
        System.out.println(r.count+"/"+r.isCompletelyDirty(v));
        Rectangle rect=r.getDirtyRegion(v);
        rect.width=42;
        System.out.println(r.getDirtyRegion(v).width);
        r.markCompletelyClean(v);
        r.addInvalidComponent(v);
        r.removeInvalidComponent(v);
        r.validateInvalidComponents();
        r.paintDirtyRegions();
        RepaintManager.setCurrentManager(null);
        System.out.println(RepaintManager.currentManager(v)!=r);
        RepaintManager.setCurrentManager(saved);
    }
}
