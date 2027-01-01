import javax.swing.*;
import javax.swing.plaf.metal.MetalSliderUI;

public class SwingMetalSlider extends MetalSliderUI {
    void report() {
        calculateGeometry();
        System.out.println(getThumbSize().width + "/" + getThumbSize().height
            + "/" + getTrackWidth() + "/" + getTrackLength() + "/" + getTickLength()
            + "/" + getThumbOverhang() + "/" + filledSlider);
        scrollDueToClickInTrack(1);
        System.out.println(slider.getValue());
    }
    public static void main(String[] args) {
        JSlider s = new JSlider(0, 100, 30);
        s.setSize(204, 50);
        SwingMetalSlider ui = new SwingMetalSlider();
        s.setUI(ui);
        ui.report();
        s.putClientProperty("JSlider.isFilled", Boolean.FALSE);
        s.setSize(50, 204);
        s.setOrientation(JSlider.VERTICAL);
        ui.report();
        s.putClientProperty("JSlider.isFilled", Boolean.TRUE);
        ui.report();
    }
}
