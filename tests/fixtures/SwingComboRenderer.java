import java.awt.Dimension;
import java.awt.Insets;
import javax.swing.JList;
import javax.swing.plaf.basic.BasicComboBoxRenderer;
import javax.swing.plaf.metal.MetalComboBoxEditor;

public class SwingComboRenderer {
    static class Renderer extends BasicComboBoxRenderer {
        void checkBorder() {
            System.out.println(getBorder() == noFocusBorder);
            printInsets(noFocusBorder.getBorderInsets(this));
        }
    }

    static class Editor extends MetalComboBoxEditor {
        static void checkInsets() {
            printInsets(editorBorderInsets);
        }
    }

    static void printInsets(Insets i) {
        System.out.println(i.top + "/" + i.left + "/" + i.bottom + "/" + i.right);
    }

    public static void main(String[] args) {
        Renderer r = new Renderer();
        r.checkBorder();
        Editor.checkInsets();
        r.setText(" ");
        Dimension space = r.getPreferredSize();
        r.setText("");
        Dimension empty = r.getPreferredSize();
        System.out.println(space.equals(empty) + "/" + r.getText().length());
        JList<String> list = new JList<>();
        r.getListCellRendererComponent(list, "active", 0, true, false);
        System.out.println(r.getText() + "/" + r.getForeground().equals(list.getSelectionForeground()));
        r.getListCellRendererComponent(list, null, 1, false, false);
        System.out.println(r.getText().length() + "/" + r.getBackground().equals(list.getBackground()));
    }
}
