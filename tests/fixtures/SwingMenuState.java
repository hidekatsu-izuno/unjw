import javax.accessibility.*;
import javax.swing.*;
import java.beans.*;

public class SwingMenuState {
    static String state(Object value){
        if(value==null)return "null";
        if(value==AccessibleState.FOCUSED)return "focus";
        if(value==AccessibleState.CHECKED)return "check";
        if(value==AccessibleState.ARMED)return "armed";
        if(value==AccessibleState.PRESSED)return "pressed";
        if(value==AccessibleState.VISIBLE)return "visible";
        return String.valueOf(value);
    }
    static void log(PropertyChangeEvent event){
        System.out.println(event.getPropertyName()+"/"+state(event.getOldValue())+"/"+state(event.getNewValue()));
    }
    public static void main(String[] args){
        JMenuItem item=new JMenuItem("Save");
        item.getAccessibleContext().addPropertyChangeListener(SwingMenuState::log);
        MenuSelectionManager manager=MenuSelectionManager.defaultManager();
        manager.setSelectedPath(new MenuElement[]{item});
        item.getModel().setPressed(true);
        item.setSelected(true);
        manager.clearSelectedPath();
        item.getModel().setPressed(false);
        item.setSelected(false);
        JPopupMenu popup=new JPopupMenu();
        popup.getAccessibleContext().addPropertyChangeListener(SwingMenuState::log);
        popup.setVisible(true);
        popup.setVisible(false);
    }
}
