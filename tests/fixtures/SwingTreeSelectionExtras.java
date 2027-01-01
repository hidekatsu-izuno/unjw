import java.util.Vector;
import javax.swing.tree.*;

public class SwingTreeSelectionExtras extends DefaultTreeSelectionModel implements RowMapper {
    public int[] getRowsForPaths(TreePath[] paths) {
        int[] ids = new int[paths.length];
        for (int i = 0; i < ids.length; ++i) ids[i] = (Integer)paths[i].getLastPathComponent();
        return ids;
    }
    public int hashCode() { return 73; }
    public static void main(String[] args) throws Exception {
        SwingTreeSelectionExtras model = new SwingTreeSelectionExtras();
        TreePath a = new TreePath(0), b = new TreePath(1), c = new TreePath(2), d = new TreePath(3);
        TreePath[] gap = {a,c}, pair = {b,a,b}, all = {a,b,c};
        System.out.println(model.arePathsContiguous(gap));
        model.setRowMapper(model);
        model.setSelectionMode(CONTIGUOUS_TREE_SELECTION);
        System.out.println(model.arePathsContiguous(gap)+"/"+model.arePathsContiguous(pair));
        model.setSelectionPath(a);
        System.out.println(model.canPathsBeAdded(new TreePath[]{b})+"/"+model.canPathsBeAdded(new TreePath[]{d}));
        model.setSelectionPaths(all);
        System.out.println(model.canPathsBeRemoved(new TreePath[]{b})+"/"+model.canPathsBeRemoved(gap));
        System.out.println(model);
        model.addTreeSelectionListener(e -> System.out.println(e.getPaths().length));
        SwingTreeSelectionExtras copy = (SwingTreeSelectionExtras)model.clone();
        System.out.println(copy.getSelectionCount()+"/"+copy.getTreeSelectionListeners().length);
        copy.clearSelection();
        System.out.println(copy.getSelectionCount()+"/"+model.getSelectionCount());
        try { model.notifyPathChange(new Vector<>(), null); }
        catch (IllegalArgumentException ex) { System.out.println("empty"); }
    }
}
