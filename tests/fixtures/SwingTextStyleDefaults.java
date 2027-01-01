import java.awt.*;
import javax.swing.*;
import javax.swing.plaf.basic.*;
import javax.swing.text.*;

public class SwingTextStyleDefaults {
    static void inspect(JEditorPane editor) {
        Style style = ((StyledDocument)editor.getDocument()).getStyle(StyleContext.DEFAULT_STYLE);
        System.out.println(StyleConstants.getFontFamily(style) + "/" + StyleConstants.getFontSize(style)
            + "/" + StyleConstants.isBold(style) + "/" + StyleConstants.isItalic(style) + "/" +
            StyleConstants.getForeground(style).getRGB());
    }
    public static void main(String[] args) {
        JTextPane text = new JTextPane();
        text.setFont(new Font("Monospaced", Font.BOLD, 15));
        text.setForeground(Color.ORANGE);
        text.setUI(new BasicTextPaneUI());
        inspect(text);
        text.setForeground(Color.GREEN);
        text.setFont(new Font("Dialog", Font.ITALIC, 18));
        inspect(text);
        JEditorPane editor = new JEditorPane();
        editor.setEditorKit(new StyledEditorKit());
        editor.setFont(new Font("Dialog", Font.BOLD|Font.ITALIC, 20));
        editor.setForeground(Color.MAGENTA);
        editor.putClientProperty(JEditorPane.HONOR_DISPLAY_PROPERTIES, Boolean.TRUE);
        editor.setUI(new BasicEditorPaneUI());
        inspect(editor);
    }
}
