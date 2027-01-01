import java.awt.*;
import java.awt.image.BufferedImage;
import java.io.*;
import javax.swing.*;

public class SwingDebugGraphics extends JPanel {
    public static void main(String[] args) throws Exception {
        SwingDebugGraphics parent = new SwingDebugGraphics();
        SwingDebugGraphics child = new SwingDebugGraphics();
        parent.add(child);
        parent.setDebugGraphicsOptions(DebugGraphics.LOG_OPTION);
        child.setDebugGraphicsOptions(DebugGraphics.FLASH_OPTION);
        child.setDebugGraphicsOptions(0);
        DebugGraphics.setFlashTime(0);
        DebugGraphics.setFlashCount(1);
        DebugGraphics.setFlashColor(Color.blue);
        System.out.println(parent.getDebugGraphicsOptions()+"/"+child.getDebugGraphicsOptions());
        System.out.println(DebugGraphics.flashColor().getRGB()+"/"+DebugGraphics.flashTime()+"/"+DebugGraphics.flashCount());
        ByteArrayOutputStream log = new ByteArrayOutputStream();
        PrintStream out = new PrintStream(log);
        DebugGraphics.setLogStream(out);
        BufferedImage surface = new BufferedImage(10,10,BufferedImage.TYPE_INT_ARGB);
        DebugGraphics g = (DebugGraphics)child.getComponentGraphics(surface.getGraphics());
        System.out.println(g.getDebugOptions()+"/"+g.isDrawingBuffer()+"/"+child.isPaintingTile());
        g.setColor(Color.red);
        DebugGraphics copy = (DebugGraphics)g.create(2,3,5,4);
        System.out.println(copy.getDebugOptions()+"/"+(copy.getColor().getRGB()==Color.red.getRGB()));
        copy.fillRect(0,0,4,3);
        copy.dispose();
        g.dispose();
        System.out.println(surface.getRGB(2,3)+"/"+surface.getRGB(0,0));
        System.out.println((DebugGraphics.logStream()==out)+"/"+(log.size()>0));
        parent.setDebugGraphicsOptions(DebugGraphics.NONE_OPTION);
        child.setDebugGraphicsOptions(DebugGraphics.NONE_OPTION);
        System.out.println(child.getDebugGraphicsOptions()+"/"+(child.getComponentGraphics(surface.getGraphics()) instanceof DebugGraphics));
    }
}
