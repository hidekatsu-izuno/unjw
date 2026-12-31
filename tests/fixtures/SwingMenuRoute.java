import java.awt.*;
import java.awt.event.*;
import javax.swing.*;

public class SwingMenuRoute extends JPanel implements MenuElement {
    String label;
    boolean stop;
    boolean showing=true;
    MenuElement[] children;
    SwingMenuRoute(String s, MenuElement... items){ label=s;children=items; }
    public Component getComponent(){return this;}
    public MenuElement[] getSubElements(){return children;}
    public boolean isShowing(){return showing;}
    public void menuSelectionChanged(boolean selected){System.out.println(label+"/"+selected);}
    public void processMouseEvent(MouseEvent e,MenuElement[] path,MenuSelectionManager manager){}
    public void processKeyEvent(KeyEvent e,MenuElement[] path,MenuSelectionManager manager){
        System.out.println(label+"/"+path.length+"/"+(path[path.length-1]==this));
        if(stop)e.consume();
    }
    public static void main(String[] args){
        SwingMenuRoute a=new SwingMenuRoute("a"), b=new SwingMenuRoute("b"), c=new SwingMenuRoute("c");
        SwingMenuRoute sub=new SwingMenuRoute("sub",a,null,b,c);
        SwingMenuRoute top=new SwingMenuRoute("top",sub);
        MenuSelectionManager manager=new MenuSelectionManager();
        System.out.println(manager.isComponentPartOfCurrentMenu(a));
        manager.setSelectedPath(new MenuElement[]{top,sub});
        System.out.println(manager.isComponentPartOfCurrentMenu(c)+"/"+manager.isComponentPartOfCurrentMenu(new JPanel()));
        a.showing=false;
        b.setEnabled(false);
        manager.processKeyEvent(new KeyEvent(top,401,123,0,KeyEvent.VK_O,'o'));
        b.setEnabled(true);
        b.stop=true;
        KeyEvent key=new KeyEvent(top,401,234,0,KeyEvent.VK_R,'r');
        manager.processKeyEvent(key);
        System.out.println(key.isConsumed());
        manager.setSelectedPath(new MenuElement[]{top,null,a});
        System.out.println(manager.getSelectedPath().length);
        manager.clearSelectedPath();
    }
}
