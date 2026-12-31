import javax.swing.*;

public class SwingButtonText {
    public static void main(String[] args) {
        JButton b = new JButton("Save");
        b.addPropertyChangeListener(e -> {
            String key = e.getPropertyName();
            if ("mnemonic".equals(key) || "displayedMnemonicIndex".equals(key)
                    || "text".equals(key) || "horizontalTextPosition".equals(key))
                System.out.println(key + "/" + e.getOldValue() + "/" + e.getNewValue());
        });
        b.setMnemonic('a');
        System.out.println(b.getMnemonic() + "/" + b.getDisplayedMnemonicIndex());
        b.getModel().setMnemonic('V');
        b.setText("View");
        b.setDisplayedMnemonicIndex(3);
        try { b.setDisplayedMnemonicIndex(4); }
        catch (IllegalArgumentException e) { System.out.println("range"); }
        b.setText(null);
        b.setHorizontalTextPosition(SwingConstants.LEFT);
        b.setHorizontalTextPosition(SwingConstants.LEFT);
        try { b.setHorizontalAlignment(SwingConstants.TOP); }
        catch (IllegalArgumentException e) { System.out.println(e.getMessage()); }
        b.setMultiClickThreshhold(1L << 33);
        try { b.setMultiClickThreshhold(-1); }
        catch (IllegalArgumentException e) { System.out.println(e.getMessage()); }
        System.out.println(b.getMultiClickThreshhold());
    }
}
