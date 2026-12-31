import javax.swing.*;
import java.awt.*;

public class SwingToolBarLayout {
    static void measure(JToolBar bar) {
        Dimension d=bar.getLayout().preferredLayoutSize(bar);
        System.out.println(d.width+"x"+d.height);
    }
    public static void main(String[] args) {
        JToolBar bar=new JToolBar(JToolBar.HORIZONTAL);
        bar.setBorder(null);
        JPanel a=new JPanel(), b=new JPanel();
        a.setPreferredSize(new Dimension(20,10));
        b.setPreferredSize(new Dimension(40,30));
        bar.add(a);
        bar.add(b);
        measure(bar);
        LayoutManager initial=bar.getLayout();
        bar.setOrientation(JToolBar.VERTICAL);
        measure(bar);
        System.out.println(initial==bar.getLayout());
        FlowLayout custom=new FlowLayout();
        bar.setLayout(custom);
        bar.setOrientation(JToolBar.HORIZONTAL);
        System.out.println(custom==bar.getLayout());
        bar.setLayout(null);
        bar.updateUI();
        System.out.println(bar.getLayout()!=null);
    }
}
