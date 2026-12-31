import java.util.ArrayList;
import java.util.Arrays;
import java.util.List;
import javax.swing.AbstractSpinnerModel;
import javax.swing.SpinnerListModel;
import javax.swing.SpinnerModel;
import javax.swing.event.ChangeEvent;
import javax.swing.event.ChangeListener;

public class SwingSpinner {
    static class Model extends SpinnerListModel {
        Model(List<String> values) { super(values); }
        int count() { return listenerList.getListenerCount(); }
        protected void fireStateChanged() {
            System.out.println("change " + getValue());
            super.fireStateChanged();
        }
    }

    static class Observer implements ChangeListener {
        final AbstractSpinnerModel model;
        ChangeEvent first;
        ChangeListener remove;
        final String name;

        Observer(String name, AbstractSpinnerModel model) {
            this.name = name;
            this.model = model;
        }

        public void stateChanged(ChangeEvent e) {
            if (first == null) first = e;
            System.out.println(name + " " + (e.getSource() == model) + " " + (e == first));
            if (remove != null) model.removeChangeListener(remove);
        }
    }

    static void show(SpinnerModel model) {
        System.out.println(model.getPreviousValue() + ":" + model.getValue() + ":" + model.getNextValue());
    }

    public static void main(String[] args) {
        show(new SpinnerListModel());
        List<String> values = new ArrayList<>(Arrays.asList("one", "two", "three"));
        Model model = new Model(values);
        Observer a = new Observer("A", model);
        Observer b = new Observer("B", model);
        b.remove = a;
        model.addChangeListener(a);
        model.addChangeListener(b);
        System.out.println(model.count() + " " + (model.getChangeListeners()[0] == b));
        System.out.println(model.getListeners(ChangeListener.class).length);
        show(model);
        model.setValue("two");
        model.setValue("two");
        model.setList(Arrays.asList("one", "two", "three"));
        System.out.println(model.count() + " " + (model.getList() == values));
        show(model);
        values.set(1, "changed");
        show(model);
        model.setValue("three");
        show(model);
        model.setList(Arrays.asList("A", "B"));
        show(model);

        Object[] array = { "first", "second", null };
        SpinnerListModel fromArray = new SpinnerListModel(array);
        array[0] = "edited";
        show(fromArray);
        fromArray.setValue(null);
        show(fromArray);

        try { model.setValue("missing"); }
        catch (IllegalArgumentException e) { System.out.println(e.getMessage()); }
        try { model.setList(null); }
        catch (IllegalArgumentException e) { System.out.println(e.getMessage()); }
        try { new SpinnerListModel(new Object[0]); }
        catch (IllegalArgumentException e) { System.out.println(e.getMessage()); }
        try { new SpinnerListModel((List<?>)null); }
        catch (IllegalArgumentException e) { System.out.println(e.getMessage()); }
    }
}
