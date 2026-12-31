import java.io.File;
import javax.swing.filechooser.*;

public class SwingFileFilter {
    static class Entry extends File {
        final boolean directory;
        Entry(String name, boolean directory) { super(name); this.directory = directory; }
        public boolean isDirectory() { return directory; }
    }
    public static void main(String[] args) {
        String[] extensions = {"TXt", "Gif", "İ"};
        FileNameExtensionFilter filter = new FileNameExtensionFilter(null, extensions);
        extensions[0] = "modified";
        filter.getExtensions()[1] = "modified";
        System.out.println(filter.getExtensions()[0] + "/" + filter.getExtensions()[1]);
        System.out.println(filter.getDescription());
        String debug = filter.toString();
        System.out.println(debug.substring(debug.indexOf('[')));
        FileFilter base = filter;
        System.out.println(base.accept(null));
        System.out.println(base.accept(new Entry("directory", true)));
        for (String name : new String[]{"a.txt", ".txt", "a.", "a.b.GIF", "a.İ", "a.i", "empty", "a.Gif."}) {
            System.out.println(base.accept(new Entry(name, false)));
        }
        for (String[] bad : new String[][] {null, {}, {"first", null}, {""}}) {
            try { new FileNameExtensionFilter(null, bad); }
            catch (IllegalArgumentException e) { System.out.println(e.getMessage()); }
        }
        FileView view = new FileView() {};
        System.out.println(view.getName(null) + "/" + view.getDescription(null) + "/" + view.getTypeDescription(null));
        System.out.println(view.getIcon(null) + "/" + view.isTraversable(null));
    }
}
