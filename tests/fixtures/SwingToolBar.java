import javax.swing.*;
import javax.accessibility.*;
import java.awt.*;

public class SwingToolBar {
    static void state(JToolBar bar) {
        Insets m=bar.getMargin();
        System.out.println(bar.getOrientation()+"/"+bar.isFloatable()+"/"+bar.isBorderPainted()+"/"+bar.isRollover()
                +"/"+m.top+","+m.left+","+m.bottom+","+m.right);
    }
    public static void main(String[] args) throws Exception {
        JToolBar bar=new JToolBar("tools",JToolBar.VERTICAL);
        System.out.println(bar.getName()+"/"+bar.getUIClassID()+"/"+bar.getUI().getClass().getName());
        System.out.println(bar.getAccessibleContext().getAccessibleRole()==AccessibleRole.TOOL_BAR);
        state(bar);
        bar.addPropertyChangeListener(e->{
            String name=e.getPropertyName();
            if (name.equals("orientation")||name.equals("floatable")||name.equals("borderPainted")||name.equals("JToolBar.isRollover"))
                System.out.println(name+" "+e.getOldValue()+" "+e.getNewValue());
        });
        bar.setFloatable(false);
        bar.setFloatable(false);
        bar.setBorderPainted(false);
        bar.setRollover(true);
        bar.setOrientation(JToolBar.HORIZONTAL);
        bar.setOrientation(JToolBar.HORIZONTAL);
        Insets margin=new Insets(1,2,3,4);
        bar.setMargin(margin);
        System.out.println(bar.getMargin()==margin);
        state(bar);
        bar.setMargin(null);
        bar.putClientProperty("JToolBar.isRollover",Boolean.FALSE);
        state(bar);
        try {bar.setOrientation(-1);}catch(IllegalArgumentException ex){System.out.println("bad orientation");}
        try {new JToolBar("bad",2);}catch(IllegalArgumentException ex){System.out.println("bad constructor");}
        UIManager.setLookAndFeel("javax.swing.plaf.nimbus.NimbusLookAndFeel");
        bar.updateUI();
        System.out.println(bar.getUI().getClass().getName());
    }
}
