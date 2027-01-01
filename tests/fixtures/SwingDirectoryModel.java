import java.beans.PropertyChangeListener;
import java.io.File;
import java.util.concurrent.CountDownLatch;
import java.util.concurrent.TimeUnit;
import javax.swing.*;
import javax.swing.event.*;
import javax.swing.filechooser.FileSystemView;
import javax.swing.plaf.basic.BasicDirectoryModel;

public class SwingDirectoryModel {
    static final class Files extends FileSystemView {
        volatile File[] entries = {};
        public File createNewFolder(File dir) { return null; }
        public File getDefaultDirectory() { return new File("."); }
        public File[] getFiles(File dir,boolean hide) { return entries; }
        public Boolean isTraversable(File f) {
            return Boolean.valueOf(f.isDirectory() || "folder".equals(f.getName()));
        }
        public boolean isRoot(File dir) { return true; }
    }
    static class Model extends BasicDirectoryModel {
        boolean ready;
        Model(JFileChooser c) { super(c); ready=true; }
        public void validateFileCache() { if (ready) super.validateFileCache(); }
        void refresh() throws Exception {
            final CountDownLatch done = new CountDownLatch(1);
            final StringBuilder transitions = new StringBuilder();
            PropertyChangeListener changes = e -> {
                if (!"busy".equals(e.getPropertyName())) return;
                transitions.append(SwingUtilities.isEventDispatchThread() ? e.getNewValue() : "off-EDT");
                if (Boolean.FALSE.equals(e.getNewValue())) done.countDown();
            };
            addPropertyChangeListener(changes);
            validateFileCache();
            if (!done.await(10,TimeUnit.SECONDS)) throw new AssertionError("load timeout");
            removePropertyChangeListener(changes);
            if (!"truefalse".equals(transitions.toString())) throw new AssertionError(transitions);
            System.out.println(getPropertyChangeListeners().length+"/"+getSize());
        }
    }
    public static void main(String[] args) throws Exception {
        Files fs = new Files();
        JFileChooser chooser = new JFileChooser(fs);
        Model m = new Model(chooser);
        m.addListDataListener(new ListDataListener() {
            void print(ListDataEvent e) {
                System.out.println(e.getType()+"/"+e.getIndex0()+"/"+e.getIndex1()+"/"+(m==e.getSource()));
            }
            public void intervalAdded(ListDataEvent e) { print(e); }
            public void intervalRemoved(ListDataEvent e) { print(e); }
            public void contentsChanged(ListDataEvent e) { print(e); }
        });
        File dir = new File("folder"), a = new File("alpha"), b = new File("Bravo"), z = new File("zulu");
        fs.entries = new File[]{z,a,dir};
        m.refresh();
        System.out.println(m.getElementAt(0)+"/"+m.getElementAt(1)+"/"+m.getElementAt(2));
        System.out.println(m.getFiles().size()+"/"+m.getDirectories().size()+"/"+m.contains(a)+"/"+m.indexOf(z));
        fs.entries = new File[]{b,z,dir,a};
        m.refresh();
        fs.entries = new File[]{z,a,dir};
        m.refresh();
        m.refresh();
        m.fireContentsChanged();
        m.invalidateFileCache();
    }
}
