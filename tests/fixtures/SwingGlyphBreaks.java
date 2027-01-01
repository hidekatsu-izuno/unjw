import java.awt.*;
import javax.swing.text.*;

public class SwingGlyphBreaks {
    static class Painter extends GlyphView.GlyphPainter {
        public float getSpan(GlyphView view, int from, int to, TabExpander exp, float x) { return to-from; }
        public float getHeight(GlyphView view) { return 12; }
        public float getAscent(GlyphView view) { return 9; }
        public float getDescent(GlyphView view) { return 3; }
        public void paint(GlyphView view, Graphics g, Shape area, int from, int to) {}
        public Shape modelToView(GlyphView view, int offset, Position.Bias bias, Shape area) {
            return new Rectangle(offset,0,1,12);
        }
        public int viewToModel(GlyphView view,float x,float y,Shape area, Position.Bias[] bias) {
            bias[0] = Position.Bias.Forward;
            return (int)x;
        }
        public int getBoundedPosition(GlyphView view, int from, float x, float len) {
            return Math.min(from+(int)len,view.getEndOffset());
        }
    }
    public static void main(String[] args) throws Exception {
        DefaultStyledDocument doc = new DefaultStyledDocument();
        doc.insertString(0, "ab cd  efg", null);
        GlyphView view = new GlyphView(doc.getCharacterElement(0));
        view.setGlyphPainter(new Painter());
        System.out.println(view.getMinimumSpan(View.X_AXIS));
        for (int length : new int[]{0,2,3,6,7,9,12}) {
            int weight = view.getBreakWeight(View.X_AXIS,0,length);
            View part = view.breakView(View.X_AXIS,0,0,length);
            System.out.println(length+"/"+weight+"/"+part.getStartOffset()+"/"+part.getEndOffset()+"/"+(part==view));
        }
        Rectangle area = new Rectangle(0,0,80,12);
        for (int direction : new int[]{View.NORTH,View.EAST,View.SOUTH,View.WEST}) {
            for (int from : new int[]{-1,0,2,10}) {
                Position.Bias[] b = new Position.Bias[1];
                int next = view.getNextVisualPositionFrom(from,Position.Bias.Forward,area,direction,b);
                System.out.println(direction+"/"+from+"/"+next+"/"+(b[0]==Position.Bias.Forward));
            }
        }
        try { view.getNextVisualPositionFrom(-2,Position.Bias.Forward,area,View.EAST,new Position.Bias[1]); }
        catch (BadLocationException e) { System.out.println(e.getMessage()+"/"+e.offsetRequested()); }
    }
}
