import javax.swing.*;
import java.awt.event.*;
public class SwingLabelKeys {
    static class Target extends JComponent {public void requestFocus() {System.out.println("target");}}
    static class Label extends JLabel {
        boolean focused;
        public void requestFocus() {focused=true;System.out.println("label");}
        public boolean hasFocus(){return focused;}
    }
    public static void main(String[] args) {
        Label label=new Label();
        label.setLabelFor(new Target());
        label.setDisplayedMnemonic('x');
        InputMap input=SwingUtilities.getUIInputMap(label,JComponent.WHEN_IN_FOCUSED_WINDOW);
        KeyStroke down=KeyStroke.getKeyStroke(KeyEvent.VK_X,InputEvent.ALT_DOWN_MASK);
        System.out.println(input.get(down));
        ActionMap actions=label.getActionMap();
        ActionEvent press=new ActionEvent(label,ActionEvent.ACTION_PERFORMED,"x");
        actions.get("press").actionPerformed(press);
        KeyStroke up=KeyStroke.getKeyStroke(KeyEvent.VK_X,0,true);
        System.out.println(label.getInputMap().get(up));
        actions.get("release").actionPerformed(press);
        System.out.println(label.getInputMap().get(up));
        label.setDisplayedMnemonic('y');
        System.out.println(input.get(down));
        label.setLabelFor(null);
        System.out.println(input.size());
    }
}
