import java.awt.*;
import java.awt.image.BufferedImage;
import javax.swing.*;
import javax.swing.text.*;

public class SwingPlainViews {
    static class Lines extends PlainView {
        final JTextArea host;
        Lines(JTextArea c) { super(c.getDocument().getDefaultRootElement()); host = c; }
        public Container getContainer() { return host; }
        int tabs() { return getTabSize(); }
        boolean reused() { return getLineBuffer() == getLineBuffer(); }
        Rectangle line(Rectangle area, int n) { return lineToRect(area,n); }
    }
    static class Field extends FieldView {
        final JTextField host;
        Field(JTextField c) { super(c.getDocument().getDefaultRootElement()); host = c; }
        public Container getContainer() { return host; }
        Rectangle bounds(Rectangle area) { return adjustAllocation(area).getBounds(); }
    }
    static class Mask extends PasswordView {
        final JPasswordField host;
        int count;
        Mask(JPasswordField c) { super(c.getDocument().getDefaultRootElement()); host = c; }
        public Container getContainer() { return host; }
        protected int drawEchoCharacter(Graphics g,int x,int y,char ch) {
            if (ch == '*') count++;
            return super.drawEchoCharacter(g,x,y,ch);
        }
    }
    public static void main(String[] args) throws Exception {
        Font font = new Font(Font.MONOSPACED, Font.PLAIN, 14);
        JTextArea area = new JTextArea("ab\n1234");
        area.setFont(font);
        area.setTabSize(3);
        Lines lines = new Lines(area);
        Rectangle box = new Rectangle(5,8,190,60);
        FontMetrics fm = area.getFontMetrics(font);
        System.out.println(lines.tabs() + "/" + lines.reused() + "/"
            + (lines.getPreferredSpan(View.Y_AXIS) == fm.getHeight()*2)
            + "/" + (lines.getPreferredSpan(View.X_AXIS) == fm.stringWidth("1234")));
        Rectangle next = lines.line(box,1);
        System.out.println((next.y == box.y + fm.getHeight()) + "/" + (next.height == fm.getHeight()));
        Position.Bias[] bias = new Position.Bias[1];
        Rectangle caret = lines.modelToView(5,box,Position.Bias.Forward).getBounds();
        System.out.println((caret.y == next.y) + "/" + lines.viewToModel(caret.x,caret.y,box,bias)
            + "/" + (bias[0] == Position.Bias.Forward));
        JTextField field = new JTextField("xyz");
        field.setFont(font);
        Field view = new Field(field);
        field.setHorizontalAlignment(JTextField.CENTER);
        Rectangle alloc = view.bounds(box);
        System.out.println((alloc.x == box.x + (box.width - alloc.width)/2) + "/" + view.getResizeWeight(View.X_AXIS));
        field.setHorizontalAlignment(JTextField.RIGHT);
        alloc = view.bounds(box);
        System.out.println((alloc.x + alloc.width == box.x + box.width) + "/" + view.getResizeWeight(View.Y_AXIS));
        JPasswordField pw = new JPasswordField("four");
        pw.setFont(font);
        pw.setEchoChar('*');
        Mask mask = new Mask(pw);
        int width = pw.getFontMetrics(font).charWidth('*');
        System.out.println(mask.getPreferredSpan(View.X_AXIS) == 4*width);
        Rectangle pos = mask.modelToView(2,box,Position.Bias.Forward).getBounds();
        System.out.println((pos.x == box.x+2*width) + "/" + mask.viewToModel(pos.x,pos.y,box,bias));
        Graphics g = new BufferedImage(240,120,2).getGraphics();
        g.setClip(0,0,240,120);
        mask.paint(g,box);
        System.out.println(mask.count);
        pw.setEchoChar((char)0);
        mask.paint(g,box);
        System.out.println(mask.count);
        g.dispose();
    }
}
