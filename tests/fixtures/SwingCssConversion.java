import java.awt.Color;
import javax.swing.text.*;
import javax.swing.text.html.*;

public class SwingCssConversion {
    public static void main(String[] args) {
        StyleSheet sheet = new StyleSheet();
        AttributeSet a = sheet.addAttribute(sheet.getEmptySet(), StyleConstants.Bold, Boolean.TRUE);
        System.out.println(a.isDefined(StyleConstants.Bold) + "/" + a.isDefined(CSS.Attribute.FONT_WEIGHT)
                + "/" + StyleConstants.isBold(a) + "/" + a.getAttribute(CSS.Attribute.FONT_WEIGHT));
        SimpleAttributeSet more = new SimpleAttributeSet();
        StyleConstants.setItalic(more, true);
        StyleConstants.setForeground(more, Color.RED);
        StyleConstants.setAlignment(more, StyleConstants.ALIGN_CENTER);
        StyleConstants.setFontSize(more, 18);
        AttributeSet combined = sheet.addAttributes(a, more);
        System.out.println(StyleConstants.isItalic(combined) + "/" + sheet.getForeground(combined).getRGB()
                + "/" + combined.getAttribute(CSS.Attribute.TEXT_ALIGN) + "/" + sheet.getFont(combined).getSize());
        System.out.println(a.getAttributeCount() + "/" + combined.getAttributeCount());
        AttributeSet noBold = sheet.removeAttribute(combined, StyleConstants.Bold);
        System.out.println(noBold.isDefined(CSS.Attribute.FONT_WEIGHT) + "/" + StyleConstants.isBold(noBold));
        System.out.println(sheet.removeAttributes(noBold, noBold).getAttributeCount());
        SimpleAttributeSet html = new SimpleAttributeSet();
        html.addAttribute(HTML.Tag.B, SimpleAttributeSet.EMPTY);
        System.out.println(sheet.addAttribute(html, StyleConstants.Bold, Boolean.FALSE).isDefined(HTML.Tag.B));
    }
}
