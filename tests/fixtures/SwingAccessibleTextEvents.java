import java.beans.PropertyChangeListener;
import javax.accessibility.*;
import javax.swing.*;
import javax.swing.text.*;

public class SwingAccessibleTextEvents {
    public static void main(String[] args) throws Exception {
        SwingUtilities.invokeLater(() -> {
            JTextArea area = new JTextArea("abc");
            AccessibleContext ac = area.getAccessibleContext();
            boolean[] seen = new boolean[3];
            PropertyChangeListener listener = e -> {
                if ("AccessibleText".equals(e.getPropertyName())) seen[0] = true;
                if ("AccessibleSelection".equals(e.getPropertyName())) seen[1] = true;
                if ("AccessibleCaret".equals(e.getPropertyName())) seen[2] = true;
            };
            ac.addPropertyChangeListener(listener);
            area.select(0, 2);
            area.append("d");
            System.out.println(seen[0] + "/" + seen[1] + "/" + seen[2]);
            area.setDocument(new PlainDocument());
            seen[0] = false;
            area.append("xy");
            System.out.println(seen[0] + "/" + ac.getAccessibleText().getCharCount());
            ac.removePropertyChangeListener(listener);
            seen[0] = false;
            area.append("z");
            System.out.println(seen[0]);
        });
    }
}
