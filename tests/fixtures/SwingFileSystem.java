import java.io.File;
import java.io.IOException;
import javax.swing.filechooser.FileSystemView;

public class SwingFileSystem {
    static class Entry extends File {
        Entry(String name) { super(name); }
        public boolean isDirectory() { return getName().equals("folder"); }
        public boolean exists() { return !getName().equals("missing"); }
        public File[] listFiles() {
            return new File[] { new Entry("/a.txt"), new Entry("/skip"), new Entry("/folder") };
        }
    }
    static class View extends FileSystemView {
        public File createNewFolder(File f) { return new File(f, "created"); }
        public boolean isHiddenFile(File f) { return f.getName().equals("skip"); }
        public File getHomeDirectory() { return new File("/home/example"); }
    }
    public static void main(String[] args) throws IOException {
        FileSystemView view = new View();
        FileSystemView system = FileSystemView.getFileSystemView();
        System.out.println(system == FileSystemView.getFileSystemView());
        File root = system.createFileObject("/");
        System.out.println(root.getName() + "/" + root.isDirectory() + "/" + system.isRoot(root));
        System.out.println(system.isComputerNode(new File("/net/node")));
        System.out.println(view.getDefaultDirectory().getPath());
        System.out.println(view.getSystemDisplayName(root));
        System.out.println(view.getChild(root,"dir").getPath());
        System.out.println(view.getParentDirectory(new Entry("/missing")));
        System.out.println(view.isParent(root, new Entry("/missing")));
        System.out.println(view.getParentDirectory(new Entry("/folder")).getName());
        for (boolean hiding : new boolean[] {false, true}) {
            for (File f : view.getFiles(new Entry("/"), hiding))
                System.out.println(view.getSystemDisplayName(f) + "/" + view.isTraversable(f));
        }
        try { system.createNewFolder(null); }
        catch (IOException ex) { System.out.println(ex.getMessage()); }
    }
}
