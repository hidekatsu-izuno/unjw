import javax.swing.text.*;

public class SwingElementIterator {
    static void show(ElementIterator it, Element e) {
        System.out.println(it.depth() + "/" + (e == null ? "-" : e.getName() + "/" + e.getStartOffset()));
    }
    public static void main(String[] args) throws Exception {
        PlainDocument d = new PlainDocument();
        d.insertString(0, "one\ntwo\nthree", null);
        ElementIterator it = new ElementIterator(d);
        show(it, it.previous());
        show(it, it.current());
        show(it, it.next());
        ElementIterator other = (ElementIterator)it.clone();
        show(it, it.next());
        show(it, it.previous());
        show(it, it.current());
        show(other, other.current());
        show(it, it.next());
        show(it, it.next());
        show(it, it.previous());
        show(it, it.first());
        show(other, other.next());
        ElementIterator leaf = new ElementIterator(d.getDefaultRootElement().getElement(0));
        show(leaf, leaf.next());
        show(leaf, leaf.current());
        show(leaf, leaf.next());
    }
}
