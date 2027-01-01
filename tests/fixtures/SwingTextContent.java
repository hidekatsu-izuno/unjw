import javax.swing.text.*;
import javax.swing.undo.*;

public class SwingTextContent {
    static void output(AbstractDocument.Content c, Position a, Position b) throws Exception {
        System.out.println(c.length() + "/" + c.getString(0, c.length()-1)
                + "/" + a.getOffset() + "/" + b.getOffset());
    }
    static void check(AbstractDocument.Content c) throws Exception {
        System.out.println(c.length() + "/" + (int)c.getString(0, 1).charAt(0));
        Position start = c.createPosition(0);
        c.insertString(0, "abcd");
        Position p = c.createPosition(2);
        System.out.println((p == c.createPosition(2)) + "/" + p.toString());
        UndoableEdit inserted = c.insertString(1, "xy");
        output(c, start, p);
        Segment s = new Segment();
        s.setPartialReturn(true);
        c.getChars(0, c.length(), s);
        System.out.println(s.offset + "/" + s.count + "/" + s.array.length);
        s.setPartialReturn(false);
        c.getChars(0, c.length(), s);
        System.out.println(s.offset + "/" + s.count + "/" + s.array.length);
        UndoableEdit removed = c.remove(1,4);
        output(c, start, p);
        removed.undo();
        output(c, start, p);
        inserted.undo();
        output(c, start, p);
        inserted.redo();
        output(c, start, p);
        removed.redo();
        output(c, start, p);
        try { c.insertString(c.length(), "q"); }
        catch (BadLocationException e) { System.out.println(e.getMessage() + "/" + e.offsetRequested()); }
        try { c.remove(0,c.length()); }
        catch (BadLocationException e) { System.out.println(e.getMessage() + "/" + e.offsetRequested()); }
        try { c.getString(1,c.length()); }
        catch (BadLocationException e) { System.out.println(e.getMessage() + "/" + e.offsetRequested()); }
    }
    public static void main(String[] args) throws Exception {
        check(new GapContent());
        check(new StringContent());
    }
}
