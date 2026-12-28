package demo;

import java.awt.*;
import java.awt.datatransfer.*;
import java.awt.dnd.*;
import java.awt.event.*;
import java.io.Reader;

public class BrowserTransfer {
    private final Label status = new Label("Waiting");
    private final TextField field = new TextField("Drag me", 16);
    private final Label target = new Label("Drop here");
    private final Clipboard board = new Clipboard("Local");
    private int changes, lost;
    private String received;

    public static void main(String[] args) throws Exception { new BrowserTransfer().open(); }

    private void open() throws Exception {
        Frame frame = new Frame("Text transfer");
        frame.setLayout(new GridLayout(5, 1, 2, 4));
        frame.setBounds(40, 60, 460, 320);
        field.getAccessibleContext().setAccessibleName("Payload");
        Button source = new Button("Drag text");
        Button paste = new Button("Paste local");
        source.addActionListener(e -> {
            if (e.getWhen() <= 0) throw new AssertionError();
            board.setContents(new StringSelection(field.getText()), null);
            status.setText("Copied");
        });
        paste.addActionListener(e -> {
            try {
                field.setText((String)board.getData(DataFlavor.stringFlavor));
                status.setText("Clipboard " + field.getText() + " " + changes + "/" + lost);
            } catch (Exception ex) { throw new AssertionError(ex); }
        });
        checkClipboard();
        DragSource.getDefaultDragSource().createDefaultDragGestureRecognizer(source, DnDConstants.ACTION_COPY_OR_MOVE,
            gesture -> {
                if (gesture.getComponent() != source || gesture.getTriggerEvent() == null) throw new AssertionError();
                gesture.startDrag(DragSource.DefaultCopyDrop, new StringSelection(field.getText()), new DragSourceAdapter() {
                    public void dragDropEnd(DragSourceDropEvent e) {
                        // JDK-8054325: the target accepts COPY even when the gesture requests MOVE.
                        if (e.getDropAction() != (e.getDropSuccess() ? DnDConstants.ACTION_COPY : DnDConstants.ACTION_NONE))
                            throw new AssertionError("drop action " + e.getDropAction());
                        status.setText(e.getDropSuccess() ? "Local " + received : "Cancelled");
                    }
                });
            });
        DropTarget drop = new DropTarget(target, DnDConstants.ACTION_COPY_OR_MOVE, new DropTargetAdapter() {
            public void dragEnter(DropTargetDragEvent e) {
                if (e.isDataFlavorSupported(DataFlavor.stringFlavor)) e.acceptDrag(DnDConstants.ACTION_COPY);
                else e.rejectDrag();
            }
            public void drop(DropTargetDropEvent e) {
                if (e.getDropTargetContext().getComponent() != target ||
                        (e.getDropAction() & DnDConstants.ACTION_COPY_OR_MOVE) == 0 || e.getLocation().x < 0)
                    throw new AssertionError();
                try {
                    e.acceptDrop(DnDConstants.ACTION_COPY);
                    received = (String)e.getTransferable().getTransferData(DataFlavor.stringFlavor);
                    if (!e.isLocalTransfer()) status.setText("External " + received);
                    e.dropComplete(true);
                } catch (Exception ex) { throw new AssertionError(ex); }
            }
        });
        if (target.getDropTarget() != drop || !drop.isActive()) throw new AssertionError();
        frame.add(field);
        frame.add(source);
        frame.add(status);
        frame.add(target);
        frame.add(paste);
        frame.setVisible(true);
    }

    private void checkClipboard() throws Exception {
        if (board.getAvailableDataFlavors().length != 0) throw new AssertionError();
        board.addFlavorListener(e -> {
            if (e.getSource() != board) throw new AssertionError();
            changes++;
        });
        StringSelection text = new StringSelection("Hello 字");
        board.setContents(text, (clipboard, value) -> {
            if (clipboard != board || value != text) throw new AssertionError();
            lost++;
        });
        DataFlavor flavor = new DataFlavor(String.class, "Text");
        if (!board.isDataFlavorAvailable(flavor) || !"Hello 字".equals(board.getData(flavor)) ||
                !SystemFlavorMap.decodeDataFlavor(SystemFlavorMap.encodeDataFlavor(flavor)).equals(flavor))
            throw new AssertionError();
        Reader reader = DataFlavor.plainTextFlavor.getReaderForText(text);
        if (reader.read() != 'H') throw new AssertionError();
        try {
            board.getData(DataFlavor.imageFlavor);
            throw new AssertionError();
        } catch (UnsupportedFlavorException expected) {}
        try {
            Toolkit.getDefaultToolkit().getSystemClipboard();
            throw new AssertionError();
        } catch (UnsupportedOperationException expected) {}
        try {
            Toolkit.getDefaultToolkit().getSystemSelection();
            throw new AssertionError();
        } catch (UnsupportedOperationException expected) {}
        try {
            SystemFlavorMap.getDefaultFlavorMap();
            throw new AssertionError();
        } catch (UnsupportedOperationException expected) {}
        board.setContents(new StringSelection("Second"), null);
    }
}
