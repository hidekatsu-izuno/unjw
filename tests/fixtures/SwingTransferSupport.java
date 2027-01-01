import java.awt.Point;
import java.awt.datatransfer.DataFlavor;
import java.awt.datatransfer.StringSelection;
import java.beans.PropertyChangeEvent;
import java.beans.PropertyChangeListener;
import javax.swing.*;

public class SwingTransferSupport {
    static void reject(TransferHandler.TransferSupport support, int i) {
        try {
            switch (i) {
                case 0: support.getDropAction(); break;
                case 1: support.getUserDropAction(); break;
                case 2: support.getSourceDropActions(); break;
                case 3: support.getDropLocation(); break;
                case 4: support.setDropAction(TransferHandler.COPY); break;
                case 5: support.setShowDropLocation(true); break;
            }
            throw new AssertionError(i);
        } catch (IllegalStateException ex) {
            System.out.println(i + "/" + ex.getMessage());
        }
    }
    public static void main(String[] args) {
        JPanel panel = new JPanel();
        StringSelection selection = new StringSelection("hello");
        TransferHandler.TransferSupport support =
            new TransferHandler.TransferSupport(panel, selection);
        System.out.println(support.isDrop() + "/" + (support.getComponent() == panel)
            + "/" + (support.getTransferable() == selection));
        System.out.println(support.getDataFlavors().length + "/"
            + support.isDataFlavorSupported(DataFlavor.stringFlavor) + "/"
            + support.isDataFlavorSupported(DataFlavor.imageFlavor));
        for (int i = 0; i < 6; ++i) reject(support, i);
        for (int i = 0; i < 2; ++i) {
            try {
                new TransferHandler.TransferSupport(i == 0 ? null : panel, i == 0 ? selection : null);
                throw new AssertionError(i);
            } catch (NullPointerException ex) {
                System.out.println(ex.getMessage());
            }
        }
        TransferHandler th = new TransferHandler(null);
        panel.addPropertyChangeListener(new PropertyChangeListener() {
            public void propertyChange(PropertyChangeEvent event) {
                if ("transferHandler".equals(event.getPropertyName())) {
                    System.out.println("change/" + (event.getOldValue() == null) + "/"
                        + (event.getNewValue() == null));
                }
            }
        });
        panel.setTransferHandler(th);
        panel.setTransferHandler(th);
        System.out.println(panel.getTransferHandler() == th);
        panel.setTransferHandler(null);
        System.out.println(th.getDragImage() == null && th.getVisualRepresentation(selection) == null);
        Point origin = th.getDragImageOffset();
        Point p = new Point(-2, 45);
        th.setDragImageOffset(p);
        p.x = 99;
        Point copy = th.getDragImageOffset();
        copy.y = 3;
        System.out.println(origin.x + "/" + origin.y + "/" +
            th.getDragImageOffset().x + "/" + th.getDragImageOffset().y);
    }
}
