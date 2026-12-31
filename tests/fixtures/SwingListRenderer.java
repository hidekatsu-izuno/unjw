import java.awt.*;
import javax.swing.*;

public class SwingListRenderer {
    public static void main(String[] args) {
        JList<Object> list=new JList<>();
        list.setSelectionBackground(Color.BLUE);
        list.setSelectionForeground(Color.WHITE);
        list.setBackground(Color.RED);
        list.setForeground(Color.BLACK);
        list.setComponentOrientation(ComponentOrientation.RIGHT_TO_LEFT);
        list.setEnabled(false);
        DefaultListCellRenderer r=new DefaultListCellRenderer();
        System.out.println(r.getName()+"/"+r.isOpaque());
        System.out.println(r.getListCellRendererComponent(list,"label",0,true,false)==r);
        System.out.println(r.getText()+"/"+r.getForeground().getRGB()+"/"+r.getBackground().getRGB());
        System.out.println(r.isEnabled()+"/"+r.getComponentOrientation().isLeftToRight());
        Icon image=new ImageIcon();
        r.getListCellRendererComponent(list,image,1,false,false);
        System.out.println((r.getIcon()==image)+"/"+r.getText()+"/"+r.getForeground().getRGB()+"/"+r.getBackground().getRGB());
        r.getListCellRendererComponent(list,null,2,false,false);
        System.out.println((r.getIcon()==null)+"/"+r.getText());
        list.setCellRenderer(r);
        list.updateUI();
        System.out.println(list.getCellRenderer()==r);
    }
}
