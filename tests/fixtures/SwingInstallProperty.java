import javax.swing.*;

public class SwingInstallProperty {
    public static void main(String[] args) {
        JPanel p = new JPanel();
        LookAndFeel.installProperty(p, "opaque", false);
        System.out.println(p.isOpaque());
        LookAndFeel.installProperty(p, "opaque", true);
        System.out.println(p.isOpaque());
        p.setOpaque(true);
        LookAndFeel.installProperty(p, "opaque", false);
        LookAndFeel.installProperty(p, "autoscrolls", true);
        System.out.println(p.isOpaque() + "/" + p.getAutoscrolls());
        JButton button = new JButton();
        LookAndFeel.installProperty(button, "iconTextGap", 8);
        LookAndFeel.installProperty(button, "borderPainted", false);
        System.out.println(button.getIconTextGap() + "/" + button.isBorderPainted());
        button.setIconTextGap(8);
        LookAndFeel.installProperty(button, "iconTextGap", 9);
        System.out.println(button.getIconTextGap());
        JSplitPane split = new JSplitPane();
        LookAndFeel.installProperty(split, "dividerSize", 16);
        split.setOneTouchExpandable(false);
        LookAndFeel.installProperty(split, "oneTouchExpandable", true);
        System.out.println(split.getDividerSize() + "/" + split.isOneTouchExpandable());
        JPasswordField password = new JPasswordField();
        LookAndFeel.installProperty(password, "echoChar", '#');
        System.out.println(password.getEchoChar());
        password.setEchoChar('!');
        LookAndFeel.installProperty(password, "echoChar", '?');
        System.out.println(password.getEchoChar());
        try { LookAndFeel.installProperty(p, "iconTextGap", 0); }
        catch (IllegalArgumentException e) { System.out.println(e.getMessage()); }
    }
}
