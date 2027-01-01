import java.awt.event.MouseEvent;
import javax.swing.*;
import javax.swing.event.MouseInputListener;
import javax.swing.plaf.basic.BasicTableHeaderUI;
import javax.swing.table.*;

public class SwingTableHeaderMouse {
    static class UI extends BasicTableHeaderUI {
        int transitions;
        protected void rolloverColumnUpdated(int before, int after) { transitions++; }
        int rollover() { return getRolloverColumn(); }
        MouseInputListener handler() { return mouseInputListener; }
    }
    static MouseEvent event(JTableHeader header, int id, int x) {
        return new MouseEvent(header,id,12,0,x,7,1,false,MouseEvent.BUTTON1);
    }
    public static void main(String[] args) {
        JTable table = new JTable(2,3);
        table.setAutoCreateRowSorter(true);
        table.setSize(225,60);
        JTableHeader header = table.getTableHeader();
        header.setSize(225,23);
        UI ui = new UI();
        header.setUI(ui);
        MouseInputListener mouse = ui.handler();
        mouse.mouseMoved(event(header, MouseEvent.MOUSE_MOVED,82));
        System.out.println(ui.rollover() + "/" + ui.transitions);
        mouse.mouseExited(event(header, MouseEvent.MOUSE_EXITED,-1));
        System.out.println(ui.rollover() + "/" + ui.transitions);
        mouse.mouseClicked(event(header, MouseEvent.MOUSE_CLICKED,82));
        System.out.println(table.getRowSorter().getSortKeys().get(0).getColumn());
        TableColumn first = header.getColumnModel().getColumn(0);
        mouse.mousePressed(event(header, MouseEvent.MOUSE_PRESSED,74));
        System.out.println((header.getResizingColumn() == first) + "/" + (header.getDraggedColumn() == null));
        mouse.mouseDragged(event(header, MouseEvent.MOUSE_DRAGGED,90));
        System.out.println(first.getWidth());
        mouse.mouseReleased(event(header, MouseEvent.MOUSE_RELEASED,90));
        System.out.println(header.getResizingColumn() == null);
        mouse.mousePressed(event(header, MouseEvent.MOUSE_PRESSED,10));
        System.out.println(header.getDraggedColumn() == first);
        mouse.mouseDragged(event(header, MouseEvent.MOUSE_DRAGGED,32));
        System.out.println(header.getDraggedDistance());
        mouse.mouseDragged(event(header, MouseEvent.MOUSE_DRAGGED,94));
        System.out.println((header.getColumnModel().getColumn(1) == first) + "/" + header.getDraggedDistance());
        mouse.mouseReleased(event(header, MouseEvent.MOUSE_RELEASED,94));
        System.out.println((header.getDraggedColumn() == null) + "/" + header.getDraggedDistance());
        header.setReorderingAllowed(false);
        mouse.mousePressed(event(header, MouseEvent.MOUSE_PRESSED,27));
        System.out.println(header.getDraggedColumn() == null);
        header.setUI(new BasicTableHeaderUI());
        System.out.println(ui.handler() == null);
    }
}
