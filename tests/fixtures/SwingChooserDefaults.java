import java.awt.Component;
import java.awt.Graphics;
import java.io.File;
import javax.swing.*;
import javax.swing.filechooser.FileSystemView;
import javax.swing.plaf.basic.BasicFileChooserUI;

public class SwingChooserDefaults {
    static class Files extends FileSystemView {
        public File createNewFolder(File dir) { return null; }
        public File getDefaultDirectory() { return new File("."); }
        public File[] getFiles(File f, boolean hide) { return new File[0]; }
        public boolean isFloppyDrive(File f) { return false; }
        public boolean isDrive(File f) { return f.getName().equals("drive"); }
    }
    static class Mark implements Icon {
        public int getIconWidth() { return 1; }
        public int getIconHeight() { return 1; }
        public void paintIcon(Component c, Graphics g, int x, int y) {}
    }
    static class Delegate extends BasicFileChooserUI {
        Delegate(JFileChooser c) { super(c); }
        protected void installStrings(JFileChooser c) {
            super.installStrings(c);
            directoryOpenButtonToolTipText = "folder";
            openButtonToolTipText = "file";
            saveButtonText = "write";
            openButtonMnemonic = 77;
        }
        void inspect(JFileChooser c) {
            System.out.println((getFileChooser() == c) + "/" + (getAccessoryPanel() != null));
            System.out.println(getApproveButtonToolTipText(c) + "/" + getApproveButtonMnemonic(c));
            c.setFileSelectionMode(JFileChooser.DIRECTORIES_ONLY);
            System.out.println(getApproveButtonToolTipText(c));
            c.setDialogType(JFileChooser.SAVE_DIALOG);
            System.out.println(getApproveButtonText(c));
            c.setApproveButtonToolTipText("override");
            System.out.println(getApproveButtonToolTipText(c));
            File drive = new File("drive");
            setDirectory(drive);
            setDirectorySelected(true);
            System.out.println(isDirectorySelected() + "/" + (getDirectory() == drive));
            BasicFileView v = (BasicFileView)getFileView(c);
            Icon mark = new Mark();
            hardDriveIcon = mark;
            clearIconCache();
            System.out.println((v.getIcon(drive) == mark) + "/" + (v.getCachedIcon(new File("drive")) == mark));
            clearIconCache();
            System.out.println((v.getCachedIcon(drive) == null) + "/" + v.isHidden(new File(".hidden")));
            v.cacheIcon(drive, mark);
            v.cacheIcon(drive, null);
            System.out.println(v.getCachedIcon(drive) == mark);
        }
    }
    public static void main(String[] args) {
        JFileChooser chooser = new JFileChooser(new Files());
        Delegate ui = new Delegate(chooser);
        ui.installUI(chooser);
        ui.inspect(chooser);
        ui.uninstallUI(chooser);
        System.out.println(ui.getAccessoryPanel() == null);
    }
}
