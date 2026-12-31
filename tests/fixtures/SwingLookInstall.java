import java.awt.*;
import javax.swing.*;
import javax.swing.border.Border;
import javax.swing.plaf.*;
public class SwingLookInstall {
    public static void main(String[] args) {
        JLabel label = new JLabel("test");
        System.out.println((label.getFont() instanceof UIResource)+"/"+(label.getForeground() instanceof UIResource));
        Color bg=new Color(7,8,9);
        ColorUIResource fg=new ColorUIResource(1,2,3);
        Font appFont=new Font("Dialog",0,17);
        UIManager.put("Example.bg",Color.BLUE);
        UIManager.put("Example.fg",fg);
        UIManager.put("Example.font",new FontUIResource("Dialog",1,18));
        label.setBackground(bg);
        label.setFont(appFont);
        LookAndFeel.installColorsAndFont(label,"Example.bg","Example.fg","Example.font");
        System.out.println((label.getBackground()==bg)+"/"+(label.getForeground()==fg)+"/"+(label.getFont()==appFont));
        BorderUIResource border=new BorderUIResource(BorderFactory.createEmptyBorder());
        UIManager.put("Example.border",border);
        LookAndFeel.installBorder(label,"Example.border");
        System.out.println(label.getBorder()==border);
        LookAndFeel.uninstallBorder(label);
        System.out.println(label.getBorder()==null);
        Border user=BorderFactory.createEmptyBorder(2,3,4,5);
        label.setBorder(user);
        LookAndFeel.installBorder(label,"Example.border");
        LookAndFeel.uninstallBorder(label);
        System.out.println(label.getBorder()==user);
    }
}
