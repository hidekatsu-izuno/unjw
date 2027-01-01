import java.awt.*;
import javax.swing.*;
import javax.swing.text.*;

public class SwingStyledViews {
    public static void main(String[] args) throws Exception {
        DefaultStyledDocument doc = new DefaultStyledDocument();
        SimpleAttributeSet style = new SimpleAttributeSet();
        StyleConstants.setBold(style, true);
        StyleConstants.setUnderline(style, true);
        StyleConstants.setForeground(style, Color.RED);
        StyleConstants.setBackground(style, Color.BLUE);
        doc.insertString(0, "hello", style);
        StyledEditorKit kit = new StyledEditorKit();
        ViewFactory factory = kit.getViewFactory();
        BoxView root = (BoxView) factory.create(doc.getDefaultRootElement());
        ParagraphView para = (ParagraphView) factory.create(doc.getParagraphElement(0));
        LabelView label = (LabelView) factory.create(doc.getCharacterElement(0));
        System.out.println(root.getAxis() + "/" + para.getAxis() + "/" + para.getFlowAxis()
                + "/" + para.nextTabStop(12, 0));
        System.out.println(label.getElement().getName() + "/" + label.getStartOffset()
                + "/" + label.getEndOffset() + "/" + label.getText(0, 5).toString());
        System.out.println(label.getFont().isBold() + "/" + label.isUnderline()
                + "/" + label.isStrikeThrough() + "/" + label.isSubscript() + "/" + label.isSuperscript());
        System.out.println(label.getForeground().getRGB() + "/" + label.getBackground().getRGB());
        System.out.println(label.getGlyphPainter() == null);
        System.out.println((label.getPartialSpan(0, 5) > 0) + "/" + (label.getGlyphPainter() != null)
                + "/" + (label.getPreferredSpan(View.Y_AXIS) > 0));
        View part = label.createFragment(1, 4);
        System.out.println(part.getStartOffset() + "/" + part.getEndOffset() + "/" + (part instanceof LabelView));
        BoxView line = new BoxView(label.getElement(), View.X_AXIS);
        line.append(label);
        System.out.println(line.getViewCount() + "/" + (line.getView(0) == label) + "/" + (label.getParent() == line));
        line.remove(0);
        System.out.println(line.getViewCount() + "/" + (label.getParent() == null));
        ComponentView component = new ComponentView(label.getElement());
        System.out.println((component.getComponent() == null) + "/" + component.getPreferredSpan(View.X_AXIS));
    }
}
