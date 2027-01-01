import java.awt.datatransfer.*;
import java.io.InputStream;
import java.io.Reader;
import javax.swing.*;
import javax.swing.plaf.UIResource;
import javax.swing.plaf.basic.BasicTableUI;

public class SwingTransferTable {
    static Transferable copy(JTable t) {
        Clipboard clip = new Clipboard("table");
        t.getTransferHandler().exportToClipboard(t, clip, TransferHandler.COPY);
        return clip.getContents(null);
    }
    public static void main(String[] args) throws Exception {
        JTable t = new JTable(3, 3);
        t.setValueAt("a", 0, 0);
        t.setValueAt("b", 0, 2);
        t.setValueAt("c", 2, 0);
        t.setValueAt("<&>", 2, 2);
        TransferHandler h = t.getTransferHandler();
        System.out.println((h instanceof UIResource) + "/" + h.getSourceActions(t)
            + "/" + (t.getActionMap().get("copy") == TransferHandler.getCopyAction()));
        System.out.println(copy(t) == null);
        t.addRowSelectionInterval(0, 0);
        t.addRowSelectionInterval(2, 2);
        System.out.println(copy(t).getTransferData(DataFlavor.stringFlavor));
        t.setColumnSelectionAllowed(true);
        t.addColumnSelectionInterval(0, 0);
        t.addColumnSelectionInterval(2, 2);
        Transferable tr = copy(t);
        DataFlavor[] types = tr.getTransferDataFlavors();
        System.out.println(types.length + "/" + (tr instanceof UIResource));
        System.out.println(tr.getTransferData(types[0]));
        System.out.println(tr.getTransferData(DataFlavor.stringFlavor));
        Reader reader = (Reader) tr.getTransferData(types[4]);
        InputStream stream = (InputStream) tr.getTransferData(types[5]);
        System.out.println(reader.read() + "/" + stream.read() + "/" + stream.read());
        types[0] = null;
        System.out.println(tr.isDataFlavorSupported(DataFlavor.stringFlavor) + "/"
            + tr.isDataFlavorSupported(DataFlavor.imageFlavor) + "/"
            + (tr.getTransferDataFlavors()[0] != null));
        t.setUI(null);
        System.out.println(t.getTransferHandler() == null);
        TransferHandler local = new TransferHandler(null);
        t.setTransferHandler(local);
        t.setUI(new BasicTableUI());
        System.out.println(t.getTransferHandler() == local);
        t.setUI(null);
        System.out.println(t.getTransferHandler() == local);
    }
}
