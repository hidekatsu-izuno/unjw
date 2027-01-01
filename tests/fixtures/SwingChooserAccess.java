import java.awt.HeadlessException;
import javax.swing.*;
public class SwingChooserAccess {
    static class Files extends JFileChooser {
        String summary() {
            String s = paramString();
            return s.substring(s.indexOf(",dialogTitle="));
        }
    }
    public static void main(String[] args) {
        Files f = new Files();
        System.out.println(f.getAccessibleContext().getAccessibleRole());
        JPanel p = new JPanel();
        JLabel child = new JLabel();
        p.add(child);
        f.add(p);
        f.setEnabled(false);
        System.out.println(p.isEnabled() + " " + child.isEnabled());
        f.setEnabled(true);
        System.out.println(p.isEnabled() + " " + child.isEnabled());
        f.setDialogTitle("pick one");
        f.setFileSelectionMode(JFileChooser.DIRECTORIES_ONLY);
        f.setFileHidingEnabled(false);
        System.out.println(f.summary());
        JColorChooser c = new JColorChooser();
        System.out.println(c.getAccessibleContext().getAccessibleRole());
        try { JColorChooser.createDialog(null, "test", true, c, null, null); }
        catch (HeadlessException expected) { System.out.println("create"); }
        try { JColorChooser.showDialog(null, "test", null); }
        catch (HeadlessException expected) { System.out.println("show"); }
    }
}
