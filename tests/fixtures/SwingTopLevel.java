import java.awt.HeadlessException;
import javax.swing.*;

public class SwingTopLevel {
    static void decorations() {
        System.out.println(JFrame.isDefaultLookAndFeelDecorated() + " " + JDialog.isDefaultLookAndFeelDecorated());
    }
    public static void main(String[] args) {
        decorations();
        JFrame.setDefaultLookAndFeelDecorated(true);
        decorations();
        JFrame.setDefaultLookAndFeelDecorated(false);
        JDialog.setDefaultLookAndFeelDecorated(true);
        decorations();
        JDialog.setDefaultLookAndFeelDecorated(false);
        System.out.println(RootPaneContainer.class.isAssignableFrom(JFrame.class));
        System.out.println(WindowConstants.class.isAssignableFrom(JDialog.class));
        System.out.println(RootPaneContainer.class.isAssignableFrom(JWindow.class));
        try { new JFrame("test"); } catch (HeadlessException e) { System.out.println("frame"); }
        try { new JDialog(); } catch (HeadlessException e) { System.out.println("dialog"); }
        try { new JDialog((java.awt.Dialog)null, false); } catch (HeadlessException e) { System.out.println("modal"); }
        try { new JWindow(); } catch (HeadlessException e) { System.out.println("window"); }
        try { new JApplet(); } catch (HeadlessException e) { System.out.println("applet"); }
    }
}
