import java.awt.*;
import java.beans.*;
import java.util.Locale;
import javax.swing.*;

public class SwingUIDefaults {
    static int lazy;
    static int active;
    public static void main(String[] args) {
        UIDefaults d = new UIDefaults(new Object[]{
            "number", 17, "yes", Boolean.TRUE, "title", "hello",
            "dim", new Dimension(4,7), "insets", new Insets(1,2,3,4), "color", Color.blue,
            "once", (UIDefaults.LazyValue)t -> "lazy" + (++lazy),
            "always", (UIDefaults.ActiveValue)t -> "value" + (++active)
        });
        System.out.println(d.getInt("number") + "/" + d.getInt("yes") + "/" + d.getBoolean("yes")
            + "/" + d.getBoolean("number") + "/" + d.getString("title",Locale.JAPAN));
        System.out.println(d.getDimension("dim").height + "/" + d.getInsets("insets", Locale.US).bottom
            + "/" + (d.getColor("color")==Color.blue) + "/" + d.getIcon("title") + "/" + d.getFont("title"));
        for (int i=0;i<2;i++) {
            System.out.println(d.get("once") + "/" + d.get("always",Locale.US));
        }
        d.setDefaultLocale(Locale.JAPAN);
        System.out.println(d.getDefaultLocale()==Locale.JAPAN);
        PropertyChangeListener log=e->System.out.println(e.getPropertyName()+"/"+e.getOldValue()+"/"+e.getNewValue());
        d.addPropertyChangeListener(log);
        d.put("title","updated");
        d.put("title","updated");
        System.out.println(d.put("title",null));
        d.putDefaults(new Object[]{"title","new","number",null});
        System.out.println(d.getInt("number") + "/" + d.getString("title"));
        d.removePropertyChangeListener(log);
        System.out.println(d.getPropertyChangeListeners().length);
        System.out.println(new UIDefaults(4,0.5f).size());
    }
}
