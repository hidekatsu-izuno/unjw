import java.awt.*;
import javax.swing.*;
import javax.swing.event.*;
import javax.swing.plaf.basic.BasicListUI;

public class SwingListUIState extends BasicListUI {
    int layouts, installs, uninstalls;
    protected void installDefaults() { installs++; super.installDefaults(); }
    protected void uninstallDefaults() { uninstalls++; super.uninstallDefaults(); }
    protected void updateLayoutState() { layouts++; super.updateLayoutState(); }
    protected ListDataListener createListDataListener() { return new ListDataHandler(); }
    protected ListSelectionListener createListSelectionListener() { return new ListSelectionHandler(); }
    protected java.beans.PropertyChangeListener createPropertyChangeListener() { return new PropertyChangeHandler(); }
    void showState() {
        maybeUpdateLayoutState();
        maybeUpdateLayoutState();
        System.out.println(layouts+"/"+cellWidth+"/"+cellHeight+"/"+(cellHeights==null));
        System.out.println(getRowHeight(1)+"/"+convertRowToY(1)+"/"+convertYToRow(12));
    }
    static class Cell extends JComponent implements ListCellRenderer<String> {
        int height;
        public Component getListCellRendererComponent(JList<? extends String> l,String v,int i,boolean s,boolean f) {
            height = 6+v.length()*2;
            return this;
        }
        public Dimension getPreferredSize() { return new Dimension(height+8,height); }
    }
    public static void main(String[] args) {
        DefaultListModel<String> data = new DefaultListModel<>();
        data.addElement("x"); data.addElement("yyy");
        JList<String> l = new JList<>(data);
        l.setSize(60, 80);
        l.setCellRenderer(new Cell());
        SwingListUIState ui = new SwingListUIState();
        l.setUI(ui);
        System.out.println(ui.installs+"/"+(ui.rendererPane.getParent()==l));
        ui.showState();
        data.setElementAt("xxxx",0);
        ui.showState();
        l.setFixedCellHeight(10);
        l.setFixedCellWidth(25);
        ui.showState();
        DefaultListModel<String> next = new DefaultListModel<>();
        next.addElement("a"); next.addElement("b");
        l.setModel(next);
        ui.showState();
        data.clear();
        ui.showState();
        l.setSelectedIndex(1);
        next.add(0,"c");
        System.out.println(l.getSelectedIndex());
        l.setUI(null);
        System.out.println(ui.uninstalls+"/"+(ui.rendererPane==null)+"/"+(ui.list==null));
    }
}
