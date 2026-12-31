import java.awt.Component;
import java.awt.event.MouseEvent;
import javax.swing.*;
import javax.swing.plaf.*;
import javax.swing.plaf.multi.MultiPopupMenuUI;
public class SwingPopup {
    static class Overlay extends Popup {
        public void show() { System.out.println("show"); }
        public void hide() { System.out.println("hide"); }
    }
    static class Factory extends PopupFactory {
        public Popup getPopup(Component owner, Component contents, int x, int y) {
            System.out.println((owner == invoker) + " " + (contents == menu) + " " + x + " " + y);
            return new Overlay();
        }
    }
    static class Group extends MultiPopupMenuUI {
        void append(PopupMenuUI ui) { uis.addElement(ui); }
    }
    static JPanel invoker;
    static JPopupMenu menu;
    public static void main(String[] args) throws Exception {
        invoker = new JPanel();
        menu = new JPopupMenu("items");
        System.out.println(menu.getLabel() + " " + menu.isLightWeightPopupEnabled() + " " + menu.isBorderPainted());
        menu.setLabel("menu");
        menu.setInvoker(invoker);
        menu.setLightWeightPopupEnabled(false);
        menu.setBorderPainted(false);
        System.out.println(menu.getLabel() + " " + menu.isLightWeightPopupEnabled() + " " + menu.isBorderPainted());
        System.out.println((menu.getComponent() == menu) + " " + (menu.getInvoker() == invoker));
        for (UIManager.LookAndFeelInfo info : UIManager.getInstalledLookAndFeels()) {
            UIManager.setLookAndFeel(info.getClassName());
            menu.updateUI();
            for(int id : new int[]{MouseEvent.MOUSE_PRESSED, MouseEvent.MOUSE_RELEASED}) {
                System.out.println(menu.isPopupTrigger(new MouseEvent(invoker,id,17,4,1,1,1,false)));
            }
            System.out.println(menu.getUIClassID() + " " + menu.getUI().getClass().getName());
        }
        PopupFactory saved = PopupFactory.getSharedInstance();
        try { PopupFactory.setSharedInstance(null); }
        catch (IllegalArgumentException e) { System.out.println(e.getMessage()); }
        try { saved.getPopup(null,null,0,0); }
        catch (IllegalArgumentException e) { System.out.println(e.getMessage()); }
        PopupFactory.setSharedInstance(new Factory());
        try {
            Group group = new Group();
            group.append(new PopupMenuUI() {
                public boolean isPopupTrigger(MouseEvent e) { System.out.println("first");return false; }
            });
            group.append(new PopupMenuUI() {
                public boolean isPopupTrigger(MouseEvent e) { System.out.println("second");return true; }
                public Popup getPopup(JPopupMenu popup, int x, int y) {
                    System.out.println("second popup");return null;
                }
            });
            System.out.println(group.isPopupTrigger(null));
            Popup popup = group.getPopup(menu, -7, 91);
            popup.show();
            popup.hide();
        } finally {
            PopupFactory.setSharedInstance(saved);
        }
        System.out.println(PopupFactory.getSharedInstance() == saved);
    }
}
