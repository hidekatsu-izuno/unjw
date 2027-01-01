import javax.swing.*;
import javax.swing.text.*;
public class SwingPasswordEdits {
    public static void main(String[] args) throws Exception {
        JPasswordField field = new JPasswordField("sample");
        Segment old = new Segment();
        field.getDocument().getText(0,6,old);
        field.setText("x");
        System.out.println(field.getPassword().length + "/" + (old.array[old.offset+4] == 0));
        field.setText("other");
        ((AbstractDocument)field.getDocument()).setDocumentFilter(new DocumentFilter() {
            public void replace(FilterBypass fb,int offset,int length,String s,AttributeSet a) throws BadLocationException {
                System.out.println(fb.getDocument().getText(offset,length));
                super.replace(fb,offset,length,s,a);
            }
        });
        field.setText("new");
        field.setEchoChar('#');
        field.updateUI();
        System.out.println(field.getEchoChar() + "/" + new String(field.getPassword()));
    }
}
