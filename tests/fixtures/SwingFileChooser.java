import java.awt.HeadlessException;
import java.awt.event.*;
import java.io.File;
import javax.swing.*;
import javax.swing.filechooser.*;

public class SwingFileChooser {
    static class View extends FileSystemView {
        public File createNewFolder(File dir) { return null; }
        public File getDefaultDirectory() { return new File("."); }
        public File[] getFiles(File dir, boolean hiding) { return new File[0]; }
        public String getSystemDisplayName(File f) { return "display-" + f.getName(); }
    }
    static void filters(JFileChooser c) {
        System.out.println(c.getChoosableFileFilters().length + "/" +
                c.isAcceptAllFileFilterUsed() + "/" + (c.getFileFilter() == c.getAcceptAllFileFilter()));
    }
    static void selection(JFileChooser c) {
        File[] files = c.getSelectedFiles();
        String text = c.getSelectedFile() == null ? "-" : c.getSelectedFile().getName();
        for (File f : files) text += "/" + f.getName();
        System.out.println(text);
    }
    static class Listener implements ActionListener {
        public void actionPerformed(ActionEvent e) {
            System.out.println(e.getActionCommand() + "/" + e.getID() + "/" +
                    (e.getSource() instanceof JFileChooser));
        }
    }
    public static void main(String[] args) {
        View view = new View();
        JFileChooser c = new JFileChooser(view);
        System.out.println(c.getUIClassID() + "/" + (c.getFileSystemView() == view));
        System.out.println(c.getUI().getClass().getName());
        System.out.println(c.getControlButtonsAreShown() + "/" + c.isFileSelectionEnabled() +
                "/" + c.isDirectorySelectionEnabled() + "/" + c.isMultiSelectionEnabled());
        filters(c);
        FileFilter txt = new FileNameExtensionFilter("Text", "txt");
        FileFilter bin = new FileNameExtensionFilter("Data", "bin");
        c.addChoosableFileFilter(txt);
        c.addChoosableFileFilter(bin);
        c.addChoosableFileFilter(txt);
        filters(c);
        c.setAcceptAllFileFilterUsed(false);
        System.out.println(c.getFileFilter() == txt);
        c.setMultiSelectionEnabled(true);
        File[] supplied = {new File("one.TXT"), new File("two.bin"), new File("three.txt")};
        c.setSelectedFiles(supplied);
        supplied[0] = null;
        c.getSelectedFiles()[1] = null;
        selection(c);
        c.setFileFilter(txt);
        selection(c);
        System.out.println(c.accept(null) + "/" + c.accept(new File("no.bin")));
        System.out.println(c.getName(new File("custom")));
        System.out.println(c.removeChoosableFileFilter(txt) + "/" + (c.getFileFilter() == bin));
        selection(c);
        c.setAcceptAllFileFilterUsed(true);
        c.resetChoosableFileFilters();
        filters(c);
        c.setFileSelectionMode(JFileChooser.DIRECTORIES_ONLY);
        c.setApproveButtonMnemonic('s');
        c.setApproveButtonText("Choose");
        c.setDialogType(JFileChooser.SAVE_DIALOG);
        System.out.println(c.isFileSelectionEnabled() + "/" + c.isDirectorySelectionEnabled() +
                "/" + c.getApproveButtonMnemonic() + "/" + c.getApproveButtonText());
        Listener sink = new Listener();
        c.addActionListener(sink);
        c.approveSelection();
        c.cancelSelection();
        c.removeActionListener(sink);
        c.approveSelection();
        try { c.setFileSelectionMode(-1); }
        catch (IllegalArgumentException e) { System.out.println(e.getMessage()); }
        try { c.setDialogType(7); }
        catch (IllegalArgumentException e) { System.out.println(e.getMessage()); }
        try { c.setDragEnabled(true); }
        catch (HeadlessException e) { System.out.println("headless"); }
    }
}
