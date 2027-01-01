import java.io.StringReader;
import javax.swing.text.*;
import javax.swing.text.html.*;

public class SwingStyleSheet {
    public static void main(String[] args) throws Exception {
        CSS.Attribute[] keys = CSS.getAllAttributeKeys();
        int inherited = 0;
        for (CSS.Attribute key : keys) {
            if (CSS.getAttribute(key.toString()) != key) throw new AssertionError(key);
            if (key.isInherited()) inherited++;
        }
        System.out.println(keys.length + "/" + inherited + " " + CSS.Attribute.FONT_SIZE.getDefaultValue());
        StyleSheet sheet = new StyleSheet();
        AttributeSet a = sheet.getDeclaration("color: #224466; background-color: red; font-weight: bold; font-size: 14pt");
        System.out.println(a.getAttribute(CSS.Attribute.FONT_WEIGHT) + " " + sheet.getForeground(a).getRGB() + " " + sheet.getBackground(a).getRGB());
        System.out.println(sheet.getFont(a).isBold() + " " + sheet.getFont(a).getSize());
        sheet.addRule("p { color: red } p.note {color: #112233}");
        sheet.loadRules(new StringReader("div p {font-style: italic}"), null);
        Style style = sheet.getRule("div p.note");
        System.out.println(sheet.getForeground(style).getRGB() + " " + style.getAttribute(CSS.Attribute.FONT_STYLE));
        SimpleAttributeSet attributes = new SimpleAttributeSet();
        sheet.addCSSAttribute(attributes, CSS.Attribute.FONT_WEIGHT, "bold");
        System.out.println(sheet.addCSSAttributeFromHTML(attributes, CSS.Attribute.COLOR, "blue") + " " + sheet.getForeground(attributes).getRGB());
        sheet.setBaseFontSize(3);
        System.out.println(sheet.getPointSize("+1") + " " + sheet.getPointSize(7) + " " + StyleSheet.getIndexOfSize(15f));
        StyleSheet aSheet = new StyleSheet(), bSheet = new StyleSheet();
        System.out.println(sheet.getStyleSheets() == null);
        sheet.addStyleSheet(aSheet);
        sheet.addStyleSheet(bSheet);
        sheet.addStyleSheet(bSheet);
        System.out.println(sheet.getStyleSheets().length + " " + (sheet.getStyleSheets()[0] == bSheet));
        sheet.removeStyleSheet(bSheet);
        System.out.println(sheet.getStyleSheets()[0] == aSheet);
    }
}
