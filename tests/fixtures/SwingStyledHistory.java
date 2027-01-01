import javax.swing.text.*;
import javax.swing.undo.*;

public class SwingStyledHistory {
    static void show(StyledDocument d) throws Exception {
        Element r = d.getDefaultRootElement();
        String text = d.getText(0,d.getLength()).replace('\n','|');
        System.out.println(text+"/"+r.getElementCount()+"/"+r.getEndOffset());
        for (int i=0;i<d.getLength();i++) {
            Element e = d.getCharacterElement(i);
            System.out.print(StyleConstants.isBold(e.getAttributes()) ? 'B' : '-');
        }
        System.out.println("/"+d.getLogicalStyle(0).getName()+"/"+
            StyleConstants.getAlignment(d.getParagraphElement(0).getAttributes()));
    }
    public static void main(String[] args) throws Exception {
        DefaultStyledDocument d = new DefaultStyledDocument();
        Style style = d.addStyle("body", d.getStyle("default"));
        UndoManager m = new UndoManager();
        d.addUndoableEditListener(m);
        SimpleAttributeSet a = new SimpleAttributeSet();
        StyleConstants.setBold(a,true);
        d.insertString(0,"abc\ndef",a);
        d.setCharacterAttributes(1,4,new SimpleAttributeSet(),true);
        d.setLogicalStyle(0,style);
        a.removeAttributes(a);
        StyleConstants.setAlignment(a,StyleConstants.ALIGN_RIGHT);
        d.setParagraphAttributes(0,0,a,false);
        d.remove(2,3);
        show(d);
        for(int i=0;i<5;i++){m.undo(); show(d);}
        for(int i=0;i<5;i++){m.redo(); show(d);}
        System.out.println(m.canUndo()+"/"+m.canRedo());
    }
}
