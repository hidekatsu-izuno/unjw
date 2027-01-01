import java.util.*;

public class SwingResourceBundles {
    public static void main(String[] args) {
        for (String name : new String[]{"basic", "metal", "synth"}) {
            for (Locale locale : new Locale[]{Locale.ROOT, Locale.JAPAN, Locale.GERMANY,
                                               Locale.SIMPLIFIED_CHINESE}) {
                ResourceBundle b = ResourceBundle.getBundle(
                    "javax.swing.plaf." + name + ".resources." + name, locale);
                String key = name.equals("basic") ? "ColorChooser.cancel.textAndMnemonic"
                        : "FileChooser.detailsViewActionLabel.textAndMnemonic";
                System.out.println(b.getLocale() + "/" + b.getString(key));
            }
        }
    }
}
