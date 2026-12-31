import javax.accessibility.*;
import javax.swing.*;
public class SwingAccessibleLabel {
    public static void main(String[] args) {
        JLabel l=new JLabel("Menu");
        l.setDisplayedMnemonic('m');
        AccessibleContext ac=l.getAccessibleContext();
        System.out.println(ac.getAccessibleName()+"/"+(ac.getAccessibleRole()==AccessibleRole.LABEL));
        System.out.println(ac.getAccessibleText()==null);
        AccessibleExtendedComponent ext=(AccessibleExtendedComponent)ac.getAccessibleComponent();
        AccessibleKeyBinding key=ext.getAccessibleKeyBinding();
        KeyStroke stroke=(KeyStroke)key.getAccessibleKeyBinding(0);
        System.out.println(key.getAccessibleKeyBindingCount()+"/"+stroke.getKeyCode()+"/"+stroke.getModifiers());
        try {key.getAccessibleKeyBinding(1);}catch(IllegalArgumentException e){System.out.println("index");}
        l.putClientProperty(AccessibleContext.ACCESSIBLE_NAME_PROPERTY,"client");
        System.out.println(ac.getAccessibleName());
        ac.setAccessibleName("custom");
        System.out.println(ac.getAccessibleName());
        JPanel a=new JPanel(), b=new JPanel();
        l.setLabelFor(a);
        AccessibleRelationSet labels=ac.getAccessibleRelationSet();
        AccessibleRelationSet origins=a.getAccessibleContext().getAccessibleRelationSet();
        System.out.println(labels.get(AccessibleRelation.LABEL_FOR).getTarget()[0]==a);
        System.out.println(origins.get(AccessibleRelation.LABELED_BY).getTarget()[0]==l);
        System.out.println(a.getAccessibleContext().getAccessibleName());
        l.setLabelFor(b);
        System.out.println(labels.size()+"/"+origins.size());
        System.out.println(ac.getAccessibleRelationSet().get(AccessibleRelation.LABEL_FOR).getTarget()[0]==b);
        ImageIcon icon=new ImageIcon();
        JLabel picture=new JLabel(icon);
        AccessibleContext image=picture.getAccessibleContext();
        System.out.println(image.getAccessibleRole()==AccessibleRole.ICON);
        System.out.println(image.getAccessibleIcon()[0]==icon.getAccessibleContext());
    }
}
