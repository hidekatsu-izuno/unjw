import java.awt.*;
import javax.swing.*;
import javax.swing.plaf.basic.*;
import javax.swing.plaf.synth.*;
import javax.swing.text.*;

public class SwingSynthTextDefaults {
    static class Style extends SynthStyle {
        protected Font getFontForState(SynthContext context) { return new Font("Dialog",0,12); }
        protected Color getColorForState(SynthContext context, ColorType type) {
            if ((context.getComponentState() & SynthConstants.DISABLED)!=0) return Color.GRAY;
            if ((context.getComponentState() & SynthConstants.SELECTED)!=0) {
                return type==ColorType.TEXT_BACKGROUND ? Color.BLUE : Color.WHITE;
            }
            return Color.BLACK;
        }
        public Object get(SynthContext context, Object key) {
            if ("TextField.caretAspectRatio".equals(key)) return Float.valueOf(.25f);
            if ("TextField.caretForeground".equals(key)) return Color.RED;
            if ("TextField.caretBlinkRate".equals(key)) return Integer.valueOf(271);
            return null;
        }
    }
    public static void main(String[] args) {
        JTextField field = new JTextField("example");
        SynthStyleFactory old = SynthLookAndFeel.getStyleFactory();
        try {
            SynthLookAndFeel.setStyleFactory(new SynthStyleFactory(){
                final Style style = new Style();
                public SynthStyle getStyle(JComponent c, Region r) { return style; }
            });
            field.setUI(new SynthTextFieldUI());
            System.out.println(field.getCaretColor().getRGB() + "/" + field.getClientProperty("caretAspectRatio"));
            System.out.println(field.getSelectedTextColor().getRGB() + "/" + field.getSelectionColor().getRGB());
            System.out.println(field.getDisabledTextColor().getRGB());
            field.setUI(new BasicTextFieldUI());
            System.out.println(field.getClientProperty("caretAspectRatio")==null);
        } finally {
            SynthLookAndFeel.setStyleFactory(old);
        }
        UIManager.put("PasswordField.echoChar", Character.valueOf('#'));
        JPasswordField password = new JPasswordField();
        password.setUI(new BasicPasswordFieldUI());
        System.out.println(password.getEchoChar());
        password.setEchoChar('!');
        password.setUI(new BasicPasswordFieldUI());
        System.out.println(password.getEchoChar());
    }
}
