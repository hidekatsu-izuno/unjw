import javax.swing.*;
import javax.swing.event.*;
import javax.swing.plaf.PopupMenuUI;

public class SwingPopupLifecycle implements PopupMenuListener {
    static final String CANCEL="JPopupMenu.firePopupMenuCanceled";
    static class Overlay extends Popup {
        public void show(){System.out.println("show");}
        public void hide(){System.out.println("hide");}
    }
    static class Delegate extends PopupMenuUI {
        public Popup getPopup(JPopupMenu menu,int x,int y) {
            System.out.println("new/"+x+"/"+y);
            return new Overlay();
        }
    }
    void log(PopupMenuEvent e,String event) {
        JPopupMenu menu=(JPopupMenu)e.getSource();
        System.out.println(event+"/"+menu.isVisible()+"/"+menu.getSelectionModel().getSelectedIndex());
    }
    public void popupMenuWillBecomeVisible(PopupMenuEvent e){log(e,"visible");}
    public void popupMenuWillBecomeInvisible(PopupMenuEvent e){log(e,"invisible");}
    public void popupMenuCanceled(PopupMenuEvent e){log(e,"cancel");}
    public static void main(String[] args) {
        JPopupMenu menu=new JPopupMenu();
        menu.setUI(new Delegate());
        menu.addPopupMenuListener(new SwingPopupLifecycle());
        menu.addPropertyChangeListener(e->{
            if ("visible".equals(e.getPropertyName()))
                System.out.println("prop/"+e.getOldValue()+"/"+e.getNewValue());
        });
        menu.show(null,10,20);
        menu.setVisible(true);
        menu.setLocation(10,20);
        menu.setLocation(30,40);
        menu.getSelectionModel().setSelectedIndex(1);
        menu.putClientProperty(CANCEL,Boolean.TRUE);
        menu.setVisible(false);
        menu.setVisible(false);
        System.out.println(menu.getClientProperty(CANCEL));
        JMenu m=new JMenu();
        m.setMenuLocation(1,2);
        m.setPopupMenuVisible(true);
        System.out.println(m.isPopupMenuVisible());
    }
}
