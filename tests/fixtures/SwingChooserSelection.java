import java.io.File;
import javax.swing.*;
import javax.swing.event.*;
import javax.swing.filechooser.FileSystemView;
import javax.swing.plaf.basic.BasicFileChooserUI;

public class SwingChooserSelection extends BasicFileChooserUI {
    static class Files extends FileSystemView {
        public File createNewFolder(File dir) { return null; }
        public File getDefaultDirectory() { return new File("."); }
        public File[] getFiles(File dir,boolean hide) { return new File[0]; }
    }
    SwingChooserSelection(JFileChooser fc) { super(fc); }
    public static void main(String[] args) {
        JFileChooser fc = new JFileChooser(new Files());
        SwingChooserSelection ui = new SwingChooserSelection(fc);
        ui.installUI(fc);
        File a = new File("alpha.txt"), b = new File("beta.txt");
        JList<File> list = new JList<>(new File[]{a,b});
        System.out.println((ui.getModel()!=null)+"/"+(ui.createDoubleClickListener(fc,list)!=null));
        ListSelectionListener listener = ui.createListSelectionListener(fc);
        list.setSelectedIndex(1);
        listener.valueChanged(new ListSelectionEvent(list,1,1,false));
        System.out.println(fc.getSelectedFile().getName()+"/"+ui.isDirectorySelected());
        list.setSelectedIndex(0);
        listener.valueChanged(new ListSelectionEvent(list,0,1,true));
        System.out.println(fc.getSelectedFile().getName());
        fc.setMultiSelectionEnabled(true);
        list.setSelectionInterval(0,1);
        listener.valueChanged(new ListSelectionEvent(list,0,1,false));
        File[] selected = fc.getSelectedFiles();
        System.out.println(selected.length+"/"+selected[0].getName()+"/"+selected[1].getName());
        ui.uninstallUI(fc);
    }
}
