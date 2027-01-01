import javax.swing.*;
import javax.swing.table.*;
import java.awt.*;

public class SwingTableRender extends JTable implements TableCellRenderer {
    SwingTableRender() {super(new Object[][]{{"a", "b"},{"c","d"}},new Object[]{"x","y"});}
    public boolean isFocusOwner(){return true;}
    public Component getTableCellRendererComponent(JTable table,Object value,boolean selected,boolean focused,int r,int c){
        System.out.println((table==this)+"/"+value+"/"+selected+"/"+focused+"/"+r+"/"+c);
        return null;
    }
    public static void main(String[] args) {
        SwingTableRender t = new SwingTableRender();
        t.changeSelection(1,1,false,false);
        t.setSelectionForeground(Color.white);
        t.setSelectionBackground(Color.blue);
        t.setBackground(Color.gray);
        t.setForeground(Color.black);
        t.prepareRenderer(t,1,1);
        t.prepareRenderer(t,1,0);
        t.prepareRenderer(t,0,1);
        DefaultTableCellRenderer renderer = new DefaultTableCellRenderer();
        renderer.setForeground(Color.red);
        renderer.setBackground(Color.yellow);
        t.prepareRenderer(renderer,1,1);
        System.out.println(renderer.getName()+"/"+renderer.getText()+"/"+(renderer.getForeground()==Color.white)+"/"+(renderer.getBackground()==Color.blue));
        t.prepareRenderer(renderer,0,0);
        System.out.println(renderer.getText()+"/"+(renderer.getForeground()==Color.red)+"/"+(renderer.getBackground()==Color.yellow));
        renderer.setForeground(null);
        renderer.setBackground(null);
        t.prepareRenderer(renderer,0,1);
        System.out.println(renderer.getText()+"/"+(renderer.getForeground()==Color.black)+"/"+(renderer.getBackground()==Color.gray));
        t.getColumnModel().getColumn(0).setCellRenderer(t);
        System.out.println(t.getCellRenderer(0,0)==t);
        t.prepareRenderer(t.getCellRenderer(0,0),0,0);
    }
}
