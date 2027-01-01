import java.util.Vector;
import javax.swing.text.html.parser.*;

public class SwingContentModel {
    public static void main(String[] args) throws Exception {
        DTD d = DTD.getDTD("model");
        ContentModel left = new ContentModel('?', new ContentModel(d.p));
        left.next = new ContentModel(d.head);
        for (char op : new char[]{',', '|', '&'}) {
            ContentModel m = new ContentModel(op, left);
            Vector<Element> elements = new Vector<>();
            m.getElements(elements);
            System.out.println(m + "/" + m.first(d.p) + "/" + m.first(d.head)
                + "/" + m.first(d.body) + "/" + m.first() + "/" + m.empty() + "/" + elements);
        }
        for (char op : new char[]{'*', '+', '?'}) {
            ContentModel m = new ContentModel(op, new ContentModel(d.html));
            System.out.println(m + "/" + m.first() + "/" + m.empty());
        }
    }
}
