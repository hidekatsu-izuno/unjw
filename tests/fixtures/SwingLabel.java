import javax.swing.*;
public class SwingLabel extends JLabel {
    static class Field extends JComponent {}
    public static void main(String[] args) {
        SwingLabel label=new SwingLabel();
        System.out.println(label.getDisplayedMnemonic()+"/"+label.getDisplayedMnemonicIndex());
        label.addPropertyChangeListener(e->{
            String key=e.getPropertyName();
            if ("displayedMnemonic".equals(key) || "displayedMnemonicIndex".equals(key) || "text".equals(key))
                System.out.println(key+"/"+e.getOldValue()+"/"+e.getNewValue());
        });
        label.setText("🗂école");
        label.setDisplayedMnemonic((int)'É');
        System.out.println(label.getDisplayedMnemonicIndex());
        label.setText("Next");
        label.setDisplayedMnemonic('x');
        label.setDisplayedMnemonicIndex(0);
        try {label.setDisplayedMnemonicIndex(4);} catch(IllegalArgumentException e){System.out.println("range");}
        label.setDisplayedMnemonic(0);
        label.setText(null);
        Field first=new Field(),second=new Field();
        label.setLabelFor(first);
        System.out.println(label.getLabelFor()==first && first.getClientProperty("labeledBy")==label);
        label.setLabelFor(second);
        System.out.println(first.getClientProperty("labeledBy")==null && second.getClientProperty("labeledBy")==label);
        JLabel other=new JLabel();
        other.setLabelFor(second);
        label.setLabelFor(null);
        System.out.println(second.getClientProperty("labeledBy")==other);
        System.out.println(label.checkHorizontalKey(TRAILING,"h")+"/"+label.checkVerticalKey(BOTTOM,"v"));
        try {label.checkVerticalKey(LEFT,"vertical");} catch(IllegalArgumentException e){System.out.println(e.getMessage());}
    }
}
