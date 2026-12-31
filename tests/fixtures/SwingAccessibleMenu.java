import javax.accessibility.*;
import javax.swing.*;

public class SwingAccessibleMenu {
    static void role(Accessible c, AccessibleRole role){
        System.out.println(c.getAccessibleContext().getAccessibleRole()==role);
    }
    public static void main(String[] args) {
        JMenuBar bar=new JMenuBar();
        JMenu file=bar.add(new JMenu("File"));
        JMenu recent=new JMenu("Recent");
        JMenuItem item=file.add("Open");
        file.addSeparator();
        file.add(recent);
        recent.add("document");
        role(bar,AccessibleRole.MENU_BAR);
        role(item,AccessibleRole.MENU_ITEM);
        role(file,AccessibleRole.MENU);
        role(new JRadioButtonMenuItem(),AccessibleRole.RADIO_BUTTON);
        role(new JCheckBoxMenuItem(),AccessibleRole.CHECK_BOX);
        AccessibleContext context=file.getAccessibleContext();
        System.out.println(context.getAccessibleName()+"/"+context.getAccessibleChildrenCount());
        System.out.println((context.getAccessibleChild(0)==item)+"/"+(context.getAccessibleChild(2)==recent));
        AccessibleSelection top=bar.getAccessibleContext().getAccessibleSelection();
        AccessibleSelection children=context.getAccessibleSelection();
        MenuSelectionManager manager=MenuSelectionManager.defaultManager();
        top.addAccessibleSelection(0);
        System.out.println(top.getAccessibleSelectionCount()+"/"+(top.getAccessibleSelection(0)==file));
        System.out.println(manager.getSelectedPath().length+"/"+children.getAccessibleSelectionCount());
        children.addAccessibleSelection(2);
        System.out.println(children.isAccessibleChildSelected(2)+"/"+(children.getAccessibleSelection(0)==recent));
        System.out.println(manager.getSelectedPath().length+"/"+children.getAccessibleSelectionCount());
        children.removeAccessibleSelection(2);
        System.out.println(manager.getSelectedPath().length);
        recent.doClick(0);
        System.out.println(manager.getSelectedPath().length);
        children.clearAccessibleSelection();
        System.out.println(manager.getSelectedPath().length);
        top.clearAccessibleSelection();
        System.out.println(manager.getSelectedPath().length+"/"+top.getAccessibleSelectionCount());
    }
}
