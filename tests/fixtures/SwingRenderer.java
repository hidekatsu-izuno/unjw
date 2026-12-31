import java.awt.*;
import java.awt.image.BufferedImage;
import javax.swing.*;
public class SwingRenderer {
    static class Cell extends JComponent {
        public void validate() { System.out.println("validate/" + getWidth()); }
        public void paint(Graphics g) {
            System.out.println("paint/" + getWidth() + "/" + getHeight() + "/" + isDoubleBuffered());
            g.setColor(Color.RED);
            g.fillRect(0,0,20,20);
        }
    }
    static class Parent extends JComponent {
        public void scrollRectToVisible(Rectangle rect) {
            System.out.println("scroll/" + rect.x + "/" + rect.y);
            rect.x++;
        }
    }
    public static void main(String[] args) {
        BufferedImage image = new BufferedImage(30,30,BufferedImage.TYPE_INT_RGB);
        Graphics g = image.getGraphics();
        Parent parent = new Parent();
        parent.setBackground(Color.BLUE);
        CellRendererPane pane = new CellRendererPane();
        System.out.println(!pane.isVisible() && pane.getLayout()==null);
        Cell cell = new Cell();
        cell.setDoubleBuffered(true);
        pane.paintComponent(g,cell,parent,3,4,7,8,true);
        System.out.println(cell.getX()+"/"+cell.getY()+"/"+cell.getWidth()+"/"+cell.isDoubleBuffered());
        pane.add(cell);
        System.out.println(pane.getComponentCount());
        SwingUtilities.paintComponent(g,cell,parent,new Rectangle(5,6,4,4));
        System.out.println(pane.getParent()==parent);
        pane.paintComponent(g,null,parent,1,1,2,2);
        System.out.println(image.getRGB(1,1)+"/"+image.getRGB(3,4)+"/"+image.getRGB(10,12));
        g.dispose();
        Rectangle area = new Rectangle(3,4,1,1);
        cell.scrollRectToVisible(area);
        Container middle = new Container();
        middle.setBounds(7,8,40,40);
        parent.add(middle);
        middle.add(cell);
        cell.setBounds(1,2,10,10);
        cell.scrollRectToVisible(area);
        System.out.println(area.x+"/"+area.y);
        cell.setToolTipText("tip");
        System.out.println(cell.getToolTipText(null));
        System.out.println(cell.getToolTipLocation(null)==null && cell.getPopupLocation(null)==null);
        System.out.println(cell.isOptimizedDrawingEnabled()+"/"+cell.isValidateRoot());
    }
}
