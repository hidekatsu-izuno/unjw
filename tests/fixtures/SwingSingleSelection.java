import javax.swing.DefaultSingleSelectionModel;
import javax.swing.SingleSelectionModel;
import javax.swing.event.ChangeEvent;
import javax.swing.event.ChangeListener;
import java.util.EventListener;

public class SwingSingleSelection {
    static final class Model extends DefaultSingleSelectionModel {
        int setters;
        public void setSelectedIndex(int index) {
            setters++;
            super.setSelectedIndex(index);
        }
    }

    public static void main(String[] args) {
        Model model = new Model();
        SingleSelectionModel selection = model;
        System.out.println(selection.isSelected() + "/" + selection.getSelectedIndex());
        ChangeEvent[] first = new ChangeEvent[1];
        ChangeListener original = event -> System.out.println("original " + selection.getSelectedIndex());
        ChangeListener later = event -> {
            if (first[0] == null) first[0] = event;
            if (event != first[0] || event.getSource() != model) throw new AssertionError();
            selection.removeChangeListener(original);
            System.out.println("later " + selection.getSelectedIndex());
        };
        model.addChangeListener(original);
        model.addChangeListener(later);
        ChangeListener[] snapshot = model.getChangeListeners();
        if (snapshot.length != 2 || snapshot[0] != later || snapshot[1] != original)
            throw new AssertionError();
        snapshot[0] = null;
        selection.setSelectedIndex(0);
        selection.setSelectedIndex(0);
        System.out.println(model.getListeners(ChangeListener.class).length);
        System.out.println(model.getListeners(EventListener.class).length);
        selection.setSelectedIndex(-2);
        System.out.println(selection.isSelected());
        selection.clearSelection();
        selection.clearSelection();
        System.out.println(selection.isSelected() + "/" + model.setters);
    }
}
