import java.awt.Font;
import java.awt.font.FontRenderContext;
import java.awt.font.LineBreakMeasurer;
import java.awt.font.TextAttribute;
import java.text.AttributedString;

// JDK-8221279
public class ForcedBreakProbe {
    static void check(String character) {
        AttributedString text = new AttributedString("#a" + character + "z#");
        text.addAttribute(TextAttribute.FONT, new Font("Dialog", Font.PLAIN, 12));
        int end = 2 + character.length();
        LineBreakMeasurer lines = new LineBreakMeasurer(text.getIterator(null, 1, end + 1),
                new FontRenderContext(null, true, true));
        lines.setPosition(2);
        if (lines.nextLayout(.1f, end + 1, true) != null || lines.getPosition() != 2)
            throw new AssertionError("whole word");
        if (lines.nextOffset(.1f) != end || lines.getPosition() != 2)
            throw new AssertionError("offset " + lines.nextOffset(.1f));
        if (lines.nextLayout(.1f).getCharacterCount() != character.length()
                || lines.getPosition() != end || lines.nextOffset(.1f) != end + 1)
            throw new AssertionError("layout");
    }

    public static void main(String[] args) {
        check("\ud834\udd34");
        check("\ud83d\ude00");
        check("a\u0301");
        check("a");
    }
}
