import javax.swing.UIDefaults;
import java.util.*;

public class SwingDefaultsKeys {
    public static void main(String[] args) {
        UIDefaults d = new UIDefaults();
        d.put("a", 1);
        d.put("b", 2);
        Set<Object> keys = d.keySet();
        Iterator<Object> it = keys.iterator();
        d.put("c", 3);
        Object current = it.next();
        it.remove();
        System.out.println(keys.size() + ":" + d.containsKey(current));
        try { it.remove(); } catch (IllegalStateException e) { System.out.println("twice"); }
        System.out.println(it.hasNext() + ":" + it.next().equals("c") + ":" + it.hasNext());
        try { it.next(); } catch (NoSuchElementException e) { System.out.println("done"); }
        System.out.println(keys.remove("c"));
        keys.clear();
        System.out.println(d.size());
    }
}
