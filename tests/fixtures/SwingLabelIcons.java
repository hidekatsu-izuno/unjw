import javax.swing.*;
import javax.swing.plaf.UIResource;
import java.awt.*;
import java.awt.image.BufferedImage;

public class SwingLabelIcons {
    static class View extends JLabel {
        int layouts, paints;
        public void revalidate(){layouts++;}
        public void repaint(){paints++;}
        void report(){System.out.println(layouts+"/"+paints);layouts=paints=0;}
    }
    public static void main(String[] args) {
        BufferedImage image=new BufferedImage(4,3,BufferedImage.TYPE_INT_ARGB);
        image.setRGB(0,0,0xffff0000);
        ImageIcon a=new ImageIcon(image);
        ImageIcon b=new ImageIcon(image);
        View v=new View();
        v.layouts=v.paints=0;
        v.setIcon(a);
        v.setIcon(b);
        v.setIcon(b);
        v.report();
        Icon disabled=v.getDisabledIcon();
        System.out.println((disabled instanceof UIResource)+"/"+(disabled==v.getDisabledIcon()));
        BufferedImage out=new BufferedImage(4,3,BufferedImage.TYPE_INT_ARGB);
        Graphics g=out.getGraphics();
        try {disabled.paintIcon(v,g,0,0);}finally{g.dispose();}
        System.out.println(Integer.toHexString(out.getRGB(0,0)));
        v.setIcon(a);
        System.out.println(disabled!=v.getDisabledIcon());
        v.setDisabledIcon(a);
        v.setIcon(b);
        System.out.println(v.getDisabledIcon()==a);
        v.report();
        v.setDisabledIcon(null);
        v.report();
        System.out.println(v.imageUpdate(image,32,0,0,4,3));
    }
}
