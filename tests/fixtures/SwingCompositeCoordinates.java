import java.awt.*;
import javax.swing.text.*;

public class SwingCompositeCoordinates extends CompositeView {
    static class Line extends View {
        final int start;
        final int end;
        Line(Element e,int start,int end) {
            super(e);
            this.start = start;
            this.end = end;
        }
        public int getStartOffset() {return start;}
        public int getEndOffset() {return end;}
        public float getPreferredSpan(int axis) {return axis == X_AXIS ? 40 : 10;}
        public void paint(Graphics g, Shape s) {}
        public Shape modelToView(int p,Shape s,Position.Bias bias) {
            Rectangle r=s.getBounds();
            return new Rectangle(r.x+(p-start)*10,r.y,1,10);
        }
        public int viewToModel(float x,float y, Shape s,Position.Bias[] bias) {
            bias[0]=Position.Bias.Forward;
            return start+((int)x-s.getBounds().x)/10;
        }
        public int getNextVisualPositionFrom(int p,Position.Bias b,Shape s,int direction,Position.Bias[] out) {
            boolean back=direction==WEST||direction==NORTH;
            int v=p<0?(back?end-1:start):(p+(back?-1:1));
            if (v<start||v>=end) return -1;
            out[0]=Position.Bias.Forward;
            return v;
        }
    }
    SwingCompositeCoordinates(Element e) {
        super(e);
        replace(0,0,new View[]{new Line(e,0,4),new Line(e,4,8)});
    }
    public float getPreferredSpan(int axis){return axis==X_AXIS?40:20;}
    public void paint(Graphics g,Shape s){}
    protected boolean isBefore(int x,int y,Rectangle r){return y<r.y;}
    protected boolean isAfter(int x,int y,Rectangle r){return y>=r.y+r.height;}
    protected void childAllocation(int index,Rectangle r){r.y+=10*index;r.height=10;}
    protected int getViewIndexAtPosition(int p){return p<4?0:1;}
    protected View getViewAtPoint(int x,int y,Rectangle r){
        int i=y<r.y+10?0:1;
        childAllocation(i,r);
        return getView(i);
    }
    public static void main(String[] args) throws Exception {
        PlainDocument doc=new PlainDocument();
        doc.insertString(0,"1234567",null);
        SwingCompositeCoordinates view = new SwingCompositeCoordinates(doc.getDefaultRootElement());
        Rectangle r=new Rectangle(10,10,40,20);
        Position.Bias[] out=new Position.Bias[1];
        Position.Bias f=Position.Bias.Forward;
        for(int y : new int[]{1,14,25,31}) System.out.println(view.viewToModel(25,y,r,out));
        for(Position.Bias b : new Position.Bias[]{f, Position.Bias.Backward}) {
            Rectangle cell=view.modelToView(4,r,b).getBounds();
            System.out.println(cell.x+"/"+cell.y);
        }
        Rectangle range=view.modelToView(1,f,6,Position.Bias.Backward,r).getBounds();
        System.out.println(range.x+"/"+range.y+"/"+range.width+"/"+range.height);
        for(int dir:new int[]{EAST,WEST})for(int p:new int[]{-1,0,3,4,7})
            System.out.println(p+"/"+dir+"/"+view.getNextVisualPositionFrom(p,f,r,dir,out));
    }
}
