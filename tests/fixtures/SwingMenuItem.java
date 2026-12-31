import java.awt.event.*;
import javax.swing.*;
import javax.swing.event.*;

public class SwingMenuItem implements MenuDragMouseListener, MenuKeyListener {
    final String name;
    SwingMenuItem(String name) { this.name=name; }
    void log(InputEvent e) { System.out.println(name+"/"+e.getID()+"/"+e.isConsumed()); }
    public void menuKeyPressed(MenuKeyEvent e) { log(e); e.consume(); }
    public void menuKeyReleased(MenuKeyEvent e) { log(e); }
    public void menuKeyTyped(MenuKeyEvent e) { log(e); }
    public void menuDragMouseEntered(MenuDragMouseEvent e) { log(e); }
    public void menuDragMouseExited(MenuDragMouseEvent e) { log(e); }
    public void menuDragMouseDragged(MenuDragMouseEvent e) { log(e); }
    public void menuDragMouseReleased(MenuDragMouseEvent e) { log(e); }

    public static void main(String[] args) {
        JMenuItem item=new JMenuItem("Open",KeyEvent.VK_O);
        System.out.println(item.getText()+"/"+item.getMnemonic()+"/"+item.getUIClassID());
        System.out.println(item.getUI().getClass().getName());
        System.out.println(item.isFocusable()+"/"+item.isFocusPainted()+"/"+item.isBorderPainted()+"/"+item.getHorizontalAlignment());
        System.out.println((item.getComponent()==item)+"/"+item.getSubElements().length);
        KeyStroke key=KeyStroke.getKeyStroke("ctrl O");
        item.setAccelerator(key);
        System.out.println(item.getAccelerator()==key);
        MenuSelectionManager manager=new MenuSelectionManager();
        MenuElement[] path={item};
        manager.setSelectedPath(path);
        System.out.println(item.isArmed());
        manager.clearSelectedPath();
        System.out.println(item.isArmed());
        SwingMenuItem a=new SwingMenuItem("a"), b=new SwingMenuItem("b");
        item.addMenuKeyListener(a);
        item.addMenuKeyListener(b);
        item.addMenuDragMouseListener(a);
        System.out.println(item.getMenuKeyListeners()[0]==b);
        KeyEvent e=new KeyEvent(item,KeyEvent.KEY_PRESSED,123,0,KeyEvent.VK_O,'o');
        item.processKeyEvent(e,path,manager);
        System.out.println(e.isConsumed());
        item.removeMenuKeyListener(a);
        item.processMenuKeyEvent(new MenuKeyEvent(item,KeyEvent.KEY_RELEASED,123,0,KeyEvent.VK_O,'o',path,manager));
        for(int id:new int[]{502,504,506,502,505,502}) {
            item.processMouseEvent(new MouseEvent(item,id,123,0,3,4,10,20,1,false,0),path,manager);
        }
        System.out.println(manager.getSelectedPath().length);
        item.removeMenuDragMouseListener(a);
        System.out.println(item.getMenuDragMouseListeners().length);
        item.setSize(10,20);
        item.addActionListener(event->System.out.println("clicked"));
        for (int x:new int[]{9,10}) {
            for (int id:new int[]{504,506,502}) {
                item.processMouseEvent(new MouseEvent(item,id,123,0,x,19,10,20,1,false,0),path,manager);
            }
            System.out.println(manager.getSelectedPath().length+"/"+item.isArmed());
        }
        JPopupMenu popup=new JPopupMenu();
        popup.addMenuKeyListener(b);
        KeyEvent popupKey=new KeyEvent(popup,KeyEvent.KEY_PRESSED,333,0,KeyEvent.VK_P,'p');
        popup.processKeyEvent(popupKey,new MenuElement[]{popup},manager);
        System.out.println(popupKey.isConsumed());
        popup.removeMenuKeyListener(b);
        for(MenuKeyListener listener:popup.getMenuKeyListeners()) {
            if(listener==b)throw new AssertionError();
        }
        item.setEnabled(false);
        item.setArmed(true);
        System.out.println(item.isArmed());
        UIManager.put("MenuItem.disabledAreNavigable",Boolean.TRUE);
        item.setArmed(true);
        item.getModel().setPressed(true);
        System.out.println(item.isArmed()+"/"+item.getModel().isPressed());
        item.setArmed(false);
        UIManager.put("MenuItem.disabledAreNavigable",null);
        item.setEnabled(true);
        item.updateUI();
        System.out.println(item.getMenuDragMouseListeners().length);
    }
}
