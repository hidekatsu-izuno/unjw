import javax.swing.*;
import java.awt.event.ActionEvent;

public class SwingMenuToggle {
    static void show(JMenuItem m) {
        System.out.println(m.getText()+"/"+m.getUIClassID()+"/"+m.getUI().getClass().getName());
        System.out.println(m.isSelected()+"/"+m.isFocusable()+"/"+(m.getModel() instanceof JToggleButton.ToggleButtonModel));
    }
    public static void main(String[] args) {
        JCheckBoxMenuItem c=new JCheckBoxMenuItem("Check",true);
        show(c);
        System.out.println(c.getState()+"/"+c.getSelectedObjects()[0]);
        c.setState(false);
        System.out.println(c.isSelected()+"/"+(c.getSelectedObjects()==null));
        c.doClick(0);
        System.out.println(c.getState());
        JRadioButtonMenuItem r=new JRadioButtonMenuItem("Radio",true);
        show(r);
        JRadioButtonMenuItem other=new JRadioButtonMenuItem("Other");
        ButtonGroup group=new ButtonGroup();
        group.add(r);
        group.add(other);
        other.doClick(0);
        System.out.println(r.isSelected()+"/"+other.isSelected());
        Action action=new AbstractAction("Run") {
            public void actionPerformed(ActionEvent e) {}
        };
        action.putValue(Action.SELECTED_KEY,Boolean.TRUE);
        KeyStroke stroke=KeyStroke.getKeyStroke("ctrl R");
        action.putValue(Action.ACCELERATOR_KEY,stroke);
        Icon small=new ImageIcon(), large=new ImageIcon();
        action.putValue(Action.SMALL_ICON,small);
        action.putValue(Action.LARGE_ICON_KEY,large);
        JCheckBoxMenuItem bound=new JCheckBoxMenuItem(action);
        System.out.println(bound.getText()+"/"+bound.getState());
        System.out.println((bound.getIcon()==small)+"/"+(bound.getAccelerator()==stroke));
        action.putValue(Action.ACCELERATOR_KEY,null);
        action.putValue(Action.LARGE_ICON_KEY,new ImageIcon());
        System.out.println((bound.getIcon()==small)+"/"+(bound.getAccelerator()==null));
        bound.setState(false);
        System.out.println(action.getValue(Action.SELECTED_KEY));
        action.putValue(Action.SELECTED_KEY,Boolean.TRUE);
        System.out.println(bound.getState());
    }
}
