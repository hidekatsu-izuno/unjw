import javax.swing.*;
import javax.swing.event.*;
import java.util.Locale;
public class SwingRangeControls {
    public static void main(String[] args) {
        Locale.setDefault(Locale.US);
        JProgressBar p = new JProgressBar(10, 50);
        System.out.println(p.getUIClassID() + "/" + (p.getUI() != null) + "/" + p.getValue());
        System.out.println(p.isBorderPainted() + "/" + p.isStringPainted() + "/" + p.isIndeterminate());
        BoundedRangeModel prior = p.getModel();
        ChangeListener listener = e -> System.out.println("bar/" + (e.getSource() == p) + "/" + p.getValue());
        p.addChangeListener(listener);
        p.setValue(20);
        System.out.println(p.getString() + "/" + p.getPercentComplete());
        p.setString("busy");
        p.setIndeterminate(true);
        p.setOrientation(SwingConstants.VERTICAL);
        System.out.println(p.getString() + "/" + p.isIndeterminate() + "/" + p.getOrientation());
        p.setString(null);
        DefaultBoundedRangeModel model = new DefaultBoundedRangeModel(2, 3, 0, 20);
        p.setModel(model);
        prior.setValue(40);
        p.removeChangeListener(listener);
        System.out.println(p.getString() + "/" + model.getExtent());
        JSlider slider = new JSlider(-7, 20);
        System.out.println(slider.getUIClassID() + "/" + (slider.getUI() != null) + "/" + slider.getValue());
        System.out.println(slider.getPaintTicks() + "/" + slider.getPaintTrack() + "/" + slider.getInverted());
        slider.setInverted(true);
        slider.setMajorTickSpacing(4);
        slider.setMinorTickSpacing(2);
        slider.setPaintTicks(true);
        slider.setModel(model);
        slider.addChangeListener(e -> System.out.println("slider/" + (e.getSource() == slider) + "/" + slider.getValue()));
        slider.setValue(13);
        slider.setValueIsAdjusting(true);
        slider.setExtent(4);
        System.out.println(slider.getValueIsAdjusting() + "/" + slider.getExtent() + "/" + p.getValue());
        System.out.println(slider.getPaintTicks() + "/" + slider.getMajorTickSpacing() + "/" + slider.getMinorTickSpacing() + "/" + slider.getInverted());
    }
}
