import java.awt.Color;
import javax.swing.*;
import javax.swing.plaf.metal.MetalLookAndFeel;
import javax.swing.plaf.nimbus.NimbusLookAndFeel;
import javax.swing.plaf.synth.SynthLookAndFeel;

public class SwingNimbusLifecycle {
    public static void main(String[] args) throws Exception {
        NimbusLookAndFeel look = new NimbusLookAndFeel();
        UIManager.setLookAndFeel(look);
        Color color = look.getDerivedColor("nimbusBase", 0, 0, 0, 0, true);
        System.out.println(color.getRGB() == UIManager.getColor("nimbusBase").getRGB());
        UIManager.put("nimbusBase", Color.CYAN);
        System.out.println(color.getRGB() == Color.CYAN.getRGB());
        System.out.println(color == look.getDerivedColor("nimbusBase", 0, 0, 0, 0, true));
        UIManager.setLookAndFeel(new MetalLookAndFeel());
        UIManager.put("nimbusBase", Color.RED);
        System.out.println(color.getRGB() == Color.CYAN.getRGB());
        SynthLookAndFeel synth = new SynthLookAndFeel();
        synth.initialize();
        Object factory = SynthLookAndFeel.getStyleFactory();
        synth.uninitialize();
        System.out.println(SynthLookAndFeel.getStyleFactory() == factory);
    }
}
