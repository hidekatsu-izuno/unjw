import java.awt.*;
import java.awt.event.*;
import javax.swing.*;

public class SwingMenuMouse extends JPanel implements MenuElement {
    final String name;
    final MenuElement[] elements;
    boolean showing=true;
    SwingMenuMouse(String name,MenuElement... children){
        super(null);
        this.name=name;
        elements=children;
    }
    public Component getComponent(){return this;}
    public MenuElement[] getSubElements(){return elements;}
    public boolean isShowing(){return showing;}
    public void menuSelectionChanged(boolean included){}
    public void processKeyEvent(KeyEvent event,MenuElement[] path,MenuSelectionManager manager){}
    public void processMouseEvent(MouseEvent event,MenuElement[] path,MenuSelectionManager manager){
        System.out.println(name+"/"+event.getID()+"/"+event.getX()+"/"+event.getY()+"/"+event.getXOnScreen()+"/"+event.getButton()+"/"+path.length);
    }
    public static void main(String[] args){
        SwingMenuMouse a=new SwingMenuMouse("a"),b=new SwingMenuMouse("b");
        SwingMenuMouse root=new SwingMenuMouse("root",a,null,b);
        root.setBounds(40,30,100,50);
        root.add(a);
        root.add(b);
        a.setBounds(5,5,20,15);
        b.setBounds(25,5,20,15);
        MenuSelectionManager manager=new MenuSelectionManager();
        manager.setSelectedPath(new MenuElement[]{root,a});
        for (int x:new int[]{4,5,24,25,44,45}){
            Point p=new Point(x,8);
            Component hit=manager.componentForPoint(root,p);
            System.out.println((hit==a?"a":hit==b?"b":"none")+"/"+p.x+"/"+p.y);
            MouseEvent e=new MouseEvent(root,MouseEvent.MOUSE_MOVED,42,0,x,8,300,400,0,false,0);
            manager.processMouseEvent(e);
            System.out.println(e.isConsumed());
        }
        b.showing=false;
        System.out.println(manager.componentForPoint(root,new Point(29,6))==null);
    }
}
