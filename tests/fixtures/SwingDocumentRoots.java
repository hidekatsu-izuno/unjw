import java.util.Hashtable;
import javax.swing.text.*;

public class SwingDocumentRoots {
    static void dump(AbstractDocument doc) {
        Element[] roots = doc.getRootElements();
        Element root = doc.getBidiRootElement();
        System.out.println(roots.length + "/" + (roots[0] == doc.getDefaultRootElement()) + "/"
            + (roots[1] == root) + "/" + root.getName());
        for (int i = 0; i < root.getElementCount(); i++) {
            Element run = root.getElement(i);
            System.out.println(run.getName() + "/" + run.getStartOffset() + "-" + run.getEndOffset()
                + "/" + StyleConstants.getBidiLevel(run.getAttributes()));
        }
    }
    public static void main(String[] args) throws Exception {
        PlainDocument doc = new PlainDocument();
        dump(doc);
        Element root = doc.getBidiRootElement();
        doc.insertString(0, "ab \u05d0\u05d1 cd", null);
        System.out.println(doc.getBidiRootElement() == root);
        dump(doc);
        doc.remove(3, 2);
        dump(doc);
        Hashtable<Object,Object> props = new Hashtable<>();
        props.put("name", "sample");
        doc.setDocumentProperties(props);
        doc.putProperty("number", 23);
        System.out.println((doc.getDocumentProperties() == props) + "/" + doc.getProperty("name")
            + "/" + props.get("number"));
        doc.putProperty("number", null);
        System.out.println(props.containsKey("number"));
        doc.setDocumentProperties(null);
        System.out.println(doc.getDocumentProperties().isEmpty() + "/" + doc.getProperty("name"));
        DefaultStyledDocument styled = new DefaultStyledDocument();
        styled.insertString(0, "\u05d0\u05d1 12\nABC", null);
        dump(styled);
    }
}
