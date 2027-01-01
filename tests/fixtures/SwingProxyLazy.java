import javax.swing.*;
import java.awt.Color;
import javax.swing.plaf.ColorUIResource;

public class SwingProxyLazy {
    public static final class Item {
        private String name;
        public Item() { name = "empty"; }
        public Item(int i, boolean b) { name = i + ":" + b; }
        public static String value(Color c) { return "red=" + c.getRed(); }
        public static String make() { return "made"; }
        public String toString() { return name; }
    }
    public static void main(String[] args) {
        UIDefaults d = new UIDefaults();
        d.put("ClassLoader", SwingProxyLazy.class.getClassLoader());
        String type = Item.class.getName();
        System.out.println(new UIDefaults.ProxyLazyValue(type).createValue(d));
        Object[] params = {42, true};
        UIDefaults.ProxyLazyValue value = new UIDefaults.ProxyLazyValue(type, params);
        params[0] = 100;
        System.out.println(value.createValue(d));
        System.out.println(new UIDefaults.ProxyLazyValue(type, "value", new Object[]{new ColorUIResource(10, 20, 30)}).createValue(d));
        System.out.println(new UIDefaults.ProxyLazyValue(type, "make").createValue(d));
        System.out.println(new UIDefaults.ProxyLazyValue(type, "missing").createValue(d));
        System.out.println(new UIDefaults.ProxyLazyValue("no.such.Type").createValue(d));
    }
}
