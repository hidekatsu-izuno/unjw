import java.awt.Point;
import javax.swing.*;
import javax.swing.text.*;

public class SwingDefaultCaret extends DefaultCaret {
    public static void main(String[] args) throws Exception {
        JTextField text = new JTextField("abcdef");
        SwingDefaultCaret c = new SwingDefaultCaret();
        System.out.println(c + "/" + c.getBlinkRate() + "/" + c.getUpdatePolicy());
        System.out.println((text.getCaret() instanceof DefaultCaret) + "/" + text.getCaret().getBlinkRate());
        c.setBlinkRate(200);
        text.setCaret(c);
        System.out.println(c + "/" + c.getBlinkRate() + "/" + (text == c.getComponent()));
        Point point = new Point(3, 1);
        c.setMagicCaretPosition(point);
        System.out.println(c.getMagicCaretPosition() == point);
        c.setDot(10, Position.Bias.Backward);
        c.moveDot(2);
        System.out.println(c + "/" + text.getSelectedText() + "/" + c.getMagicCaretPosition());
        c.setDot(-1, Position.Bias.Backward);
        System.out.println(c + "/" + (c.getDotBias() == Position.Bias.Forward));
        c.setSelectionVisible(true);
        c.setVisible(true);
        System.out.println(c.isSelectionVisible() + "/" + c.isActive() + "/" + c.isVisible());
        c.moveDot(3);
        Highlighter.Highlight[] tags = text.getHighlighter().getHighlights();
        System.out.println(tags.length + "/" + tags[0].getStartOffset() + "/" + tags[0].getEndOffset()
            + "/" + (tags[0].getPainter() == c.getSelectionPainter()));
        c.setSelectionVisible(false);
        System.out.println(text.getHighlighter().getHighlights().length);
        c.setVisible(false);
        c.setBlinkRate(0);
        try { c.setBlinkRate(-1); } catch (IllegalArgumentException ex) { System.out.println("negative"); }
        try { c.setDot(1,null); } catch (IllegalArgumentException ex) { System.out.println(ex.getMessage()); }
        text.setCaret(new DefaultCaret());
        System.out.println((c.getComponent() == null) + "/" + c.getChangeListeners().length);
    }
}
