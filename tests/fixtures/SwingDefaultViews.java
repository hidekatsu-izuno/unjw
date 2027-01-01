import java.util.*;
import javax.swing.*;

public class SwingDefaultViews {
    static int created;
    public static void main(String[] args) {
        UIDefaults defaults = UIManager.getDefaults();
        UIDefaults theme = UIManager.getLookAndFeelDefaults();
        Set<Object> keys = defaults.keySet();
        Set<Map.Entry<Object,Object>> entries = defaults.entrySet();
        theme.put("view.example", "theme");
        theme.put("view.lazy", (UIDefaults.LazyValue)d -> { created++; return "ready"; });
        defaults.put("view.example", "app");
        System.out.println(keys.contains("view.lazy") + ":" + defaults.containsKey("view.lazy"));
        int count = 0;
        Enumeration<Object> names = defaults.keys();
        while (names.hasMoreElements()) if ("view.example".equals(names.nextElement())) count++;
        System.out.println(count + ":" + created);
        Iterator<Map.Entry<Object,Object>> iter = entries.iterator();
        while (iter.hasNext()) {
            Map.Entry<Object,Object> e = iter.next();
            if ("view.example".equals(e.getKey())) {
                System.out.println(e.setValue("updated") + ":" + defaults.get("view.example") + ":" + theme.get("view.example"));
                iter.remove();
                break;
            }
        }
        System.out.println(keys.contains("view.example") + ":" + theme.containsKey("view.example"));
        System.out.println(defaults.get("view.lazy") + ":" + created);
        System.out.println(defaults.values().contains("ready"));
    }
}
