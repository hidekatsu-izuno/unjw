import javax.swing.text.*;
import javax.swing.event.*;

public class SwingElements {
    static void show(Element root, PlainDocument doc) {
        System.out.println(root.getName() + " " + root.isLeaf() + " " + root.getStartOffset() + "/" +
            root.getEndOffset() + " " + root.getElementCount() + " " +
            (root == doc.getDefaultRootElement()) + " " + (root.getParentElement() == null));
        for (int i = 0; i < root.getElementCount(); i++) {
            Element line = root.getElement(i);
            System.out.println(line.getName() + " " + line.isLeaf() + " " + line.getStartOffset() +
                "/" + line.getEndOffset() + " " + (line.getDocument() == doc) + " " +
                (line.getParentElement() == root) + " " + (doc.getParagraphElement(line.getStartOffset()) == line) +
                " " + line.getElementCount() + " " + line.getElementIndex(0) + " " + line.getElement(0));
        }
        for (int i = -1; i <= doc.getLength()+2; i++) System.out.print(root.getElementIndex(i));
        System.out.println(" " + root.getElement(root.getElementCount()));
    }
    public static void main(String[] args) throws Exception {
        PlainDocument doc = new PlainDocument();
        Document model = doc;
        Element root = model.getDefaultRootElement();
        show(root, doc);
        doc.addDocumentListener(new DocumentListener() {
            public void insertUpdate(DocumentEvent e) { show(root, doc); }
            public void removeUpdate(DocumentEvent e) { show(root, doc); }
            public void changedUpdate(DocumentEvent e) { throw new AssertionError(); }
        });
        doc.insertString(0,"a\n\ud83d\ude03\n\nb",null);
        Element line = root.getElement(1);
        doc.insertString(1,"xy",null);
        System.out.println(line.getStartOffset() + "/" + line.getEndOffset() + " " + (line == root.getElement(1)));
        doc.remove(1,6);
        doc.insertString(doc.getLength(),"\n",null);
        doc.remove(0,doc.getLength());
        try { root.getElement(-1); }
        catch (ArrayIndexOutOfBoundsException e) { System.out.println("negative"); }
    }
}
