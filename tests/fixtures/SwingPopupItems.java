import java.awt.*;
import java.awt.event.*;
import javax.swing.*;

public class SwingPopupItems {
    static class Popup extends JPopupMenu {
        public void remove(int index) {
            System.out.println("remove/"+index);
            super.remove(index);
        }
    }
    public static void main(String[] args) {
        Popup p=new Popup();
        System.out.println(p.isFocusCycleRoot()+"/"+p.getFocusTraversalKeysEnabled());
        System.out.println(p.getSelectionModel().getSelectedIndex()+"/"+p.getMargin().left);
        JMenuItem a=p.add("Open");
        p.addSeparator();
        JMenuItem c=p.add(new JMenuItem("Close"));
        JMenuItem b=new JMenuItem("Save");
        p.insert(b,1);
        System.out.println(p.getComponentCount()+"/"+p.getComponentIndex(c)+"/"+(p.getComponent(1)==b));
        System.out.println(((JComponent)p.getComponent(2)).getUIClassID());
        System.out.println(p.getSubElements().length+"/"+(p.getSubElements()[0]==a));
        p.setSelected(b);
        System.out.println(p.getSelectionModel().getSelectedIndex());
        p.insert(new JPanel(),100);
        System.out.println(p.getComponentCount()+"/"+p.getSubElements().length);
        try { p.insert(b,-1); } catch (IllegalArgumentException e) { System.out.println(e.getMessage()); }
        try { p.remove(12); } catch (IllegalArgumentException e) { System.out.println(e.getMessage()); }
        Action action=new AbstractAction("Action"){
            public void actionPerformed(ActionEvent e) {}
        };
        JMenuItem added=p.add(action);
        action.putValue(Action.NAME,"Updated");
        System.out.println(added.getText()+"/"+(added.getAction()==action));
        p.setPopupSize(123,45);
        System.out.println(p.getPreferredSize().width+"/"+p.getPreferredSize().height);
    }
}
