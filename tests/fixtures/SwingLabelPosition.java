import javax.swing.*;

public class SwingLabelPosition extends JLabel {
    int paints, layouts, checks;
    public void repaint() { paints++; }
    public void revalidate() { layouts++; }
    protected int checkHorizontalKey(int k, String property) {
        checks++;
        return super.checkHorizontalKey(k, property);
    }
    void report() {
        System.out.println(checks + "/" + layouts + "/" + paints);
        checks = layouts = paints = 0;
    }
    public static void main(String[] args) {
        SwingLabelPosition label = new SwingLabelPosition();
        System.out.println(label.getAlignmentX() + "/" + label.getHorizontalAlignment());
        label.checks = label.layouts = label.paints = 0;
        label.addPropertyChangeListener(e -> System.out.println(e.getPropertyName() + "/" + e.getNewValue()));
        label.setHorizontalAlignment(RIGHT);
        label.setHorizontalAlignment(RIGHT);
        label.setVerticalAlignment(TOP);
        label.report();
        label.setVerticalTextPosition(BOTTOM);
        label.setVerticalTextPosition(BOTTOM);
        label.setHorizontalTextPosition(LEFT);
        label.setHorizontalTextPosition(LEFT);
        label.setIconTextGap(-2);
        label.setIconTextGap(-2);
        label.report();
        try { label.setVerticalTextPosition(RIGHT); }
        catch (IllegalArgumentException e) { System.out.println(e.getMessage()); }
        System.out.println(label.getVerticalTextPosition());
        label.report();
    }
}
