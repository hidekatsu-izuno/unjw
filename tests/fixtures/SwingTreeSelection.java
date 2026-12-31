import java.util.Arrays;
import javax.swing.tree.*;
import javax.swing.event.*;

public class SwingTreeSelection {
    static TreePath path(int value){return new TreePath(Integer.valueOf(value));}
    static Object label(TreePath p){return p==null?"-":p.getLastPathComponent();}
    static void show(DefaultTreeSelectionModel m){
        System.out.print(m.getSelectionCount()+" "+label(m.getSelectionPath())+" "+label(m.getLeadSelectionPath()));
        System.out.print(" "+m.getLeadSelectionRow()+" "+m.getMinSelectionRow()+" "+m.getMaxSelectionRow());
        System.out.println(" "+Arrays.toString(m.getSelectionRows())+" "+m.isRowSelected(3));
    }
    public static void main(String[] args){
        DefaultTreeSelectionModel m=new DefaultTreeSelectionModel();
        m.addPropertyChangeListener(e->System.out.println(e.getPropertyName()+" "+e.getOldValue()+" "+e.getNewValue()));
        TreeSelectionListener l=e->{
            System.out.print(label(e.getOldLeadSelectionPath())+">"+label(e.getNewLeadSelectionPath()));
            TreePath[] changes=e.getPaths();
            for(int i=0;i<changes.length;i++)
                System.out.print(" "+(e.isAddedPath(i)?"+":"-")+label(changes[i]));
            System.out.println();
        };
        m.addTreeSelectionListener(l);
        System.out.println(m.getSelectionMode()+" "+m.isSelectionEmpty()+" "+m.getTreeSelectionListeners().length);
        m.setSelectionPaths(new TreePath[]{path(2),null,path(2),path(3)});
        show(m);
        m.setRowMapper(paths->{
            int[] out=new int[paths.length];
            for(int i=0;i<out.length;i++)out[i]=(Integer)paths[i].getLastPathComponent();
            return out;
        });
        show(m);
        m.addSelectionPath(path(4));
        m.addSelectionPath(path(4));
        m.setSelectionMode(TreeSelectionModel.CONTIGUOUS_TREE_SELECTION);
        m.removeSelectionPath(path(3));
        show(m);
        m.setSelectionPaths(new TreePath[]{path(5),path(7)});
        show(m);
        m.addSelectionPaths(new TreePath[]{path(6),path(7)});
        show(m);
        m.setSelectionMode(TreeSelectionModel.SINGLE_TREE_SELECTION);
        m.resetRowSelection();
        show(m);
        m.setSelectionMode(123);
        m.setSelectionPaths(new TreePath[]{path(1),path(-1),path(3)});
        show(m);
        TreePath[] copy=m.getSelectionPaths();
        copy[0]=null;
        System.out.println(m.isPathSelected(path(1))+" "+m.isPathSelected(null));
        m.clearSelection();
        m.removeTreeSelectionListener(l);
        m.setSelectionPath(path(-1));
        show(m);
        m.setSelectionPath(null);
        show(m);
    }
}
