import java.io.File;
import javax.swing.*;
import javax.swing.filechooser.*;
import javax.swing.plaf.metal.MetalFileChooserUI;

public class SwingChooserCombo extends MetalFileChooserUI {
    static final class Files extends FileSystemView {
        public File createNewFolder(File dir) { return null; }
        public File getDefaultDirectory() { return new File(".").getAbsoluteFile(); }
        public File[] getFiles(File f,boolean hide) { return new File[0]; }
        public File[] getRoots() { return new File[]{ getDefaultDirectory().getAbsoluteFile().getParentFile() }; }
        public File getParentDirectory(File dir) { return dir.getParentFile(); }
    }
    SwingChooserCombo(JFileChooser fc) { super(fc); }
    void inspect(JFileChooser fc) {
        FilterComboBoxModel filters = createFilterComboBoxModel();
        fc.addPropertyChangeListener(filters);
        int original = filters.getSize();
        FileFilter java = new FileNameExtensionFilter("Java source","java");
        fc.addChoosableFileFilter(java);
        System.out.println((filters.getSize()==original+1)+"/"+(filters.getElementAt(original)==java));
        filters.setSelectedItem(java);
        System.out.println((filters.getSelectedItem()==java)+"/"+(filters.getElementAt(filters.getSize())==java));
        FilterComboBoxRenderer renderer = createFilterComboBoxRenderer();
        JLabel c = (JLabel)renderer.getListCellRendererComponent(new JList<Object>(),java,0,false,false);
        System.out.println(c.getText());
        fc.removePropertyChangeListener(filters);
        DirectoryComboBoxModel dirs = createDirectoryComboBoxModel(fc);
        System.out.println((dirs.getSelectedItem()!=null)+"/"+dirs.getDepth(-1)+"/"+dirs.getDepth(1000));
        File custom = new File("selected");
        dirs.setSelectedItem(custom);
        System.out.println(dirs.getSelectedItem()==custom);
    }
    public static void main(String[] args) {
        JFileChooser fc = new JFileChooser(new Files());
        SwingChooserCombo ui = new SwingChooserCombo(fc);
        ui.installUI(fc);
        ui.inspect(fc);
        ui.uninstallUI(fc);
    }
}
