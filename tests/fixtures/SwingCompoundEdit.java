import javax.swing.undo.*;
import javax.swing.event.*;
public class SwingCompoundEdit {
    static class Change extends AbstractUndoableEdit {
        final String name;
        final boolean significant;
        Change(String name, boolean significant) { this.name = name; this.significant = significant; }
        public boolean addEdit(UndoableEdit other) { return name.equals("absorb"); }
        public boolean replaceEdit(UndoableEdit other) { return name.equals("replace"); }
        public boolean isSignificant() { return significant; }
        public void undo() { super.undo(); System.out.println("undo " + name); }
        public void redo() { super.redo(); System.out.println("redo " + name); }
        public void die() { super.die(); System.out.println("die " + name); }
    }
    public static void main(String[] args) {
        CompoundEdit group = new CompoundEdit();
        System.out.println(group.isInProgress() + " " + group.canUndo() + " " + group.isSignificant());
        group.addEdit(new Change("one",true));
        group.addEdit(new Change("two",true));
        group.end();
        System.out.println(group.isInProgress() + " " + group.canUndo() + " " + group.isSignificant());
        UndoManager manager = new UndoManager();
        manager.undoableEditHappened(new UndoableEditEvent(group,group));
        manager.addEdit(new Change("minor",false));
        manager.addEdit(new Change("three",true));
        manager.undo();
        manager.undo();
        manager.redo();
        manager.redo();
        manager.discardAllEdits();
        manager.addEdit(new Change("absorb",true));
        manager.addEdit(new Change("extra",true));
        manager.undo();
        System.out.println(manager.canUndo());
        manager.discardAllEdits();
        manager.addEdit(new Change("old",true));
        manager.addEdit(new Change("replace",true));
        manager.undo();
        System.out.println(manager.canUndo());
        manager.discardAllEdits();
        manager.setLimit(0);
        manager.addEdit(new Change("zero",true));
        System.out.println(manager.canUndo() + " " + manager.getLimit());
        manager.setLimit(-1);
        manager.addEdit(new Change("a",true));
        manager.addEdit(new Change("b",true));
        manager.end();
        manager.undo();
        manager.redo();
    }
}
