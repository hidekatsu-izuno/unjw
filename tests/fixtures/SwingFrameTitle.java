import javax.swing.*;
import javax.swing.plaf.basic.BasicInternalFrameTitlePane;

public class SwingFrameTitle extends BasicInternalFrameTitlePane {
    SwingFrameTitle(JInternalFrame frame) { super(frame); }
    void state() {
        System.out.println(frame.isMaximum() + "/" + frame.isIcon() + "/" + frame.isClosed());
        System.out.println(restoreAction.isEnabled() + "/" + maximizeAction.isEnabled() + "/"
            + iconifyAction.isEnabled() + "/" + closeAction.isEnabled());
    }
    public static void main(String[] args) {
        JInternalFrame frame = new JInternalFrame("File",true,true,true,true);
        SwingFrameTitle title = new SwingFrameTitle(frame);
        System.out.println(title.getComponentCount() + "/" + title.windowMenu.getItemCount()
            + "/" + title.menuBar.getMenuCount());
        title.state();
        title.maximizeAction.actionPerformed(null);
        title.state();
        title.restoreAction.actionPerformed(null);
        title.state();
        frame.setClosable(false);
        title.state();
        title.closeAction.actionPerformed(null);
        System.out.println(frame.isClosed());
    }
}
