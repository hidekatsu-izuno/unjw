import javax.swing.text.*;

public class SwingElementBuffer extends DefaultStyledDocument {
    ElementSpec text(String value, boolean bold) {
        SimpleAttributeSet a = new SimpleAttributeSet();
        StyleConstants.setBold(a, bold);
        return new ElementSpec(a, ElementSpec.ContentType, value.toCharArray(), 0, value.length());
    }
    void run() throws Exception {
        System.out.println(buffer.getRootElement() == getDefaultRootElement());
        insert(0, new ElementSpec[]{text("abc",true),text("def",false)});
        System.out.println(getText(0,getLength()) + "/" + getLength());
        System.out.println(StyleConstants.isBold(getCharacterElement(1).getAttributes())
                + "/" + StyleConstants.isBold(getCharacterElement(4).getAttributes()));
        writeLock();
        try {
            Element original = getCharacterElement(1);
            Element copy = buffer.clone(getParagraphElement(1), original);
            System.out.println(copy.isLeaf() + "/" + (copy.getParentElement() == getParagraphElement(1))
                    + "/" + copy.getStartOffset() + "/" + copy.getEndOffset()
                    + "/" + StyleConstants.isBold(copy.getAttributes()));
            Element branch = buffer.clone(getDefaultRootElement(), getParagraphElement(1));
            System.out.println(branch.getStartOffset() + "/" + branch.getEndOffset()
                    + "/" + (branch.getElement(0).getParentElement() == branch));
        } finally {
            writeUnlock();
        }
        Element r = createDefaultRoot();
        System.out.println(r.getName() + "/" + r.getElementCount() + "/" + r.getEndOffset());
        create(new ElementSpec[]{
            new ElementSpec(null,ElementSpec.StartTagType),
            new ElementSpec(null,ElementSpec.StartTagType),
            text("ab\n",false),
            new ElementSpec(null,ElementSpec.EndTagType),
            new ElementSpec(null,ElementSpec.StartTagType),
            text("cd",true),
            new ElementSpec(null,ElementSpec.EndTagType)
        });
        System.out.println(getText(0, getLength()).replace('\n','|') + "/" +
            StyleConstants.isBold(getCharacterElement(3).getAttributes()));
    }
    public static void main(String[] args) throws Exception { new SwingElementBuffer().run(); }
}
