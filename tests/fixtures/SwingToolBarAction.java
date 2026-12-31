import javax.swing.*;
import java.awt.event.ActionEvent;

public class SwingToolBarAction {
    static class Run extends AbstractAction {
        Run(boolean icon) {
            super("go");
            if(icon)putValue(SMALL_ICON,new ImageIcon());
        }
        public void actionPerformed(ActionEvent e){ System.out.println("clicked"); }
    }
    public static void main(String[] args) {
        JToolBar bar=new JToolBar();
        for(boolean icon:new boolean[]{false,true}) {
            Run a=new Run(icon);
            JButton b=bar.add(a);
            System.out.println(b.getText()+"/"+b.getHideActionText()+"/"+b.isDefaultCapable()+"/"+bar.getComponentIndex(b));
            System.out.println(b.getHorizontalTextPosition()+"/"+b.getVerticalTextPosition()+"/"+(b.getAction()==a));
            a.putValue(Action.NAME,"changed");
            System.out.println(b.getText());
            b.doClick(0);
        }
    }
}
