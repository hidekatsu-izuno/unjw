import java.awt.Rectangle;
import javax.swing.text.*;

public class SwingTextInsets extends BoxView {
    SwingTextInsets(Element elem) { super(elem, Y_AXIS); }

    void printInsets() {
        Rectangle input = new Rectangle(4, 6, 80, 50);
        Rectangle inside = getInsideAllocation(input);
        System.out.println(getTopInset() + ":" + getLeftInset() + ":" +
                getBottomInset() + ":" + getRightInset());
        System.out.println(input.x + ":" + input.y + ":" + inside.x + ":" +
                inside.y + ":" + inside.width + ":" + inside.height);
        System.out.println(isBefore(0, inside.y - 1, inside) + ":" +
                isAfter(100, inside.y + inside.height, inside) + ":" +
                isAfter(0, inside.y + inside.height + 1, inside));
    }

    void inspect() {
        setInsets((short)2, (short)4, (short)7, (short)3);
        printInsets();
        SimpleAttributeSet attrs = new SimpleAttributeSet();
        StyleConstants.setSpaceAbove(attrs, 2.8f);
        StyleConstants.setSpaceBelow(attrs, 3.1f);
        StyleConstants.setLeftIndent(attrs, -4.9f);
        StyleConstants.setRightIndent(attrs, 5.7f);
        setParagraphInsets(attrs);
        printInsets();
        System.out.println(getInsideAllocation(null) == null);
        System.out.println(isAllocationValid());
        setSize(100, 90);
        System.out.println(isAllocationValid());
        layoutChanged(Y_AXIS);
        System.out.println(isLayoutValid(X_AXIS) + ":" + isLayoutValid(Y_AXIS));
    }

    public static void main(String[] args) {
        new SwingTextInsets(new PlainDocument().getDefaultRootElement()).inspect();
    }
}
