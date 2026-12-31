import java.awt.ComponentOrientation;
import java.awt.event.ActionEvent;
import java.beans.PropertyChangeListener;
import javax.swing.*;
public class SwingMenuFactory {
    static class Menu extends JMenu {
        protected WinListener createWinListener(JPopupMenu p) {
            System.out.println("attach/"+(p.getInvoker()==this));
            return super.createWinListener(p);
        }
        protected JMenuItem createActionComponent(Action a) {
            System.out.println("item/"+a.getValue(Action.NAME));
            return super.createActionComponent(a);
        }
        protected PropertyChangeListener createActionChangeListener(JMenuItem item) {
            System.out.println("listener/"+item.getText());
            return super.createActionChangeListener(item);
        }
        void close() { popupListener.windowClosing(null); }
    }
    public static void main(String[] args){
        Menu menu=new Menu();
        Action action=new AbstractAction("file"){
            public void actionPerformed(ActionEvent e){}
        };
        JMenuItem item=menu.add(action);
        action.putValue(Action.NAME,"folder");
        System.out.println(item.getText()+"/"+(item.getAction()==action));
        menu.setSelected(true);
        menu.close();
        System.out.println(menu.isSelected());
        menu.setComponentOrientation(ComponentOrientation.RIGHT_TO_LEFT);
        System.out.println(menu.getPopupMenu().getComponentOrientation().isLeftToRight());
        menu.applyComponentOrientation(ComponentOrientation.RIGHT_TO_LEFT);
        System.out.println(item.getComponentOrientation().isLeftToRight());
        menu.applyComponentOrientation(ComponentOrientation.LEFT_TO_RIGHT);
        System.out.println(item.getComponentOrientation().isLeftToRight());
    }
}
