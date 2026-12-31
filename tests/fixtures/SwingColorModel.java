import java.awt.Color;
import javax.swing.colorchooser.*;
import javax.swing.event.*;
public class SwingColorModel {
    static class Model extends DefaultColorSelectionModel {
        void fire() { fireStateChanged(); }
        ChangeEvent event() { return changeEvent; }
    }
    public static void main(String[] args) {
        Model m = new Model();
        ColorSelectionModel model = m;
        System.out.println(model.getSelectedColor() == Color.white);
        System.out.println(m.event() == null);
        ChangeListener first = e -> System.out.println("first/" + (e.getSource() == model));
        model.addChangeListener(first);
        model.addChangeListener(e -> System.out.println("last/" + model.getSelectedColor().getRGB()));
        model.setSelectedColor(null);
        model.setSelectedColor(Color.blue);
        ChangeEvent event = m.event();
        model.setSelectedColor(new Color(0,0,255));
        System.out.println(model.getSelectedColor() == Color.blue);
        model.removeChangeListener(first);
        System.out.println(m.getChangeListeners().length);
        model.setSelectedColor(new Color(10, 40, 80, 120));
        m.fire();
        System.out.println(event != null && event == m.event());
        System.out.println(new DefaultColorSelectionModel(Color.red).getSelectedColor() == Color.red);
    }
}
