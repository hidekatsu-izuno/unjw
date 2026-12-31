import javax.swing.*;
import javax.accessibility.*;

public class SwingAccessibleList {
    public static void main(String[] args){
        JList<String> list=new JList<>(new String[]{"first","second","third"});
        list.setFixedCellWidth(30);
        list.setFixedCellHeight(12);
        list.setSize(90,50);
        AccessibleContext context=list.getAccessibleContext();
        System.out.println(context.getAccessibleRole()==AccessibleRole.LIST);
        System.out.println(context.getAccessibleChildrenCount()+"/"+context.getAccessibleStateSet().contains(AccessibleState.MULTISELECTABLE));
        AccessibleSelection sel=context.getAccessibleSelection();
        sel.addAccessibleSelection(1);
        System.out.println(sel.getAccessibleSelectionCount()+"/"+sel.isAccessibleChildSelected(1));
        AccessibleContext child=sel.getAccessibleSelection(0).getAccessibleContext();
        System.out.println(child.getAccessibleIndexInParent()+"/"+(child.getAccessibleParent()==list));
        System.out.println(child.getAccessibleName()+"/"+(child.getAccessibleRole()==AccessibleRole.LABEL));
        AccessibleStateSet state=child.getAccessibleStateSet();
        System.out.println(state.contains(AccessibleState.SELECTABLE)+"/"+state.contains(AccessibleState.SELECTED)+"/"+state.contains(AccessibleState.TRANSIENT));
        System.out.println(child.getAccessibleComponent().getBounds().y);
        sel.selectAllAccessibleSelection();
        System.out.println(sel.getAccessibleSelectionCount());
        sel.clearAccessibleSelection();
        System.out.println(sel.getAccessibleSelection(0)==null);
        AccessibleAction action=child.getAccessibleAction();
        System.out.println(action.getAccessibleActionCount()+"/"+action.doAccessibleAction(0)+"/"+list.getSelectedIndex());
        list.setSelectionMode(ListSelectionModel.SINGLE_SELECTION);
        System.out.println(context.getAccessibleStateSet().contains(AccessibleState.MULTISELECTABLE));
    }
}
