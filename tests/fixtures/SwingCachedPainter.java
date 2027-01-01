import java.awt.*;
import java.awt.image.BufferedImage;
import javax.swing.internal.CachedPainter;
import javax.swing.internal.ImageCache;
import javax.swing.internal.plaf.synth.Paint9Painter;
import javax.swing.internal.plaf.synth.Paint9Painter.PaintType;

public class SwingCachedPainter extends CachedPainter {
    int rendered;
    int drawn;
    SwingCachedPainter() { super(2); }
    protected void paintToImage(Component c, Image dest, Graphics g, int w, int h, Object[] args) {
        rendered++;
        g.setColor((Color)args[0]);
        g.fillRect(0, 0, w, h);
    }
    protected void paintImage(Component c, Graphics g, int x, int y, int w, int h, Image img, Object[] args) {
        drawn++;
        super.paintImage(c,g,x,y,w,h,img,args);
    }
    public static void main(String[] args) {
        BufferedImage target = new BufferedImage(24,24,BufferedImage.TYPE_INT_ARGB);
        BufferedImage source = new BufferedImage(3,3,BufferedImage.TYPE_INT_ARGB);
        ImageCache cache = new ImageCache(2);
        cache.setImage(null,null,3,3,new Object[]{"a", null},source);
        cache.setImage(null,null,3,3,new Object[]{"b"},target);
        System.out.println(cache.getImage("unused",null,3,3,new Object[]{new String("a"),null})==source);
        cache.getImage(null,null,4,4,null);
        System.out.println(cache.getImage(null,null,3,3,new Object[]{"b"})==null);
        cache.flush();
        System.out.println(cache.getImage(null,null,3,3,new Object[]{"a",null})==null);
        Graphics g = target.createGraphics();
        SwingCachedPainter p = new SwingCachedPainter();
        p.paint(null,g,0,0,0,1,Color.RED);
        p.paint(null,g,0,0,4,4,Color.RED);
        p.paint(null,g,5,0,4,4,new Color(255,0,0));
        p.paint(null,g,10,0,4,4,Color.BLUE);
        System.out.println(p.rendered+"/"+p.drawn+"/"+target.getRGB(6,1)+"/"+target.getRGB(11,1));
        p.flush();
        for(int y=0;y<3;y++) for(int x=0;x<3;x++) source.setRGB(x,y,0xff001000+y*3+x);
        Paint9Painter nine = new Paint9Painter(4);
        System.out.println(Paint9Painter.validImage(null)+"/"+Paint9Painter.validImage(source));
        Insets in = new Insets(1,1,1,1);
        for (PaintType mode : PaintType.values()) {
            g.setColor(Color.WHITE);
            g.fillRect(0,0,12,12);
            nine.paint(null,g,1,1,9,9,source,in,in,mode,Paint9Painter.PAINT_ALL);
            System.out.println(mode+"/"+target.getRGB(1,1)+"/"+target.getRGB(5,5)+"/"+target.getRGB(9,9));
        }
        g.setColor(Color.WHITE);
        g.fillRect(0,0,12,12);
        nine.paint(null,g,1,1,9,9,source,in,in,PaintType.PAINT9_STRETCH,
                   Paint9Painter.PAINT_ALL|Paint9Painter.PAINT_CENTER);
        System.out.println(target.getRGB(1,1)+"/"+target.getRGB(5,5));
        g.dispose();
    }
}
