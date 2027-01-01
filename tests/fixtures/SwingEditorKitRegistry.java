import javax.swing.JEditorPane;
import javax.swing.text.DefaultEditorKit;
import javax.swing.text.EditorKit;

public class SwingEditorKitRegistry {
    static final String TYPE = "text/x-custom";
    public static class Custom extends DefaultEditorKit {
        static int created;
        public Custom() { created++; }
        public String getContentType() { return TYPE; }
    }
    public static class Broken extends DefaultEditorKit {
        public Broken() { throw new IllegalStateException(); }
    }
    public static void main(String[] args) {
        for (String mime : new String[] {"text/plain", "text/html", "text/rtf", "application/rtf", TYPE}) {
            System.out.println(mime + "/" + JEditorPane.getEditorKitClassNameForContentType(mime));
        }
        EditorKit plain = JEditorPane.createEditorKitForContentType("text/plain");
        System.out.println(plain.getClass().getName() + "/" + plain.getContentType());
        JEditorPane pane = new JEditorPane();
        System.out.println(JEditorPane.createEditorKitForContentType(TYPE) == null);
        System.out.println(pane.getEditorKitForContentType(TYPE) == pane.getEditorKitForContentType(TYPE));
        JEditorPane.registerEditorKitForContentType(TYPE, Custom.class.getName());
        EditorKit a = JEditorPane.createEditorKitForContentType(TYPE);
        EditorKit b = JEditorPane.createEditorKitForContentType(TYPE);
        System.out.println((a instanceof Custom) + "/" + (a == b) + "/" + Custom.created);
        EditorKit local = pane.getEditorKitForContentType(TYPE);
        System.out.println((local instanceof Custom) + "/" + (local == a) + "/" +
                (local == pane.getEditorKitForContentType(TYPE)));
        JEditorPane.registerEditorKitForContentType(TYPE, Custom.class.getName(), null);
        System.out.println((JEditorPane.createEditorKitForContentType(TYPE) instanceof Custom)
                + "/" + Custom.created);
        JEditorPane.registerEditorKitForContentType(TYPE, Broken.class.getName(),
                SwingEditorKitRegistry.class.getClassLoader());
        System.out.println(JEditorPane.createEditorKitForContentType(TYPE) == null);
        System.out.println(pane.getEditorKitForContentType(TYPE) == local);
        pane.setEditorKitForContentType(TYPE, plain);
        System.out.println(pane.getEditorKitForContentType(TYPE) == plain);
        JEditorPane.registerEditorKitForContentType(TYPE, "missing.editor.Kit");
        System.out.println(JEditorPane.createEditorKitForContentType(TYPE) == null);
        try { JEditorPane.registerEditorKitForContentType(TYPE, null); }
        catch (NullPointerException ex) { System.out.println("null-name"); }
        try { pane.getEditorKitForContentType(null); }
        catch (NullPointerException ex) { System.out.println("null-type"); }
    }
}
