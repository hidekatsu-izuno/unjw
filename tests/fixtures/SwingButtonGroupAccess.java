import javax.swing.*;
import javax.accessibility.*;

public class SwingButtonGroupAccess {
    public static void main(String[] args) {
        JRadioButton a = new JRadioButton("Open"), b = new JRadioButton("Close");
        ButtonGroup g = new ButtonGroup();
        g.add(a);
        g.add(b);
        AccessibleContext c = a.getAccessibleContext();
        AccessibleRelationSet set = c.getAccessibleRelationSet();
        Object[] members = set.get(AccessibleRelation.MEMBER_OF).getTarget();
        System.out.println(members.length + "/" + (members[0] == a) + "/" + (members[1] == b));
        g.remove(b);
        System.out.println(c.getAccessibleRelationSet().get(AccessibleRelation.MEMBER_OF).getTarget().length);
        AccessibleExtendedComponent view = (AccessibleExtendedComponent)c;
        System.out.println(view.getAccessibleKeyBinding() == null);
        a.setMnemonic('o');
        AccessibleKeyBinding binding = view.getAccessibleKeyBinding();
        System.out.println(binding.getAccessibleKeyBindingCount() + "/" +
                ((KeyStroke)binding.getAccessibleKeyBinding(0)).getKeyCode());
        System.out.println(((AccessibleText)c).getCharCount() + "/" + (c.getAccessibleText()==null));
    }
}
