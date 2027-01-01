import java.awt.event.ActionEvent;
import javax.swing.*;
import javax.swing.plaf.basic.BasicDesktopPaneUI;

public class SwingDesktopActions {
    static class Delegate extends BasicDesktopPaneUI {
        boolean registered;
        protected void registerKeyboardActions() { registered = true; }
        protected void unregisterKeyboardActions() { registered = false; }
    }
    static void run(JDesktopPane pane, String name) {
        Action action = pane.getActionMap().get(name);
        action.actionPerformed(new ActionEvent(pane, ActionEvent.ACTION_PERFORMED, name));
    }
    public static void main(String[] args) {
        JDesktopPane pane = new JDesktopPane();
        pane.setSize(300,200);
        Delegate ui = new Delegate();
        pane.setUI(ui);
        System.out.println(ui.registered + "/" + pane.getInputMap(
            JComponent.WHEN_ANCESTOR_OF_FOCUSED_COMPONENT).get(KeyStroke.getKeyStroke("ctrl F5")));
        for (String k : new String[]{"close","restore","maximize","minimize","move","resize",
                                     "selectNextFrame","selectPreviousFrame","shrinkRight"}) {
            System.out.println(k + "/" + (pane.getActionMap().get(k) != null));
        }
        JInternalFrame frame = new JInternalFrame("A",true,true,true,true);
        pane.add(frame);
        pane.setSelectedFrame(frame);
        run(pane,"maximize");
        System.out.println(frame.isMaximum());
        pane.setSelectedFrame(frame);
        run(pane,"restore");
        System.out.println(frame.isMaximum());
        pane.setUI(new BasicDesktopPaneUI());
        System.out.println(ui.registered);
    }
}
