import javax.swing.text.*;

public class SwingPositions {
    static void show(Position... marks) {
        for (Position p : marks) System.out.print(p.getOffset() + " ");
        System.out.println();
    }
    public static void main(String[] args) throws Exception {
        Document d = new PlainDocument();
        Position start = d.getStartPosition(), end = d.getEndPosition();
        show(start,end);
        d.insertString(0,"abcdef",null);
        Position left = d.createPosition(2), right = d.createPosition(5);
        Position late = d.createPosition(4);
        show(start,left,right,end);
        d.insertString(2,"\ud83d\ude03",null);
        show(start,left,right,end);
        d.remove(1,4);
        show(start,left,right,end);
        d.insertString(0,"xy",null);
        show(start,left,right,end,late);
        d.remove(0,d.getLength());
        d.insertString(0,"x",null);
        show(start,left,right,end,late);
    }
}
