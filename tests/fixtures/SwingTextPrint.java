import java.awt.Graphics;
import java.awt.image.BufferedImage;
import java.awt.print.*;
import java.text.MessageFormat;
import javax.print.PrintService;
import javax.print.attribute.PrintRequestAttributeSet;
import javax.swing.*;

public class SwingTextPrint extends JTextArea {
    public boolean print(MessageFormat header, MessageFormat footer, boolean dialog,
                         PrintService service, PrintRequestAttributeSet set, boolean interactive) {
        System.out.println((header != null) + "/" + (footer != null) + "/" + dialog + "/" + interactive);
        return true;
    }
    public static void main(String[] args) throws Exception {
        SwingTextPrint text = new SwingTextPrint();
        System.out.println(text.print());
        MessageFormat format = new MessageFormat("Page {0}");
        System.out.println(text.print(format, null));
        Graphics g = new BufferedImage(250, 180, BufferedImage.TYPE_INT_RGB).createGraphics();
        Paper paper = new Paper();
        paper.setSize(250, 180);
        paper.setImageableArea(5, 5, 240, 170);
        PageFormat page = new PageFormat();
        page.setPaper(paper);
        System.out.println(text.getPrintable(null, null).print(g, page, 0));
        text.setSize(114, 54);
        Printable p = text.getPrintable(null, null);
        text.setText("first\nsecond");
        System.out.println(p.print(g, page, 0));
        System.out.println(p.print(g, page, 1));
        System.out.println(text.getWidth() + "/" + text.getHeight());
        System.out.println(text.getPrintable(format, format).print(g, page, 0));
        System.out.println(new JTextField("text").getPrintable(null, null).print(g, page, 0));
        StringBuilder rows = new StringBuilder();
        for (int i = 0; i < 50; i++) rows.append("Text\n");
        text.setText(rows.toString());
        System.out.println(text.getPrintable(null, null).print(g, page, 1));
        g.dispose();
    }
}
