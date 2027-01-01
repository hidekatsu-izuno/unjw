import java.awt.datatransfer.*;
import javax.swing.*;
import javax.swing.plaf.UIResource;

public class SwingTransferTree {
    static class Tree extends JTree {
        public String convertValueToText(Object value, boolean selected, boolean expanded,
                boolean leaf, int row, boolean focus) {
            return value + "/" + row + "/" + selected + "/" + expanded + "/" + leaf + "/" + focus;
        }
    }
    static Transferable copy(JTree t) {
        Clipboard clip = new Clipboard("tree");
        t.getTransferHandler().exportToClipboard(t, clip, TransferHandler.COPY);
        return clip.getContents(null);
    }
    public static void main(String[] args) throws Exception {
        Tree t = new Tree();
        System.out.println((t.getTransferHandler() instanceof UIResource) + "/"
                + t.getTransferHandler().getSourceActions(t) + "/" + (copy(t) == null));
        t.expandRow(1);
        t.setSelectionRows(new int[]{6,2,1});
        Transferable x = copy(t);
        System.out.println(x.getTransferData(DataFlavor.stringFlavor));
        System.out.println(x.getTransferData(x.getTransferDataFlavors()[0]));
        TransferHandler user = new TransferHandler("model");
        t.setTransferHandler(user);
        t.updateUI();
        System.out.println(t.getTransferHandler() == user);
    }
}
