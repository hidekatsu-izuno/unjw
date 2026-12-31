import java.util.Arrays;
import javax.swing.DefaultListSelectionModel;
import javax.swing.ListSelectionModel;

public class SwingSelectedIndices {
    public static void main(String[] args) {
        ListSelectionModel model = new DefaultListSelectionModel();
        System.out.println(Arrays.toString(model.getSelectedIndices()));
        model.setSelectionInterval(8, 11);
        model.addSelectionInterval(1, 4);
        model.removeSelectionInterval(2, 3);
        int[] selected = model.getSelectedIndices();
        System.out.println(model.getSelectedItemsCount() + " " + Arrays.toString(selected));
        selected[0] = 99;
        System.out.println(Arrays.toString(model.getSelectedIndices()));
    }
}
