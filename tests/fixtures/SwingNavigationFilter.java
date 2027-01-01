import javax.swing.*;
import javax.swing.text.*;

public class SwingNavigationFilter extends NavigationFilter {
    private FilterBypass cached;
    public void setDot(FilterBypass fb, int dot, Position.Bias bias) {
        cached = fb;
        System.out.println("set " + dot + " " + bias + "/" + fb.getCaret().getDot());
        super.setDot(fb, Math.min(4, dot), Position.Bias.Backward);
    }
    public void moveDot(FilterBypass fb, int dot, Position.Bias bias) {
        System.out.println("move " + dot + " " + bias + "/" + (fb == cached));
        if (dot > 1) fb.moveDot(dot-1, bias);
    }
    public static void main(String[] args) {
        JTextArea t = new JTextArea("abcdef");
        DefaultCaret c = new DefaultCaret();
        t.setCaret(c);
        SwingNavigationFilter f = new SwingNavigationFilter();
        t.setNavigationFilter(f);
        System.out.println(t.getNavigationFilter() == f);
        t.setCaretPosition(5);
        t.moveCaretPosition(1);
        t.moveCaretPosition(3);
        System.out.println(c + "/" + t.getSelectedText());
        t.select(2,6);
        System.out.println(t.getSelectedText());
        t.setNavigationFilter(null);
        t.setCaretPosition(1);
        System.out.println(c);
    }
}
