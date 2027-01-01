import javax.swing.text.*;
public class SwingStyledRemove extends DefaultStyledDocument {
    SwingStyledRemove(Content data) { super(data, new StyleContext()); }
    void reject(Element e) {
        try { removeElement(e); }
        catch (IllegalArgumentException x) { System.out.println(x.getMessage()); }
    }
    void show() throws Exception {
        System.out.println(getDefaultRootElement().getElementCount()+"/"+getLength()+"/"
            +getContent().getString(0,getContent().length()).replace('\n','|'));
    }
    public static void main(String[] args) throws Exception {
        SwingStyledRemove d = new SwingStyledRemove(new StringContent());
        d.reject(d.getDefaultRootElement());
        d.reject(new DefaultStyledDocument().getCharacterElement(0));
        d.reject(d.getParagraphElement(0));
        d.insertString(0,"abc\ndef\nghi",null);
        d.show();
        d.removeElement(d.getParagraphElement(5));
        d.show();
        d.removeElement(d.getParagraphElement(d.getLength()));
        d.show();
        SimpleAttributeSet a = new SimpleAttributeSet();
        StyleConstants.setBold(a,true);
        d.setCharacterAttributes(1,1,a,false);
        d.removeElement(d.getCharacterElement(1));
        d.show();
    }
}
