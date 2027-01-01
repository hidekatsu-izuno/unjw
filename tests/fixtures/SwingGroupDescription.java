import javax.swing.*;
import java.awt.Dimension;

public class SwingGroupDescription {
    public static void main(String[] args) {
        JPanel host = new JPanel();
        GroupLayout g = new GroupLayout(host);
        host.setLayout(g);
        JLabel label = new JLabel("text");
        label.setName("child");
        label.setMinimumSize(new Dimension(2, 1));
        label.setPreferredSize(new Dimension(5, 4));
        label.setMaximumSize(new Dimension(8, 7));
        g.setHorizontalGroup(g.createSequentialGroup().addGap(3).addComponent(label));
        g.setVerticalGroup(g.createParallelGroup().addComponent(label));
        host.setSize(10, 6);
        g.layoutContainer(host);
        String text = g.toString();
        System.out.println(text.startsWith("HORIZONTAL\n  javax.swing.GroupLayout$SequentialGroup"));
        System.out.println(text.contains("name=child, , size=7, alignment=null prefs=[2 5 8]"));
        System.out.println(text.contains("\n\nVERTICAL\n"));
        System.out.println(text.contains("name=child, , size=6, alignment=null prefs=[1 4 7]"));
    }
}
