import java.awt.Container;
import java.awt.Graphics;
import java.awt.image.BufferedImage;
import java.io.StringReader;
import java.net.URL;
import javax.swing.JPanel;
import javax.swing.text.*;
import javax.swing.text.html.*;

public class SwingCssList {
    static final class Item extends LabelView {
        final AttributeSet attrs;
        Item(Element e, AttributeSet a) { super(e); attrs = a; }
        public AttributeSet getAttributes() { return attrs; }
    }
    static final class ListHost extends LabelView {
        final Container host = new JPanel();
        final Item item;
        ListHost(Element e, AttributeSet attrs) {
            super(e);
            item = new Item(e.getElement(0), attrs);
            item.setParent(this);
        }
        public View getView(int index) { return item; }
        public Container getContainer() { return host; }
    }
    static boolean draw(Element element, StyleSheet sheet, String type) {
        AttributeSet attrs = sheet.getDeclaration("list-style-type: " + type + "; color: blue");
        ListHost list = new ListHost(element, attrs);
        StyleSheet.ListPainter painter = sheet.getListPainter(attrs);
        BufferedImage image = new BufferedImage(96, 48, BufferedImage.TYPE_INT_ARGB);
        Graphics g = image.getGraphics();
        painter.paint(g, 70, 5, 24, 22, list, 0);
        g.dispose();
        for (int y = 0; y < image.getHeight(); y++)
            for (int x = 0; x < 70; x++)
                if (image.getRGB(x, y) != 0) return true;
        return false;
    }
    public static void main(String[] args) throws Exception {
        HTMLEditorKit kit = new HTMLEditorKit();
        HTMLDocument doc = (HTMLDocument) kit.createDefaultDocument();
        kit.read(new StringReader("<ol id='list' start='2'><li value='7'>one</li></ol>"), doc, 0);
        Element list = doc.getElement("list");
        StyleSheet sheet = new StyleSheet();
        for (String type : new String[]{"square", "disc", "circle", "none", "decimal", "upper-roman", "lower-alpha"}) {
            System.out.println(type + "/" + draw(list, sheet, type));
        }
        sheet.addRule("p, div {color: red} p.note {color: blue}");
        Style note = sheet.getRule("p.note");
        System.out.println(sheet.getForeground(note).getRGB());
        sheet.removeStyle("p.note");
        System.out.println(sheet.getForeground(note).getRGB());
        sheet.importStyleSheet(new URL("file:/unjw-missing-style-sheet.css"));
        System.out.println(sheet.getForeground(sheet.getRule("div")).getRGB());
    }
}
