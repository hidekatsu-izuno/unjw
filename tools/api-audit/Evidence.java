import com.sun.source.tree.*;
import com.sun.source.util.*;
import java.io.*;
import java.nio.file.*;
import java.util.*;
import javax.lang.model.element.*;
import javax.lang.model.type.*;
import javax.lang.model.util.*;
import javax.tools.*;

// Attribute test source without executing it or loading annotation processors.
class Evidence extends TreePathScanner<Void,Void> {
    final Trees trees;
    final Elements elements;
    final Types types;
    final PrintWriter out;
    final CompilationUnitTree unit;
    String method = "<initializer>", owner = "";
    int unresolved;

    Evidence(JavacTask task, CompilationUnitTree unit, PrintWriter out) {
        trees = Trees.instance(task);
        elements = task.getElements();
        types = task.getTypes();
        this.unit = unit;
        this.out = out;
    }

    String binary(TypeElement t) { return elements.getBinaryName(t).toString(); }
    String desc(TypeMirror t) {
        return switch (t.getKind()) {
            case VOID -> "V";
            case BOOLEAN -> "Z";
            case BYTE -> "B";
            case CHAR -> "C";
            case SHORT -> "S";
            case INT -> "I";
            case LONG -> "J";
            case FLOAT -> "F";
            case DOUBLE -> "D";
            case ARRAY -> "[" + desc(((ArrayType)t).getComponentType());
            case DECLARED -> "L" + binary((TypeElement)((DeclaredType)t).asElement()).replace('.', '/') + ";";
            case TYPEVAR -> desc(types.erasure(t));
            default -> "?";
        };
    }

    String descriptor(ExecutableElement e, TypeElement c) {
        StringBuilder s = new StringBuilder("(");
        if (e.getKind() == ElementKind.CONSTRUCTOR && c.getNestingKind() == NestingKind.MEMBER
                && !c.getModifiers().contains(Modifier.STATIC)) s.append(desc(c.getEnclosingElement().asType()));
        for (var p : e.getParameters()) s.append(desc(p.asType()));
        return s.append(')').append(desc(e.getReturnType())).toString();
    }

    String context() {
        Tree child = getCurrentPath().getLeaf();
        for (TreePath p = getCurrentPath().getParentPath(); p != null; child = p.getLeaf(), p = p.getParentPath()) {
            Tree t = p.getLeaf();
            if (t instanceof AssertTree) return "assert";
            if (t instanceof MethodInvocationTree m) {
                String fn = m.getMethodSelect().toString();
                String name = fn.substring(fn.lastIndexOf('.')+1);
                if (name.matches("assert.*|expectThrows|check|checkEquals|mustEqual|verify|fail")) return "assert";
                if (name.matches("print|printf|println|format|printStackTrace")) return "output";
            }
            if (t instanceof IfTree branch && p.getParentPath() != null && branch.getCondition() == child && branch.getThenStatement().toString().matches("(?s).*\\b(throw|fail)\\b.*"))
                return "guard";
            if (t instanceof MethodTree || t instanceof ClassTree) break;
        }
        return "use";
    }

    void ref(Tree tree, boolean call) {
        long pos = trees.getSourcePositions().getStartPosition(unit, tree);
        if (pos < 0 || trees.getSourcePositions().getEndPosition(unit, tree) < 0) return;
        var e = trees.getElement(getCurrentPath());
        if (e == null || e.asType().getKind() == TypeKind.ERROR) {
            if (call) unresolved++;
            return;
        }
        String name = "", descriptor = "", kind;
        TypeElement c;
        if (call && e instanceof ExecutableElement ex && e.getEnclosingElement() instanceof TypeElement type) {
            c = type;
            name = e.getSimpleName().toString();
            descriptor = descriptor(ex, c);
            kind = "method";
        } else if (!call && e instanceof VariableElement v && e.getKind().isField()
                && e.getEnclosingElement() instanceof TypeElement type) {
            c = type;
            name = e.getSimpleName().toString();
            descriptor = desc(v.asType());
            kind = "field";
        } else if (!call && e instanceof TypeElement type) {
            c = type;
            kind = "class";
        } else return;
        String fq = binary(c);
        if (fq.isEmpty()) return;
        out.println(String.join("\t", "ref", unit.getSourceFile().getName(),
            Long.toString(unit.getLineMap().getLineNumber(pos)), owner, method, kind,
            fq, name, descriptor, context()));
    }

    @Override public Void visitImport(ImportTree node, Void p) { return null; }
    @Override public Void visitClass(ClassTree node, Void p) {
        String old = owner;
        if (trees.getElement(getCurrentPath()) instanceof TypeElement t) owner = binary(t);
        super.visitClass(node, p);
        owner = old;
        return null;
    }
    @Override public Void visitMethod(MethodTree node, Void p) {
        String old = method;
        method = node.getName().toString();
        super.visitMethod(node, p);
        method = old;
        return null;
    }
    @Override public Void visitIdentifier(IdentifierTree n, Void p) { ref(n,false); return null; }
    @Override public Void visitMemberSelect(MemberSelectTree n, Void p) { ref(n,false); return super.visitMemberSelect(n,p); }
    @Override public Void visitMethodInvocation(MethodInvocationTree n, Void p) { ref(n,true); return super.visitMethodInvocation(n,p); }
    @Override public Void visitNewClass(NewClassTree n, Void p) { ref(n,true); return super.visitNewClass(n,p); }
    @Override public Void visitMemberReference(MemberReferenceTree n, Void p) { ref(n,true); return super.visitMemberReference(n,p); }

    static void scan(List<String> files, String cp, PrintWriter out) throws IOException {
        var compiler = ToolProvider.getSystemJavaCompiler();
        Map<String,Integer> errors = new HashMap<>();
        DiagnosticListener<JavaFileObject> listener = d -> {
            if (d.getKind() == Diagnostic.Kind.ERROR && d.getSource() != null)
                errors.merge(d.getSource().getName(), 1, Integer::sum);
        };
        try (var fm = compiler.getStandardFileManager(listener, Locale.ROOT, null)) {
            var options = List.of("-proc:none", "-implicit:none", "-sourcepath", "", "-cp", cp, "-Xmaxerrs", "50000",
                "--add-exports", "java.base/jdk.internal.util=ALL-UNNAMED", "--enable-preview", "-source", "25", "--add-modules", "ALL-SYSTEM", "-XDshould-stop.ifError=FLOW");
            var task = (JavacTask)compiler.getTask(null, fm, listener, options, null, fm.getJavaFileObjectsFromStrings(files));
            var units = new ArrayList<CompilationUnitTree>();
            task.parse().forEach(units::add);
            task.analyze();
            for (var unit : units) {
                var scan = new Evidence(task, unit, out);
                scan.scan(unit,null);
                String file = unit.getSourceFile().getName();
                out.println("unit\t" + file + "\t" + errors.getOrDefault(file,0) + "\t" + scan.unresolved);
            }
        } catch (RuntimeException | AssertionError | StackOverflowError failure) {
            if (files.size() == 1) {
                out.println("unit\t" + files.getFirst() + "\t-1\t-1");
                System.err.println(files + " " + failure);
            } else {
                int middle = files.size()/2;
                scan(files.subList(0, middle), cp, out);
                scan(files.subList(middle, files.size()), cp, out);
            }
        }
    }

    public static void main(String[] args) throws IOException {
        try (var out = new PrintWriter(Files.newBufferedWriter(Path.of(args[1])))) {
            for (String row : Files.readAllLines(Path.of(args[0]))) {
                var fields = row.split("\t");
                scan(Arrays.asList(fields).subList(1,fields.length),fields[0],out);
                out.flush();
                if (out.checkError()) throw new IOException("Cannot write references");
            }
        }
    }
}
