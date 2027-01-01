import javax.swing.JTable;
import javax.swing.JTree;
import javax.swing.table.JTableHeader;

public class SwingTreeTableDescription {
    static void dump(String description, String start, String end) {
        int i = description.indexOf(start);
        int j = end == null ? description.length() : description.indexOf(end);
        int base = description.indexOf(",alignmentX=");
        System.out.println((base>=0 && base<i)+"/"+description.substring(i,j));
    }
    static class Tree extends JTree {
        void showDescription() {
            setRowHeight(21);
            setLargeModel(true);
            setRootVisible(false);
            setShowsRootHandles(true);
            setToggleClickCount(3);
            setVisibleRowCount(7);
            dump(paramString(),",editable=",null);
        }
    }
    static class Header extends JTableHeader {
        void showDescription() {
            setDraggedDistance(23);
            setReorderingAllowed(false);
            setResizingAllowed(true);
            dump(paramString(),",draggedDistance=",null);
        }
    }
    static class Table extends JTable {
        void showDescription() {
            setAutoResizeMode(AUTO_RESIZE_LAST_COLUMN);
            setCellSelectionEnabled(true);
            setShowGrid(false);
            String text = paramString();
            dump(text,",autoCreateColumnsFromModel=",",gridColor=");
            dump(text,",showHorizontalLines=",null);
        }
    }
    public static void main(String[] args) {
        new Tree().showDescription();
        new Table().showDescription();
        new Header().showDescription();
    }
}
