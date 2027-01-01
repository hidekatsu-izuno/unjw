import java.awt.Rectangle;
import java.awt.geom.Rectangle2D;
import javax.swing.JTextArea;
import javax.swing.JTextPane;
import javax.swing.text.BadLocationException;
import javax.swing.text.Element;
import javax.swing.text.Utilities;

public class SwingTextUtilities {
    static class Grid extends JTextArea {
        public Rectangle modelToView(int n) {
            return new Rectangle(8 * (n % 5), 13 * (n / 5), 1, 13);
        }
        public Rectangle2D modelToView2D(int n) { return modelToView(n); }
    }
    public static void main(String[] args) throws Exception {
        JTextArea editor = new JTextArea("one two\n  red fox");
        for (int p : new int[] {0, 1, 3, 4, 7, 8, 10, 13, 17}) {
            Element line = Utilities.getParagraphElement(editor, p);
            System.out.println(line.getStartOffset() + "/" + line.getEndOffset() +
                " " + Utilities.getWordStart(editor, p) + "/" + Utilities.getWordEnd(editor, p));
            try { System.out.println("next " + Utilities.getNextWord(editor, p)); }
            catch (BadLocationException e) { System.out.println(e.getMessage() + "/" + e.offsetRequested()); }
            try { System.out.println("previous " + Utilities.getPreviousWord(editor, p)); }
            catch (BadLocationException e) { System.out.println(e.getMessage() + "/" + e.offsetRequested()); }
        }
        System.out.println(Utilities.getParagraphElement(editor, -1));
        try { Utilities.getWordStart(editor, 20); }
        catch (BadLocationException e) { System.out.println(e.getMessage() + "/" + e.offsetRequested()); }
        JTextPane styled = new JTextPane();
        styled.setText("a\nb");
        Element second = Utilities.getParagraphElement(styled, 2);
        System.out.println(second.getStartOffset() + "/" + second.getEndOffset());
        Grid grid = new Grid();
        grid.setText("0123456789ab");
        for (int p : new int[] {0, 2, 5, 8, 11}) {
            System.out.println(Utilities.getRowStart(grid,p) + "/" + Utilities.getRowEnd(grid,p)
                + " " + Utilities.getPositionAbove(grid,p,9) + "/" + Utilities.getPositionBelow(grid,p,17));
        }
    }
}
