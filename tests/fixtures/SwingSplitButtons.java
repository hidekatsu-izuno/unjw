import javax.swing.*;
import javax.swing.plaf.basic.BasicSplitPaneUI;
import javax.swing.plaf.basic.BasicSplitPaneDivider;

public class SwingSplitButtons {
    public static void main(String[] args) {
        JSplitPane pane = new JSplitPane(JSplitPane.HORIZONTAL_SPLIT, new JPanel(),new JPanel());
        pane.setUI(new BasicSplitPaneUI());
        pane.setSize(260,170);
        pane.setDividerLocation(80);
        pane.setOneTouchExpandable(true);
        pane.doLayout();
        BasicSplitPaneDivider d=((BasicSplitPaneUI)pane.getUI()).getDivider();
        d.setBorder(BorderFactory.createEmptyBorder(1,2,3,4));
        System.out.println(d.getInsets().right+"/"+d.getComponentCount());
        d.doLayout();
        JButton left=(JButton)d.getComponent(0);
        JButton right=(JButton)d.getComponent(1);
        System.out.println((left.getY()<right.getY())+"/"+(left.getWidth()==right.getWidth()));
        d.setEnabled(false);
        System.out.println(left.isEnabled()+"/"+right.isEnabled());
        d.setEnabled(true);
        left.doClick(0);
        System.out.println(pane.getDividerLocation()+"/"+pane.getLastDividerLocation());
        pane.doLayout();
        right.doClick(0);
        System.out.println(pane.getDividerLocation()+"/"+pane.getLastDividerLocation());
        pane.setOneTouchExpandable(false);
        d.doLayout();
        System.out.println(left.getX()+"/"+left.getWidth());
    }
}
