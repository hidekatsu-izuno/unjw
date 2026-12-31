import java.awt.*;
import java.awt.image.*;
import javax.swing.*;
public class SwingBuffers {
    static class View extends JComponent {
        final BufferedImage image = new BufferedImage(1,1,BufferedImage.TYPE_INT_RGB);
        public GraphicsConfiguration getGraphicsConfiguration() {
            Graphics2D g=image.createGraphics();
            try {return g.getDeviceConfiguration();} finally {g.dispose();}
        }
        public Image createImage(int w,int h) {
            System.out.println("new "+w+"/"+h);
            return new BufferedImage(w,h,BufferedImage.TYPE_INT_RGB);
        }
    }
    static class Plain extends Component {
        public Image createImage(int w,int h) {
            return new BufferedImage(w,h,BufferedImage.TYPE_INT_RGB);
        }
    }
    static void size(Image i){System.out.println(i.getWidth(null)+"/"+i.getHeight(null));}
    public static void main(String[] args) {
        RepaintManager manager=new RepaintManager();
        View c=new View();
        manager.setDoubleBufferMaximumSize(new Dimension(80,60));
        Image a=manager.getOffscreenBuffer(c,45,25);
        System.out.println(a==manager.getOffscreenBuffer(c,10,20));
        size(manager.getOffscreenBuffer(c,0,72));
        manager.setDoubleBufferMaximumSize(new Dimension(20,20));
        size(manager.getOffscreenBuffer(c,30,0));
        manager.setDoubleBufferMaximumSize(null);
        Plain plain=new Plain();
        System.out.println(manager.getOffscreenBuffer(plain,12,15)!=manager.getOffscreenBuffer(plain,12,15));
        manager.setDoubleBufferMaximumSize(new Dimension(80,60));
        Image b=manager.getVolatileOffscreenBuffer(c,45,25);
        System.out.println(b==manager.getVolatileOffscreenBuffer(c,10,20));
        size(manager.getVolatileOffscreenBuffer(c,0,72));
        manager.setDoubleBufferMaximumSize(new Dimension(20,20));
        size(manager.getVolatileOffscreenBuffer(c,1,100));
    }
}
