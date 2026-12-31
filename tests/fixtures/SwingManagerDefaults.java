import javax.swing.*;
import java.beans.*;
import java.awt.*;
import java.util.Locale;
public class SwingManagerDefaults {
    public static void main(String[] args) throws Exception {
        UIManager.LookAndFeelInfo[] original = UIManager.getInstalledLookAndFeels();
        UIManager.setInstalledLookAndFeels(new UIManager.LookAndFeelInfo[]{original[0]});
        UIManager.installLookAndFeel("custom","example.Test");
        UIManager.LookAndFeelInfo[] read = UIManager.getInstalledLookAndFeels();
        read[1]=null;
        System.out.println(UIManager.getInstalledLookAndFeels()[1].getName());
        UIManager.setInstalledLookAndFeels(original);
        PropertyChangeListener listener=e->System.out.println((e.getSource()==UIManager.class)+"/"+e.getPropertyName());
        UIManager.getLookAndFeel();
        UIManager.addPropertyChangeListener(listener);
        UIManager.setLookAndFeel(new javax.swing.plaf.nimbus.NimbusLookAndFeel());
        System.out.println(UIManager.getLookAndFeel().getName());
        UIManager.removePropertyChangeListener(listener);
        UIManager.put("customNumber",12);
        UIManager.put("customSize",new Dimension(3,8));
        UIManager.put("customFlag",true);
        System.out.println(UIManager.getInt("customNumber",Locale.JAPAN) + "/" +
            UIManager.getDimension("customSize").height + "/" + UIManager.getBoolean("customFlag"));
    }
}
