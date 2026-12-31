import java.awt.*;
import java.awt.event.*;
import javax.swing.*;
import javax.swing.border.EmptyBorder;
public class SwingHierarchy {
    static class View extends JComponent {}
    static void show(Point p) {System.out.println(p.x + "/" + p.y);}
    static void show(Rectangle r) {System.out.println(r.x + "/" + r.y + "/" + r.width + "/" + r.height);}
    static void mouse(MouseEvent e) {
        System.out.println(SwingUtilities.isLeftMouseButton(e) + "/" +
            SwingUtilities.isMiddleMouseButton(e) + "/" + SwingUtilities.isRightMouseButton(e));
    }
    public static void main(String[] args) {
        View parent = new View(), other = new View(), child = new View();
        Container middle = new Container();
        parent.setName("root");
        middle.setName("middle");
        parent.setBounds(3,5,80,90);
        middle.setBounds(6,7,14,15);
        child.setBounds(-1,8,9,7);
        other.setBounds(22,9,10,11);
        parent.add(middle);
        middle.add(child);
        parent.add(other);
        System.out.println(SwingUtilities.getAncestorNamed("middle",child)==middle);
        System.out.println(SwingUtilities.getAncestorOfClass(View.class,child)==parent);
        System.out.println(SwingUtilities.getAncestorOfClass(null,child)==null);
        System.out.println(SwingUtilities.isDescendingFrom(child,parent));
        System.out.println(SwingUtilities.isDescendingFrom(parent,child));
        System.out.println(SwingUtilities.isDescendingFrom(child,child));
        System.out.println(SwingUtilities.getRoot(child)==null && SwingUtilities.windowForComponent(child)==null);
        Point p = new Point(1,2);
        show(SwingUtilities.convertPoint(child,p,other));
        show(SwingUtilities.convertPoint(other,9,10,child));
        System.out.println(SwingUtilities.convertPoint(null,p,null)==p);
        SwingUtilities.convertPointToScreen(p,child);
        show(p);
        SwingUtilities.convertPointFromScreen(p,child);
        show(p);
        try { SwingUtilities.convertPoint(child,p,null); }
        catch(Error e){System.out.println(e.getMessage());}
        Rectangle r = new Rectangle(4,5,6,7);
        show(SwingUtilities.convertRectangle(child,r,other));
        show(SwingUtilities.getLocalBounds(child));
        child.setBorder(new EmptyBorder(1,2,3,4));
        System.out.println(SwingUtilities.calculateInnerArea(child,r)==r);
        show(r);
        show(SwingUtilities.calculateInnerArea(child,null));
        mouse(new MouseEvent(child,MouseEvent.MOUSE_CLICKED,0,0,1,1,1,false,MouseEvent.BUTTON3));
        mouse(new MouseEvent(child,MouseEvent.MOUSE_DRAGGED,0,InputEvent.BUTTON1_DOWN_MASK,1,1,1,false,0));
        mouse(new MouseEvent(child,MouseEvent.MOUSE_PRESSED,0,0,1,1,1,false,MouseEvent.BUTTON2));
        FontMetrics metrics=child.getFontMetrics(new Font("Dialog",Font.PLAIN,12));
        System.out.println(SwingUtilities.computeStringWidth(metrics,"text")==metrics.stringWidth("text"));
    }
}
