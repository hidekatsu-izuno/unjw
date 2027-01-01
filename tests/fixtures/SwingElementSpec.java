import javax.swing.text.*;
import javax.swing.text.DefaultStyledDocument.ElementSpec;

public class SwingElementSpec extends DefaultStyledDocument {
    void check() {
        SimpleAttributeSet a = new SimpleAttributeSet();
        StyleConstants.setBold(a, true);
        char[] input = "abcd".toCharArray();
        ElementSpec e = new ElementSpec(a, ElementSpec.ContentType, input, 1, 2);
        input[1] = 'x';
        e.getArray()[2] = 'y';
        System.out.println(e + "/" + new String(e.getArray()) + "/" + e.getOffset()
                + "/" + (e.getAttributes() == a));
        for (short i = 0; i < 4; i++) {
            e.setType(i);
            e.setDirection((short)(4 + i));
            System.out.println(e.getType() + "/" + e.getDirection() + "/" + e);
        }
        e = new ElementSpec(null, ElementSpec.EndTagType);
        System.out.println(e + "/" + (e.getArray() == null));
        System.out.println(new ElementSpec(a, (short)8, 9));
        writeLock();
        try {
            Element run = getCharacterElement(0);
            MutableAttributeSet attrs = (MutableAttributeSet)run.getAttributes();
            StyleConstants.setItalic(attrs, true);
            for (boolean replace : new boolean[]{false, true}) {
                AttributeUndoableEdit edit = new AttributeUndoableEdit(run, a, replace);
                if (replace) attrs.removeAttributes(attrs);
                attrs.addAttributes(a);
                edit.undo();
                System.out.println(StyleConstants.isBold(attrs) + "/" + StyleConstants.isItalic(attrs));
                edit.redo();
                System.out.println(StyleConstants.isBold(attrs) + "/" + StyleConstants.isItalic(attrs));
                edit.undo();
            }
        } finally {
            writeUnlock();
        }
    }
    public static void main(String[] args) { new SwingElementSpec().check(); }
}
