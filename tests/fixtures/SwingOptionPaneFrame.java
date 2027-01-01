import javax.swing.*;

public class SwingOptionPaneFrame {
    public static void main(String[] args) {
        JDesktopPane desktop = new JDesktopPane();
        desktop.setSize(500, 300);
        JPanel child = new JPanel();
        desktop.add(child);
        System.out.println(JOptionPane.getDesktopPaneForComponent(child) == desktop);
        JOptionPane pane = new JOptionPane("message", JOptionPane.INFORMATION_MESSAGE);
        try {
            pane.createInternalFrame(new JPanel(), "orphan");
        } catch (RuntimeException ex) {
            System.out.println(ex.getMessage());
        }
        JInternalFrame frame = pane.createInternalFrame(child, "caption");
        System.out.println(frame.getTitle() + "/" + frame.isClosable() + "/" + frame.isResizable()
            + "/" + frame.isMaximizable() + "/" + frame.isIconifiable());
        System.out.println(frame.getClientProperty("JInternalFrame.frameType") + "/"
            + frame.getClientProperty("JInternalFrame.messageType") + "/" + frame.getLayer());
        frame.setVisible(true);
        pane.setValue("choice");
        System.out.println(frame.isClosed() + "/" + frame.isVisible() + "/" + pane.getValue());
        pane = new JOptionPane("next");
        frame = pane.createInternalFrame(desktop, "next");
        frame.doDefaultCloseAction();
        System.out.println(frame.isClosed() + "/" + (pane.getValue() == null));
    }
}
