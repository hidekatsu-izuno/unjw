import java.awt.Component;
import java.awt.LayoutManager2;
import java.awt.event.FocusEvent;
import javax.swing.*;
import javax.swing.plaf.basic.BasicSplitPaneUI;

public class SwingBasicSplitUI extends BasicSplitPaneUI {
    void check() {
        System.out.println(getSplitPane()==splitPane && getDivider()==divider);
        System.out.println(getOrientation()+"/"+isContinuousLayout()+"/"+getLastDragLocation()+"/"+dividerSize);
        System.out.println(NON_CONTINUOUS_DIVIDER+"/"+KEYBOARD_DIVIDER_MOVE_OFFSET+"/"+getDividerBorderSize());
        System.out.println((getInsets(splitPane)==null)+"/"+(getNonContinuousLayoutDivider()!=null));
        Component replacement = new JPanel();
        setNonContinuousLayoutDivider(replacement,false);
        System.out.println(getNonContinuousLayoutDivider()==replacement);
        LayoutManager2 manager = (LayoutManager2)splitPane.getLayout();
        System.out.println((manager==layoutManager)+"/"+manager.getLayoutAlignmentX(splitPane)+"/"
            +manager.getLayoutAlignmentY(splitPane)+"/"+manager.maximumLayoutSize(splitPane).width);
        splitPane.setOrientation(JSplitPane.VERTICAL_SPLIT);
        splitPane.setContinuousLayout(true);
        splitPane.setDividerSize(13);
        splitPane.doLayout();
        System.out.println(getOrientation()+"/"+isContinuousLayout()+"/"+dividerSize+"/"+divider.getDividerSize());
        System.out.println(splitPane.getInputMap(JComponent.WHEN_ANCESTOR_OF_FOCUSED_COMPONENT).get(KeyStroke.getKeyStroke("F8")));
        System.out.println(splitPane.getActionMap().get("selectMax")!=null);
        createFocusListener().focusGained(new FocusEvent(splitPane,FocusEvent.FOCUS_GAINED));
        createKeyboardHomeListener().actionPerformed(null);
        System.out.println(splitPane.getDividerLocation());
        createFocusListener().focusLost(new FocusEvent(splitPane,FocusEvent.FOCUS_LOST));
        createKeyboardEndListener().actionPerformed(null);
        System.out.println(splitPane.getDividerLocation());
    }
    public static void main(String[] args) {
        JSplitPane pane = new JSplitPane(JSplitPane.HORIZONTAL_SPLIT,false,new JPanel(),new JPanel());
        SwingBasicSplitUI ui = new SwingBasicSplitUI();
        pane.setUI(ui);
        pane.setSize(320,180);
        pane.doLayout();
        ui.check();
        pane.setUI(null);
        System.out.println(ui.getSplitPane()==null && ui.getDivider()==null && ui.getNonContinuousLayoutDivider()==null);
    }
}
