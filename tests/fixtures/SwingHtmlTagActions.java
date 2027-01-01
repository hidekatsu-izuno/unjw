import javax.swing.text.*;
import javax.swing.text.html.*;
import javax.swing.*;

public class SwingHtmlTagActions extends HTMLDocument.HTMLReader {
    SwingHtmlTagActions(HTMLDocument doc) { doc.super(0); }
    void check() throws Exception {
        ParagraphAction p = new ParagraphAction();
        SimpleAttributeSet a = new SimpleAttributeSet();
        p.start(HTML.Tag.P, a);
        System.out.println(parseBuffer.size() + "/" + a.getAttribute(StyleConstants.NameAttribute));
        CharacterAction inline = new CharacterAction();
        a = new SimpleAttributeSet();
        a.addAttribute(HTML.Attribute.ID, "nest");
        inline.start(HTML.Tag.EM, a);
        a.addAttribute(HTML.Attribute.ID, "new");
        pushCharacterStyle();
        charAttr.addAttribute("extra", "x");
        popCharacterStyle();
        addContent("hello".toCharArray(), 1, 3);
        DefaultStyledDocument.ElementSpec es = parseBuffer.lastElement();
        AttributeSet em = (AttributeSet) es.getAttributes().getAttribute(HTML.Tag.EM);
        System.out.println(em.getAttribute(HTML.Attribute.ID) + "/" + charAttr.isDefined("extra") + "/" +
                es.getType() + "/" + new String(es.getArray(), es.getOffset(), es.getLength()));
        inline.end(HTML.Tag.EM);
        System.out.println(charAttr.isDefined(HTML.Tag.EM));
        FormAction f = new FormAction();
        a = new SimpleAttributeSet();
        a.addAttribute(HTML.Attribute.VALUE, "abc");
        a.addAttribute(HTML.Attribute.MAXLENGTH, "4");
        f.start(HTML.Tag.INPUT, a);
        Document input = (Document) a.getAttribute(StyleConstants.ModelAttribute);
        input.insertString(3, "de", null);
        input.insertString(3, "d", null);
        System.out.println(a.getAttribute(HTML.Attribute.TYPE) + "/" + input.getText(0, input.getLength()));
        a = new SimpleAttributeSet();
        f.start(HTML.Tag.TEXTAREA, a);
        handleText("hello".toCharArray(), 0);
        f.end(HTML.Tag.TEXTAREA);
        Document area = (Document) a.getAttribute(StyleConstants.ModelAttribute);
        System.out.println(area.getText(0, area.getLength()));
        a = new SimpleAttributeSet();
        f.start(HTML.Tag.SELECT, a);
        ComboBoxModel<?> choices = (ComboBoxModel<?>) a.getAttribute(StyleConstants.ModelAttribute);
        f.start(HTML.Tag.OPTION, new SimpleAttributeSet());
        handleText("one".toCharArray(), 0);
        f.end(HTML.Tag.OPTION);
        SimpleAttributeSet option = new SimpleAttributeSet();
        option.addAttribute(HTML.Attribute.SELECTED, "selected");
        f.start(HTML.Tag.OPTION, option);
        handleText("two".toCharArray(), 0);
        f.end(HTML.Tag.OPTION);
        f.end(HTML.Tag.SELECT);
        System.out.println(choices.getSize() + "/" + choices.getElementAt(0) + "/" + choices.getSelectedItem());
        p.end(HTML.Tag.P);
        System.out.println(parseBuffer.lastElement().getType());
    }
    public static void main(String[] args) throws Exception {
        new SwingHtmlTagActions(new HTMLDocument()).check();
    }
}
