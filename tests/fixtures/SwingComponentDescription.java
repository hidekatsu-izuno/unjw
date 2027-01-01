import javax.swing.JComponent;

public class SwingComponentDescription extends JComponent {
    void dump() {
        String s = paramString();
        System.out.println(s.substring(s.indexOf(",alignmentX=")));
    }
    public static void main(String[] args) {
        SwingComponentDescription c = new SwingComponentDescription();
        c.dump();
        c.setAlignmentX(0.25f);
        c.setAlignmentY(0.75f);
        c.setOpaque(true);
        c.setDoubleBuffered(true);
        c.setAutoscrolls(false);
        c.setRequestFocusEnabled(false);
        c.setInheritsPopupMenu(true);
        c.getInputMap(WHEN_FOCUSED);
        c.getActionMap();
        c.dump();
    }
}
