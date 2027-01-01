import java.io.File;
import javax.swing.*;
import javax.swing.filechooser.FileSystemView;
import javax.swing.plaf.basic.BasicFileChooserUI;

public class SwingChooserActions {
    static class View extends FileSystemView {
        public File createNewFolder(File dir) { return new File("virtual-folder"); }
        public File getDefaultDirectory() { return new File("."); }
        public File[] getFiles(File f, boolean hide) { return new File[0]; }
        public File getChild(File parent, String name) { return new File(parent, name); }
    }
    static class Delegate extends BasicFileChooserUI {
        String input;
        Delegate(JFileChooser c) { super(c); }
        public String getFileName() { return input; }
        void enter(String name) {
            input = name;
            getApproveSelectionAction().actionPerformed(null);
        }
    }
    public static void main(String[] args) {
        JFileChooser chooser = new JFileChooser(new View());
        Delegate ui = new Delegate(chooser);
        ui.installUI(chooser);
        System.out.println(ui.getGoHomeAction().getValue(Action.NAME));
        System.out.println(ui.getChangeToParentDirectoryAction().getValue(Action.ACTION_COMMAND_KEY));
        System.out.println(ui.getNewFolderAction() == ui.getNewFolderAction());
        chooser.addActionListener(e -> System.out.println(e.getActionCommand()));
        ui.getCancelSelectionAction().actionPerformed(null);
        ui.getNewFolderAction().actionPerformed(null);
        System.out.println(chooser.getSelectedFile().getName());
        ui.enter("sample.txt");
        System.out.println(chooser.getSelectedFile().getName());
        ui.enter("*.t?t");
        System.out.println(chooser.getFileFilter().getDescription() + "/" +
            chooser.accept(new File("x.TXT")) + "/" + chooser.accept(new File("x.xml")));
        ui.enter("");
        System.out.println(chooser.getFileFilter() == chooser.getAcceptAllFileFilter());
        chooser.setMultiSelectionEnabled(true);
        ui.enter("\"second.txt\" \"first.txt\"");
        for (File file : chooser.getSelectedFiles()) {
            System.out.println(file.getName());
        }
        ui.uninstallUI(chooser);
    }
}
