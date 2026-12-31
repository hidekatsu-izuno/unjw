import javax.swing.*;
import java.awt.event.*;

public class SwingMenuKeys {
    static class Bar extends JMenuBar {
        boolean dispatch(KeyStroke stroke, KeyEvent event) {
            return processKeyBinding(stroke,event,WHEN_IN_FOCUSED_WINDOW,true);
        }
    }
    static class Item extends JMenuItem {
        boolean hit;
        Item(String text,boolean hit){super(text);this.hit=hit;}
        protected boolean processKeyBinding(KeyStroke key,KeyEvent event,int condition,boolean pressed) {
            System.out.println(getText()+"/"+key.getKeyCode()+"/"+condition+"/"+pressed);
            return hit;
        }
    }
    public static void main(String[] args){
        Bar bar=new Bar();
        JMenu menu=bar.add(new JMenu("File"));
        Item hidden=new Item("hidden",true);
        hidden.setVisible(false);
        menu.add(hidden);
        menu.add(new Item("first",false));
        Item second=new Item("second",true);
        menu.add(second);
        menu.add(new Item("last",false));
        KeyStroke key=KeyStroke.getKeyStroke(KeyEvent.VK_O,0);
        KeyEvent e=new KeyEvent(bar,401,123,0,KeyEvent.VK_O,'o');
        System.out.println(bar.dispatch(key,e));
        second.setEnabled(false);
        System.out.println(bar.dispatch(key,e));
        menu.setEnabled(false);
        System.out.println(bar.dispatch(key,e));
    }
}
