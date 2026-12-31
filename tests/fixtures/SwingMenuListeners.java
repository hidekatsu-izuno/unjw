import javax.swing.*;
import javax.swing.event.*;

public class SwingMenuListeners implements MenuListener, PopupMenuListener {
    final String name;
    MenuEvent first;
    PopupMenuEvent previous;
    SwingMenuListeners(String name) {this.name=name;}
    void menu(MenuEvent e,String op) {
        if(first==null)first=e;
        System.out.println(name+"/"+op+"/"+(e==first)+"/"+(e.getSource() instanceof JMenu));
    }
    public void menuSelected(MenuEvent e){menu(e,"selected");}
    public void menuDeselected(MenuEvent e){menu(e,"deselected");}
    public void menuCanceled(MenuEvent e){menu(e,"canceled");}
    void popup(PopupMenuEvent e,String op){
        System.out.println(name+"/"+op+"/"+(e!=previous)+"/"+(e.getSource() instanceof JPopupMenu));
        previous=e;
    }
    public void popupMenuWillBecomeVisible(PopupMenuEvent e){popup(e,"visible");}
    public void popupMenuWillBecomeInvisible(PopupMenuEvent e){popup(e,"invisible");}
    public void popupMenuCanceled(PopupMenuEvent e){popup(e,"canceled");}
    static class Menu extends JMenu {void cancel(){fireMenuCanceled();}}
    static class Popup extends JPopupMenu {
        void fire(){firePopupMenuWillBecomeVisible();firePopupMenuCanceled();firePopupMenuWillBecomeInvisible();}
    }
    public static void main(String[] args){
        Menu m=new Menu();
        SwingMenuListeners a=new SwingMenuListeners("a"), b=new SwingMenuListeners("b");
        m.addMenuListener(a);
        m.addMenuListener(b);
        System.out.println(m.getMenuListeners()[0]==b);
        ButtonModel old=m.getModel();
        old.setSelected(true);
        old.setArmed(true);
        old.setSelected(false);
        m.setModel(new DefaultButtonModel());
        System.out.println("first replacement");
        old.setSelected(true);
        ButtonModel second=m.getModel();
        m.setModel(new DefaultButtonModel());
        System.out.println("second replacement");
        second.setSelected(true);
        System.out.println("current model");
        m.removeMenuListener(a);
        m.setSelected(true);
        m.cancel();
        Popup popup=new Popup();
        popup.addPopupMenuListener(a);
        popup.addPopupMenuListener(b);
        popup.removePopupMenuListener(a);
        System.out.println(popup.getPopupMenuListeners()[0]==b);
        popup.fire();
    }
}
