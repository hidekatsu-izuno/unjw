import java.awt.Component;
import java.awt.event.*;
import javax.swing.*;
import javax.swing.event.*;

public class SwingMenus implements MenuElement {
    final String name;
    SwingMenus(String name) {this.name = name;}
    public void menuSelectionChanged(boolean included) { System.out.println(name + " " + included); }
    public MenuElement[] getSubElements(){return new MenuElement[0];}
    public Component getComponent(){return null;}
    public void processMouseEvent(MouseEvent e, MenuElement[] path, MenuSelectionManager m){}
    public void processKeyEvent(KeyEvent e, MenuElement[] path, MenuSelectionManager m){}
    public static void main(String[] args) {
        MenuSelectionManager m = MenuSelectionManager.defaultManager();
        System.out.println(m == MenuSelectionManager.defaultManager());
        MenuElement a = new SwingMenus("a"), b = new SwingMenus("b"), c = new SwingMenus("c");
        MenuElement[] path = {a,b};
        ChangeListener listener = e -> System.out.println("size " + m.getSelectedPath().length);
        m.addChangeListener(listener);
        m.setSelectedPath(path);
        m.getSelectedPath()[0]=null;
        m.setSelectedPath(new MenuElement[]{a,null,c});
        m.setSelectedPath(new MenuElement[]{a,c});
        m.clearSelectedPath();
        m.clearSelectedPath();
        m.removeChangeListener(listener);
        m.setSelectedPath(path);
        m.setSelectedPath(null);
        JLabel label = new JLabel();
        MenuKeyEvent key = new MenuKeyEvent(label, KeyEvent.KEY_PRESSED, 42L, 0, KeyEvent.VK_A, 'a', path, m);
        System.out.println(key.getKeyCode() + " " + key.getKeyChar() + " " + (key.getMenuSelectionManager()==m) + " " + (key.getPath()==path));
        MenuDragMouseEvent mouse = new MenuDragMouseEvent(label,MouseEvent.MOUSE_DRAGGED,43L,0,3,4,13,14,1,false,path,m);
        System.out.println(mouse.getX() + "/" + mouse.getY() + "/" + mouse.getXOnScreen() + " " + (mouse.getPath()==path));
        MouseInputListener adapter=new MouseInputAdapter(){};
        adapter.mouseDragged(mouse);
    }
}
