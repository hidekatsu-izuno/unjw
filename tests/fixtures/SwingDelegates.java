import javax.swing.JComboBox;
import javax.swing.plaf.ComboBoxUI;
import javax.swing.plaf.ComponentUI;
import javax.swing.plaf.MenuItemUI;
import javax.swing.plaf.ButtonUI;
import javax.swing.plaf.SpinnerUI;

public class SwingDelegates {
    private static class Combo extends ComboBoxUI {
        private boolean open;
        @Override public void setPopupVisible(JComboBox box, boolean visible) { open = visible; }
        @Override public boolean isPopupVisible(JComboBox box) { return open; }
        @Override public boolean isFocusTraversable(JComboBox box) { return !open; }
    }
    public static void main(String[] args) {
        ComponentUI menu = new MenuItemUI() {};
        ComponentUI spinner = new SpinnerUI() {};
        System.out.println(menu instanceof ButtonUI);
        System.out.println(spinner instanceof ButtonUI);
        ComboBoxUI combo = new Combo();
        System.out.println(combo.isFocusTraversable(null));
        combo.setPopupVisible(null, true);
        System.out.println(combo.isPopupVisible(null));
        System.out.println(combo.isFocusTraversable(null));
    }
}
