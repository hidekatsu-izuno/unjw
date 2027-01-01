import javax.swing.*;

public class SwingLazyDefaults {
    public static void main(String[] args) throws Exception {
        UIDefaults d = new UIDefaults();
        d.put("keys", new UIDefaults.LazyInputMap(new Object[]{"ctrl X", "cut"}));
        InputMap keys = (InputMap)d.get("keys");
        System.out.println(keys.get(KeyStroke.getKeyStroke("ctrl X")) + ":" + (keys == d.get("keys")));
        System.out.println(new UIDefaults.LazyInputMap(null).createValue(d));
        try (java.io.InputStream stream = SwingLazyDefaults.class.getResourceAsStream("/swing-icon.png")) {
            System.out.println(stream != null && stream.read() == 137);
        }
        Object lazy = LookAndFeel.makeIcon(SwingLazyDefaults.class, "/swing-icon.png");
        System.out.println(((UIDefaults.LazyValue) lazy).createValue(d) instanceof ImageIcon);
        d.put("image", lazy);
        System.out.println(d.get("image") instanceof Icon);
        Icon image = d.getIcon("image");
        System.out.println(image.getIconWidth() + "x" + image.getIconHeight() + ":" + (image == d.getIcon("image")));
        d.put("missing", LookAndFeel.makeIcon(SwingLazyDefaults.class, "/missing.png"));
        System.out.println(d.get("missing"));
        d.put("UI", "javax.swing.plaf.basic.BasicButtonUI");
        System.out.println(d.getUIClass("UI") + ":" + d.getUIClass("UI", SwingLazyDefaults.class.getClassLoader()));
        d.put("UI", "java.lang.String");
        System.out.println(d.getUIClass("UI"));
        d.put("UI", "no.such.Type");
        System.out.println(d.getUIClass("UI"));
        System.out.println(new UIManager.LookAndFeelInfo("name", "type"));
    }
}
