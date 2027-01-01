import java.awt.Insets;
import javax.swing.*;
import javax.swing.text.JTextComponent;

public class SwingTextDrop {
    public static void main(String[] args) {
        JTextComponent area = new JTextArea();
        System.out.println(area.getDragEnabled() + "/" + area.getDropMode() + "/" + area.getDropLocation());
        area.setDropMode(DropMode.INSERT);
        System.out.println(area.getDropMode());
        for (DropMode mode : new DropMode[]{null, DropMode.ON, DropMode.ON_OR_INSERT}) {
            try { area.setDropMode(mode); }
            catch (IllegalArgumentException e) { System.out.println("rejected"); }
        }
        try { area.setDragEnabled(true); }
        catch (java.awt.HeadlessException expected) { System.out.println("headless"); }
        area.addPropertyChangeListener(e -> {
            if (e.getPropertyName().startsWith("focusAccelerator")) {
                System.out.println(e.getPropertyName() + "/" + e.getNewValue());
            }
        });
        area.setFocusAccelerator('m');
        area.setMargin(new Insets(3, 5, 7, 9));
        System.out.println(area.getFocusAccelerator() + "/" + area.getMargin().bottom);
    }
}
