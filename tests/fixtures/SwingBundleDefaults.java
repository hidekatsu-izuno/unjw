import java.util.*;
import javax.swing.*;

public class SwingBundleDefaults {
    public static class First extends ListResourceBundle {
        protected Object[][] getContents() { return new Object[][]{{"key", "first"}, {"number", 7}}; }
    }
    public static class First_fr extends ListResourceBundle {
        protected Object[][] getContents() { return new Object[][]{{"key", "premier"}}; }
    }
    public static class Second extends ListResourceBundle {
        protected Object[][] getContents() { return new Object[][]{{"key", "second"}}; }
    }
    public static void main(String[] args) {
        UIDefaults d = new UIDefaults();
        d.setDefaultLocale(Locale.ENGLISH);
        d.addResourceBundle(null);
        d.addResourceBundle(First.class.getName());
        System.out.println(d.get("key") + ":" + d.get("key", Locale.FRENCH));
        d.addResourceBundle(Second.class.getName());
        d.addResourceBundle("missing.bundle");
        d.addResourceBundle(First.class.getName());
        System.out.println(d.get("key") + ":" + d.getInt("number"));
        d.put("key", "direct");
        System.out.println(d.getString("key"));
        d.remove("key");
        d.removeResourceBundle(Second.class.getName());
        d.setDefaultLocale(Locale.FRENCH);
        System.out.println(d.getString("key"));
        d.removeResourceBundle(First.class.getName());
        System.out.println(d.get("key"));
    }
}
