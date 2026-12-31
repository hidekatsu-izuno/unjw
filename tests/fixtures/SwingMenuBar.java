import java.awt.*;
import java.awt.event.*;
import javax.swing.*;

public class SwingMenuBar {
    static class Bar extends JMenuBar {
        int repaints, validations;
        public void revalidate() { validations++; }
        public void repaint() { repaints++; }
        void counts() {
            System.out.println(validations+"/"+repaints);
            validations=repaints=0;
        }
    }
    static class Entry extends JPanel implements MenuElement {
        public Component getComponent() { return this; }
        public MenuElement[] getSubElements() { return new MenuElement[0]; }
        public void menuSelectionChanged(boolean selected) {}
        public void processKeyEvent(KeyEvent e, MenuElement[] path, MenuSelectionManager manager) {}
        public void processMouseEvent(MouseEvent e, MenuElement[] path, MenuSelectionManager manager) {}
    }
    @SuppressWarnings("deprecation")
    public static void main(String[] args) {
        final Bar bar=new Bar();
        System.out.println(bar.getUIClassID()+"/"+bar.getFocusTraversalKeysEnabled()+"/"+bar.isSelected());
        System.out.println((bar.getComponent()==bar)+"/"+bar.isBorderPainted()+"/"+bar.getMargin().left);
        Entry a=new Entry(), b=new Entry();
        JPanel p=new JPanel();
        bar.add(a);
        bar.add(p);
        bar.add(b);
        MenuElement[] items=bar.getSubElements();
        System.out.println(bar.getMenuCount()+"/"+items.length+"/"+(items[0]==a)+"/"+(items[1]==b));
        System.out.println((bar.getComponentAtIndex(-1)==null)+"/"+(bar.getComponentAtIndex(1)==p)+"/"+(bar.getComponentAtIndex(3)==null));
        System.out.println(bar.getComponentIndex(b)+"/"+bar.getComponentIndex(null));
        bar.setSelected(b);
        System.out.println(bar.isSelected()+"/"+bar.getSelectionModel().getSelectedIndex());
        bar.setSelected(new JPanel());
        System.out.println(bar.isSelected());
        bar.addPropertyChangeListener(e->{
            if ("selectionModel".equals(e.getPropertyName()))
                System.out.println(bar.getSelectionModel()==e.getNewValue());
            if ("margin".equals(e.getPropertyName()))
                System.out.println(bar.getMargin().left);
        });
        bar.setSelectionModel(new DefaultSingleSelectionModel());
        bar.repaints=bar.validations=0;
        Insets m=new Insets(1,2,3,4);
        bar.setMargin(m);
        bar.counts();
        System.out.println(bar.getMargin()==m);
        bar.setMargin(new Insets(1,2,3,4));
        bar.counts();
        bar.setBorderPainted(false);
        bar.setBorderPainted(false);
        bar.counts();
    }
}
