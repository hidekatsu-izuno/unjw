import javax.swing.*;

public class SwingGroupPaddingDescription {
    public static void main(String[] args) {
        JPanel host = new JPanel();
        GroupLayout g = new GroupLayout(host);
        host.setLayout(g);
        JLabel a = new JLabel("left");
        JLabel b = new JLabel("right");
        a.setName("a");
        b.setName("b");
        g.setAutoCreateContainerGaps(true);
        g.setHorizontalGroup(g.createSequentialGroup().addComponent(a)
                .addPreferredGap(LayoutStyle.ComponentPlacement.RELATED).addComponent(b));
        g.setVerticalGroup(g.createParallelGroup().addComponent(a).addComponent(b));
        host.setSize(200, 50);
        g.layoutContainer(host);
        String text = g.toString();
        System.out.println(text.contains("$AutoPreferredGapSpring "));
        System.out.println(text.contains("$ContainerAutoPreferredGapSpring "));
        System.out.println(text.contains("userCreated=true, matches=[[a-b]]"));
        System.out.println(text.contains("matches=leading: "));
        System.out.println(text.contains("matches=trailing: "));
    }
}
