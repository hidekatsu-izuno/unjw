import javax.swing.plaf.ComponentUI;

public class SwingComponentFactory {
    public static void main(String[] args) {
        try {
            ComponentUI.createUI(null);
        } catch (Error expected) {
            System.out.println(expected.getClass().getName() + " " + expected.getMessage());
        }
    }
}
