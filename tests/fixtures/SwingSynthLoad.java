import java.awt.Insets;
import java.beans.PropertyChangeEvent;
import java.io.ByteArrayInputStream;
import java.nio.charset.StandardCharsets;
import javax.swing.*;
import javax.swing.plaf.synth.*;

public class SwingSynthLoad extends SynthLookAndFeel {
    boolean change(String key) {
        return shouldUpdateStyleOnEvent(new PropertyChangeEvent(this,key,null,"new"));
    }
    public static void main(String[] args) throws Exception {
        String xml = "<synth><defaultsProperty key='quota' type='integer' value='19'/>"
                + "<style id='fields'><opaque value='true'/>"
                + "<insets top='2' left='3' bottom='4' right='5'/>"
                + "<property key='demo' type='integer' value='42'/>"
                + "<property key='notice' type='string' value='ready'/>"
                + "<state value='ENABLED'><color type='FOCUS' value='#334455'/></state>"
                + "<state value='DISABLED'><color type='FOCUS' value='#112233'/></state>"
                + "</style><bind style='fields' type='region' key='TextField'/></synth>";
        SwingSynthLoad look = new SwingSynthLoad();
        JTextField field = new JTextField();
        System.out.println(look.change("name") + "/" + look.change("ancestor") + "/" + look.change("other"));
        System.out.println(SynthLookAndFeel.createUI(field) instanceof SynthTextFieldUI);
        SynthStyleFactory previous = SynthLookAndFeel.getStyleFactory();
        look.load(new ByteArrayInputStream(xml.getBytes(StandardCharsets.UTF_8)), SwingSynthLoad.class);
        UIDefaults defaults = look.getDefaults();
        System.out.println(defaults.get("quota") + "/" + defaults.get("TabbedPane.isTabRollover") +
                "/" + defaults.get("PasswordField.echoChar") + "/" + defaults.get("TextFieldUI"));
        look.initialize();
        try {
            SynthStyle style = SynthLookAndFeel.getStyle(field, Region.TEXT_FIELD);
            for (int state : new int[] {SynthConstants.ENABLED, SynthConstants.DISABLED}) {
                SynthContext context = new SynthContext(field, Region.TEXT_FIELD, style, state);
                System.out.println(style.getColor(context, ColorType.FOCUS).getRGB());
                System.out.println(style.isOpaque(context) + "/" + style.getInt(context, "demo", -1) +
                    "/" + style.getString(context, "notice", "missing"));
                Insets target = new Insets(0,0,0,0);
                Insets value = style.getInsets(context, target);
                System.out.println((value == target) + "/" + target.top + "/" + target.left +
                    "/" + target.bottom + "/" + target.right);
            }
        } finally {
            look.uninitialize();
            SynthLookAndFeel.setStyleFactory(previous);
        }
    }
}
