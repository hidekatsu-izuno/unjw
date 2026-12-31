import java.awt.Dimension;
import javax.swing.*;
import javax.swing.plaf.PopupMenuUI;

public class SwingMenuPack {
    static class PopupView extends Popup {
        public void show(){System.out.println("show");}
        public void hide(){System.out.println("hide");}
    }
    static class Delegate extends PopupMenuUI {
        public Popup getPopup(JPopupMenu menu,int x,int y){return new PopupView();}
    }
    static class Menu extends JPopupMenu {
        public void validate(){System.out.println("validate");}
    }
    public static void main(String[] args) {
        boolean initial=JPopupMenu.getDefaultLightWeightPopupEnabled();
        Menu popup=new Menu();
        JPopupMenu.setDefaultLightWeightPopupEnabled(false);
        Menu second=new Menu();
        System.out.println(initial+"/"+popup.isLightWeightPopupEnabled()+"/"+second.isLightWeightPopupEnabled());
        JPopupMenu.setDefaultLightWeightPopupEnabled(initial);
        System.out.println(second.isLightWeightPopupEnabled());
        popup.setUI(new Delegate());
        popup.setPreferredSize(new Dimension(20,40));
        popup.setSize(20,40);
        popup.pack();
        popup.setVisible(true);
        popup.pack();
        popup.setPopupSize(20,40);
        popup.setPopupSize(40,40);
        popup.pack();
        popup.setVisible(false);
    }
}
