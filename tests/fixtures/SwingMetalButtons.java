import java.awt.*;
import java.awt.image.BufferedImage;
import java.util.Arrays;
import javax.swing.*;
import javax.swing.plaf.ColorUIResource;
import javax.swing.plaf.metal.*;

public class SwingMetalButtons extends MetalButtonUI {
    static class Toggle extends MetalToggleButtonUI {
        Color selected() { return getSelectColor(); }
    }
    static class Radio extends MetalRadioButtonUI {
        Color disabled() { return getDisabledTextColor(); }
    }
    void run() {
        JButton b = new JButton("x");
        JToggleButton t = new JToggleButton();
        JRadioButton r = new JRadioButton();
        JCheckBox box = new JCheckBox();
        System.out.println((createUI(b) == b.getUI()) + "/" +
                (MetalToggleButtonUI.createUI(t) == t.getUI()) + "/" +
                (MetalRadioButtonUI.createUI(r) == r.getUI()) + "/" +
                (MetalCheckBoxUI.createUI(box) == box.getUI()));
        System.out.println(new MetalCheckBoxUI().getPropertyPrefix());
        Object select = UIManager.put("Button.select", Color.RED);
        Object focus = UIManager.put("Button.focus", Color.BLUE);
        Object disabled = UIManager.put("RadioButton.disabledText", Color.PINK);
        Object toggle = UIManager.put("ToggleButton.select", Color.MAGENTA);
        Object gradient = UIManager.put("Button.gradient",
                Arrays.asList(0.25f, 0.5f, Color.BLACK, Color.CYAN, Color.WHITE));
        try {
            b.setUI(this);
            b.setSize(24, 20);
            b.setBackground(new ColorUIResource(Color.WHITE));
            b.setBorder(null);
            BufferedImage image = new BufferedImage(24, 20, BufferedImage.TYPE_INT_RGB);
            Graphics g = image.getGraphics();
            paintButtonPressed(g, b);
            System.out.println((getSelectColor() == Color.RED) + "/" + (image.getRGB(8, 5) == Color.RED.getRGB()));
            paintFocus(g, b, new Rectangle(0,0,24,20), new Rectangle(5,6,8,9), new Rectangle());
            System.out.println((getFocusColor() == Color.BLUE) + "/" + (image.getRGB(4, 5) == Color.BLUE.getRGB()));
            b.setText(null);
            update(g, b);
            System.out.println(image.getRGB(8, 10) == Color.CYAN.getRGB());
            g.dispose();
            Toggle ui = new Toggle();
            t.setUI(ui);
            UIManager.put("ToggleButton.select", Color.ORANGE);
            System.out.println(ui.selected() == Color.MAGENTA);
            t.setUI(null);
            t.setUI(ui);
            System.out.println(ui.selected() == Color.ORANGE);
            Radio radio = new Radio();
            r.setUI(radio);
            System.out.println(radio.disabled() == Color.PINK);
        } finally {
            UIManager.put("Button.select", select);
            UIManager.put("Button.focus", focus);
            UIManager.put("RadioButton.disabledText", disabled);
            UIManager.put("ToggleButton.select", toggle);
            UIManager.put("Button.gradient", gradient);
        }
    }
    public static void main(String[] args) { new SwingMetalButtons().run(); }
}
