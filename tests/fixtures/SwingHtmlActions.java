import java.awt.event.ActionEvent;
import java.io.StringReader;
import javax.swing.Action;
import javax.swing.JEditorPane;
import javax.swing.text.Element;
import javax.swing.text.html.HTML.Tag;
import javax.swing.text.html.HTMLDocument;
import javax.swing.text.html.HTMLEditorKit;

public class SwingHtmlActions extends HTMLEditorKit.InsertHTMLTextAction {
    SwingHtmlActions() {
        super("test", "<b>bold</b>", Tag.TR, Tag.TD, Tag.P, Tag.B);
    }
    protected void insertHTML(JEditorPane pane, HTMLDocument doc, int offset,
                              String text, int pop, int push, Tag tag) {
        System.out.println(offset + "/" + text + "/" + pop + "/" + push + "/" + tag);
    }
    void inspect(JEditorPane pane, int offset) {
        HTMLDocument doc = getHTMLDocument(pane);
        System.out.println(getHTMLEditorKit(pane) == pane.getEditorKit());
        for (Element element : getElementsAt(doc, offset)) System.out.print(element.getName() + " ");
        System.out.println();
        for (Tag tag : new Tag[]{Tag.HTML, Tag.BODY, Tag.P, Tag.TABLE}) {
            Element element = findElementMatchingTag(doc, offset, tag);
            System.out.println((element == null ? "-" : element.getName()) + "/" + elementCountToTag(doc, offset, tag));
        }
        pane.setCaretPosition(offset);
        actionPerformed(new ActionEvent(pane, ActionEvent.ACTION_PERFORMED, "test"));
    }
    public static void main(String[] args) throws Exception {
        SwingHtmlActions test = new SwingHtmlActions();
        JEditorPane pane = new JEditorPane();
        try { test.getHTMLDocument(pane); }
        catch (IllegalArgumentException e) { System.out.println(e.getMessage()); }
        try { test.getHTMLEditorKit(pane); }
        catch (IllegalArgumentException e) { System.out.println(e.getMessage()); }
        HTMLEditorKit kit = new HTMLEditorKit();
        pane.setEditorKit(kit);
        kit.read(new StringReader("<p>abc</p><p>def</p>"), pane.getDocument(), 0);
        test.inspect(pane, 2);
        test.inspect(pane, 5);
        int count = 0;
        for (Action a : kit.getActions()) {
            String key = (String)a.getValue(Action.NAME);
            if (key.startsWith("Insert") || key.endsWith("-link-action")) count++;
        }
        System.out.println(count);
    }
}
