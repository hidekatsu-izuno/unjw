import java.util.Comparator;
import javax.swing.RowFilter;
import javax.swing.table.*;

public class SwingTableConverter {
    static class Data extends DefaultTableModel {
        Data() { super(0, 3); }
        public Class<?> getColumnClass(int column) {
            if (column == 0) return Object.class;
            return column == 1 ? Integer.class : String.class;
        }
    }
    static class Sorter extends TableRowSorter<Data> {
        int installs;
        int checks;
        int comparators;
        Sorter(Data data) { super(data); }
        public void setModel(Data model) { installs++; super.setModel(model); }
        protected boolean useToString(int col) {
            checks = checks * 10 + col + 1;
            return super.useToString(col);
        }
        public Comparator<?> getComparator(int col) {
            comparators++;
            return super.getComparator(col);
        }
        void show() {
            System.out.print(installs + "/" + checks + "/" + comparators + ":");
            for (int i = 0; i < getViewRowCount(); i++)
                System.out.print(" " + convertRowIndexToModel(i));
            System.out.println();
            checks = comparators = 0;
        }
    }
    static class Converter extends TableStringConverter {
        public String toString(TableModel model, int row, int col) {
            if (col != 0) throw new AssertionError();
            if (row == 2) return null;
            return (String) model.getValueAt(row, 2);
        }
    }
    static class Filter extends RowFilter<Data,Integer> {
        int calls;
        public boolean include(Entry<? extends Data,? extends Integer> entry) {
            calls++;
            return entry.getStringValue(0).length() != 0;
        }
    }
    public static void main(String[] args) {
        Data data = new Data();
        data.addRow(new Object[] { "v", 3, "b" });
        data.addRow(new Object[] { "w", 2, "a" });
        data.addRow(new Object[] { "x", 1, "c" });
        data.addRow(new Object[] { "y", null, "d" });
        data.addRow(new Object[] { "z", 3, "a" });
        Sorter sorter = new Sorter(data);
        System.out.println(sorter.getComparator(1) == new TableRowSorter<Data>(data).getComparator(1));
        sorter.show();
        Converter converter = new Converter();
        sorter.setStringConverter(converter);
        System.out.println(sorter.getStringConverter() == converter);
        sorter.toggleSortOrder(0);
        sorter.show();
        sorter.toggleSortOrder(1);
        sorter.show();
        Filter filter = new Filter();
        sorter.setRowFilter(filter);
        sorter.show();
        System.out.println(filter.calls);
        sorter.toggleSortOrder(1);
        sorter.show();
        System.out.println(filter.calls);
        sorter.setSortKeys(null);
        sorter.show();
        System.out.println(filter.calls);
        sorter.sort();
        sorter.show();
        System.out.println(filter.calls);
        sorter.setRowFilter(null);
        sorter.show();
        sorter.setModel(null);
        System.out.println(sorter.installs + "/" + sorter.getModelRowCount());
    }
}
