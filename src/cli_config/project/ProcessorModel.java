import java.io.*;
import javax.tools.JavaFileObject;
import javax.tools.SimpleJavaFileObject;
import javax.tools.JavaFileManager;
import javax.tools.StandardLocation;
import javax.tools.ToolProvider;
import javax.lang.model.util.Elements.Origin;
import javax.lang.model.util.Elements.DocCommentKind;
import java.lang.annotation.Annotation;
import java.util.*;
import javax.lang.model.element.*;
import javax.lang.model.element.ModuleElement.*;
import javax.lang.model.type.*;
import javax.lang.model.util.*;

// The compiler enters declarations before it attributes bodies. Keep symbols
// across rounds, but expose only the current input through RoundEnvironment.
final class ProcessorModel implements Elements, Types {
    final Map<String,Mod> owners=new HashMap<>();
    final Set<String> ambiguous=new HashSet<>();
    final Set<Mod> sourceModules=new LinkedHashSet<>();
    boolean multiModule, moduleAware;
    final Set<Mod> resolvedModules=new LinkedHashSet<>();
    void index(Mod m,String name) {
        Mod first=owners.get(name);
        if (first==null) owners.put(name,m);
        else if (first!=m) ambiguous.add(name);
    }
    final Set<TypeElement> inherited = new HashSet<>();
    final Set<Element> roots = new LinkedHashSet<>();
    final Map<TypeElement,Set<Element>> annotated = new LinkedHashMap<>();
    final Set<Element> annotatedElements = new LinkedHashSet<>();

    static final class Text implements Name {
        final String s;
        Text(String s) { this.s = s; }
        public int length() { return s.length(); }
        public char charAt(int i) { return s.charAt(i); }
        public CharSequence subSequence(int a, int b) { return s.substring(a,b); }
        public boolean contentEquals(CharSequence x) { return s.equals(x.toString()); }
        public String toString() { return s; }
        public int hashCode() { return s.hashCode(); }
        public boolean equals(Object x) { return x instanceof Text && s.equals(x.toString()); }
    }

    static abstract class Annotated {
        final List<AnnotationMirror> annotations = new ArrayList<>();
        public List<? extends AnnotationMirror> getAnnotationMirrors() { return Collections.unmodifiableList(annotations); }
        public <A extends Annotation> A getAnnotation(Class<A> type) {
            List<? extends AnnotationMirror> all=annotations;
            if (this instanceof Decl) all=((Decl)this).model.getAllAnnotationMirrors((Decl)this);
            for (AnnotationMirror a : all) {
                if (a.getAnnotationType().toString().equals(type.getCanonicalName()))
                    return (A)((Use)a).instance(type);
            }
            return null;
        }
        public <A extends Annotation> A[] getAnnotationsByType(Class<A> type) {
            List<Use> found=new ArrayList<>();
            String name=type.getCanonicalName();
            // A directly present annotation and its repeatable container
            // shadow each other for this query, even though both can occur
            // in Elements.getAllAnnotationMirrors.
            Annotated site=this;
            Set<Annotated> seen=new HashSet<>();
            while (site!=null && seen.add(site)) {
                for (AnnotationMirror a : site.annotations) {
                    Use use=(Use)a;
                    if (use.type.name.equals(name)) found.add(use);
                    else {
                        TypeElement item=use.type.model.getTypeElement(name);
                        if (item==null || !use.type.name.equals(container((Decl)item))) continue;
                        for (ExecutableElement key : use.values.keySet()) {
                            if (!key.getSimpleName().contentEquals("value")) continue;
                            List<?> nested=(List<?>)use.values.get(key).getValue();
                            for (Object entry : nested) found.add((Use)((AnnotationValue)entry).getValue());
                        }
                    }
                }
                if (!found.isEmpty() || !(site instanceof Decl)) break;
                Decl d=(Decl)site;
                if (!d.model.inherited.contains(d.model.getTypeElement(name))) break;
                site=(Decl)d.model.asElement(d.getSuperclass());
            }
            A[] result = (A[])java.lang.reflect.Array.newInstance(type,found.size());
            for (int i=0;i<found.size();i++) result[i]=(A)found.get(i).instance(type);
            return result;
        }
    }

    static abstract class Node extends Annotated implements Element {
        final ProcessorModel model;
        final ElementKind kind;
        final String name;
        final String signature;
        final Node owner;
        String doc, location;
        boolean markdown, mandated, componentMember, deprecated;
        JavaFileObject source;
        final List<AnnotationMirror> typeUses=new ArrayList<>();
        final List<Element> members = new ArrayList<>();
        final Set<Modifier> flags = new LinkedHashSet<>();
        final List<TypeParameterElement> params = new ArrayList<>();
        Node(ProcessorModel m, Node parent, ElementKind k, String n, String t) {
            model=m;
            owner=parent;
            kind=k;
            name=n;
            signature=t;
        }
        public ElementKind getKind() { return kind; }
        public Name getSimpleName() { return new Text(name.substring(name.lastIndexOf('.')+1)); }
        public Element getEnclosingElement() { return owner; }
        public List<? extends Element> getEnclosedElements() {
            if (this instanceof Pkg || this instanceof Decl) {
                Mod mod=model.context(this);
                List<String> pending=mod.binaryMembers.remove(name);
                if (pending!=null) for (String child : pending) model.external(mod,child,ElementKind.CLASS);
            }
            return Collections.unmodifiableList(members);
        }
        public Set<Modifier> getModifiers() { return Collections.unmodifiableSet(flags); }
        public String toString() { return name; }
        TypeMirror declaredType() {
            Mirror type=(Mirror)model.mirror(signature,this);
            Mirror base=type;
            while (base instanceof Array) base=(Mirror)((Array)base).component;
            base.annotations.addAll(typeUses);
            return type;
        }
        public TypeMirror asType() { return declaredType(); }
        public List<? extends TypeParameterElement> getTypeParameters() { return Collections.unmodifiableList(params); }
    }

    final Map<String,Mod> modules=new LinkedHashMap<>();
    Mod current;
    Mod module(String name) {
        Mod m=modules.get(name);
        if (m==null) { m=new Mod(this,name); modules.put(name,m); }
        return m;
    }
    static final class Mod extends Node implements ModuleElement {
        final Map<String,Decl> declarations=new LinkedHashMap<>();
        final Map<String,String> binaries=new HashMap<>();
        final Map<String,List<String>> binaryMembers=new HashMap<>();
        final Map<String,Pkg> packages=new LinkedHashMap<>();
        final Map<String,Pkg> enclosingPackages=new HashMap<>();
        boolean has(String n) { return declarations.containsKey(n) || binaries.containsKey(n); }
        boolean open,automatic;
        String descriptor;
        final List<Directive> directives=new ArrayList<>();
        Mod(ProcessorModel m,String name) { super(m,null,ElementKind.MODULE,name,name); }
        public Name getQualifiedName() { return new Text(name); }
        public boolean isUnnamed() { return name.isEmpty(); }
        public boolean isOpen() { return open; }
        public List<? extends Directive> getDirectives() {
            if (descriptor!=null) {
                String data=descriptor;
                descriptor=null;
                if (!data.isEmpty()) for (String item : data.split(";")) add(item);
            }
            return Collections.unmodifiableList(directives);
        }
        public TypeMirror asType() { return new None(TypeKind.MODULE,name); }
        public <R,P> R accept(ElementVisitor<R,P> v,P p) { return v.visitModule(this,p); }
        void add(String text) {
            String[] f=text.split(":",-1);
            if (f[0].equals("REQUIRES")) directives.add(new Requires(model.module(f[1]),Boolean.parseBoolean(f[2]),Boolean.parseBoolean(f[3]),f.length>4));
            if (f[0].equals("EXPORTS") || f[0].equals("OPENS")) {
                List<ModuleElement> targets=null;
                if (!f[2].isEmpty()) {
                    targets=new ArrayList<>();
                    for (String target : f[2].split(",")) targets.add(model.module(target));
                }
                if (f[0].equals("EXPORTS")) directives.add(new Exports(model.pkg(this,f[1]),targets));
                else directives.add(new Opens(model.pkg(this,f[1]),targets));
            }
            if (f[0].equals("USES")) directives.add(new Uses(model.external(this,f[1],ElementKind.INTERFACE)));
            if (f[0].equals("PROVIDES")) {
                List<TypeElement> impl=new ArrayList<>();
                for (String s : f[2].split(",")) impl.add(model.external(this,s,ElementKind.CLASS));
                directives.add(new Provides(model.external(this,f[1],ElementKind.INTERFACE),impl));
            }
        }
        static final class Requires implements RequiresDirective {
            final Mod dependency;
            final boolean phase,transitive,mandated;
            Requires(Mod m,boolean s,boolean t,boolean implicit) {
                dependency=m; phase=s; transitive=t; mandated=implicit;
            }
            public boolean isStatic() { return phase; }
            public boolean isTransitive() { return transitive; }
            public ModuleElement getDependency() { return dependency; }
            public DirectiveKind getKind() { return DirectiveKind.REQUIRES; }
            public <R,P> R accept(DirectiveVisitor<R,P> v,P p) { return v.visitRequires(this,p); }
        }
        static final class Exports implements ExportsDirective {
            final Pkg pkg;
            final List<ModuleElement> targets;
            Exports(Pkg p,List<ModuleElement> t) { pkg=p; targets=t; }
            public PackageElement getPackage() { return pkg; }
            public List<? extends ModuleElement> getTargetModules() { return targets==null ? null : Collections.unmodifiableList(targets); }
            public DirectiveKind getKind() { return DirectiveKind.EXPORTS; }
            public <R,P> R accept(DirectiveVisitor<R,P> v,P p) { return v.visitExports(this,p); }
        }
        static final class Opens implements OpensDirective {
            final Pkg pkg;
            final List<ModuleElement> targets;
            Opens(Pkg p,List<ModuleElement> t) { pkg=p; targets=t; }
            public PackageElement getPackage() { return pkg; }
            public List<? extends ModuleElement> getTargetModules() { return targets==null ? null : Collections.unmodifiableList(targets); }
            public DirectiveKind getKind() { return DirectiveKind.OPENS; }
            public <R,P> R accept(DirectiveVisitor<R,P> v,P p) { return v.visitOpens(this,p); }
        }
        static final class Uses implements UsesDirective {
            final TypeElement service;
            Uses(TypeElement s) { service=s; }
            public TypeElement getService() { return service; }
            public DirectiveKind getKind() { return DirectiveKind.USES; }
            public <R,P> R accept(DirectiveVisitor<R,P> v,P p) { return v.visitUses(this,p); }
        }
        static final class Provides implements ProvidesDirective {
            final TypeElement service;
            final List<TypeElement> impl;
            Provides(TypeElement s,List<TypeElement> i) { service=s; impl=i; }
            public TypeElement getService() { return service; }
            public List<? extends TypeElement> getImplementations() { return Collections.unmodifiableList(impl); }
            public DirectiveKind getKind() { return DirectiveKind.PROVIDES; }
            public <R,P> R accept(DirectiveVisitor<R,P> v,P p) { return v.visitProvides(this,p); }
        }
    }
    public boolean isAutomaticModule(ModuleElement m) { return ((Mod)m).automatic; }
    public ModuleElement getModuleElement(CharSequence name) {
        Mod m=modules.get(name.toString());
        return moduleAware && resolvedModules.contains(m) ? m : null;
    }
    public ModuleElement getModuleOf(Element e) {
        if (!moduleAware) return null;
        while (e!=null && !(e instanceof Mod)) e=e.getEnclosingElement();
        return (ModuleElement)e;
    }
    public Set<? extends ModuleElement> getAllModuleElements() {
        if (!moduleAware) return Collections.emptySet();
        return Collections.unmodifiableSet(resolvedModules);
    }
    // Resolve packages in the caller's module first, then the readable
    // modules. Only the first edge may be a non-transitive requires.
    Mod packageOwner(Mod site,String pkg) {
        if (site.packages.containsKey(pkg)) return site;
        List<Mod> pending=new ArrayList<>();
        Set<Mod> seen=new HashSet<>();
        pending.add(site);
        if (site.isUnnamed() || site.automatic) pending.addAll(resolvedModules);
        Mod found=null;
        for (int i=0;i<pending.size();i++) {
            Mod next=pending.get(i);
            if (!seen.add(next)) continue;
            boolean exported=next.automatic;
            for (Directive d : next.getDirectives()) {
                if (d instanceof Mod.Requires) {
                    Mod.Requires r=(Mod.Requires)d;
                    if (next==site || r.transitive) pending.add(r.dependency);
                } else if (d instanceof Mod.Exports) {
                    Mod.Exports e=(Mod.Exports)d;
                    if (e.pkg.name.equals(pkg) && (e.targets==null || e.targets.contains(site))) exported=true;
                }
            }
            if (next!=site && exported && next.packages.containsKey(pkg)) {
                if (found!=null) return null;
                found=next;
            }
        }
        return found;
    }
    // Entering a class also enters its package prefixes. These symbols
    // participate in module-specific queries without becoming module members.
    Pkg lookupPackage(Mod m,String name) {
        Pkg p=m.packages.get(name);
        if (p!=null) return p;
        p=m.enclosingPackages.get(name);
        if (p!=null) return p;
        if (!name.isEmpty()) {
            boolean found=false;
            String prefix=name+".";
            for (String child : m.packages.keySet()) {
                if (!child.startsWith(prefix)) continue;
                if (!moduleAware || !m.packages.get(child).members.isEmpty()) {
                    found=true;
                    break;
                }
            }
            if (!found) return null;
        }
        p=new Pkg(this,name);
        p.module=m;
        m.enclosingPackages.put(name,p);
        return p;
    }
    public PackageElement getPackageElement(ModuleElement m,CharSequence n) {
        String pkg=n.toString();
        Mod owner=packageOwner((Mod)m,pkg);
        return lookupPackage(owner==null ? (Mod)m : owner,pkg);
    }
    public Set<? extends PackageElement> getAllPackageElements(CharSequence n) {
        Set<PackageElement> result=new LinkedHashSet<>();
        for (Mod m : resolvedModules) {
            PackageElement pkg=lookupPackage(m,n.toString());
            if (pkg!=null) result.add(pkg);
        }
        return Collections.unmodifiableSet(result);
    }
    public TypeElement getTypeElement(ModuleElement m,CharSequence n) {
        Mod mod=(Mod)m;
        String name=n.toString();
        if (mod.has(name)) return external(mod,name,ElementKind.CLASS);
        if (!owners.containsKey(name)) return null;
        String pkg=prefix(name);
        while (!pkg.isEmpty()) {
            Mod owner=packageOwner(mod,pkg);
            if (owner!=null) return owner.has(name) ? external(owner,name,ElementKind.CLASS) : null;
            pkg=prefix(pkg);
        }
        return null;
    }
    public Set<? extends TypeElement> getAllTypeElements(CharSequence n) {
        Set<TypeElement> result=new LinkedHashSet<>();
        for (Mod m : resolvedModules) {
            if (m.has(n.toString())) result.add(external(m,n.toString(),ElementKind.CLASS));
        }
        return Collections.unmodifiableSet(result);
    }

    static final class Pkg extends Node implements PackageElement {
        Mod module;
        Pkg(ProcessorModel m, String name) { super(m,null,ElementKind.PACKAGE,name,name); }
        public Element getEnclosingElement() { return model.moduleAware ? module : null; }
        void attach(Mod parent) {
            if (module!=null) return;
            module=parent;
            parent.members.add(this);
        }
        public Name getQualifiedName() { return new Text(name); }
        public boolean isUnnamed() { return name.isEmpty(); }
        public TypeMirror asType() { return new None(TypeKind.PACKAGE, name); }
        public <R,P> R accept(ElementVisitor<R,P> v,P p) { return v.visitPackage(this,p); }
    }

    static final class Decl extends Node implements TypeElement {
        final List<TypeMirror> interfaces = new ArrayList<>();
        final List<TypeMirror> permitted = new ArrayList<>();
        public List<? extends TypeMirror> getPermittedSubclasses() { return Collections.unmodifiableList(permitted); }
        final List<RecordComponentElement> components = new ArrayList<>();
        Decl(ProcessorModel m, Node parent, ElementKind kind, String name, String base) {
            super(m,parent,kind,name,base);
        }
        boolean anonymous, unresolved;
        public Name getSimpleName() { return anonymous ? new Text("") : super.getSimpleName(); }
        public Name getQualifiedName() { return new Text(anonymous ? "" : name); }
        public NestingKind getNestingKind() { return anonymous ? NestingKind.ANONYMOUS : owner instanceof Pkg ? NestingKind.TOP_LEVEL : NestingKind.MEMBER; }
        public TypeMirror getSuperclass() { return model.mirror(signature,this); }
        public List<? extends TypeMirror> getInterfaces() { return Collections.unmodifiableList(interfaces); }
        public List<? extends RecordComponentElement> getRecordComponents() { return Collections.unmodifiableList(components); }
        public TypeMirror asType() {
            List<TypeMirror> args = new ArrayList<>();
            for (TypeParameterElement t : params) args.add(t.asType());
            if (unresolved) return new Missing(this,args);
            return new Ref(this,args);
        }
        public <R,P> R accept(ElementVisitor<R,P> v,P p) { return v.visitType(this,p); }
    }

    static final class Var extends Node implements VariableElement {
        Var(Node parent, ElementKind k, String n, String t) { super(parent.model,parent,k,n,t); }
        Decl body;
        Value constant;
        public Object getConstantValue() { return constant==null ? null : constant.getValue(); }
        public <R,P> R accept(ElementVisitor<R,P> v,P p) { return v.visitVariable(this,p); }
    }

    static final class Component extends Node implements RecordComponentElement {
        Component(Node parent, String n, String t) { super(parent.model,parent,ElementKind.RECORD_COMPONENT,n,t); }
        public ExecutableElement getAccessor() {
            for (Element e : owner.members)
                if (e instanceof ExecutableElement && e.getSimpleName().contentEquals(name)) return (ExecutableElement)e;
            return null;
        }
        public <R,P> R accept(ElementVisitor<R,P> v,P p) { return v.visitRecordComponent(this,p); }
    }

    static final class Param extends Node implements TypeParameterElement {
        TypeMirror lower=new Null();
        final List<TypeMirror> bounds = new ArrayList<>();
        Param(Node parent,String name) { super(parent.model,parent,ElementKind.TYPE_PARAMETER,name,name); }
        public Element getGenericElement() { return owner; }
        public List<? extends TypeMirror> getBounds() { return Collections.unmodifiableList(bounds); }
        public TypeMirror asType() { return new Generic(this); }
        public <R,P> R accept(ElementVisitor<R,P> v,P p) { return v.visitTypeParameter(this,p); }
    }

    static final class Method extends Node implements ExecutableElement {
        final List<VariableElement> arguments = new ArrayList<>();
        Method(Node parent, ElementKind k, String n, String t) { super(parent.model,parent,k,n,t); }
        public List<? extends VariableElement> getParameters() { return Collections.unmodifiableList(arguments); }
        public TypeMirror getReturnType() { return declaredType(); }
        public String toString() {
            String label=kind==ElementKind.CONSTRUCTOR ? owner.getSimpleName().toString() : name;
            return typeParameters(this,false)+label+parameters(this,null);
        }
        String receiver="";
        public TypeMirror getReceiverType() { return model.mirror(receiver,this); }
        public TypeMirror asType() { return new Function(this); }
        final List<TypeMirror> thrown = new ArrayList<>();
        boolean varargs,compact;
        Value defaultValue;
        public boolean isVarArgs() { return varargs; }
        public boolean isDefault() { return flags.contains(Modifier.DEFAULT); }
        public List<? extends TypeMirror> getThrownTypes() { return new MirrorList(thrown); }
        public AnnotationValue getDefaultValue() { return defaultValue; }
        public <R,P> R accept(ElementVisitor<R,P> v,P p) { return v.visitExecutable(this,p); }
    }

    static abstract class Mirror extends Annotated implements TypeMirror {
        final TypeKind kind;
        final String name;
        Mirror(TypeKind k,String n) { kind=k; name=n; }
        public TypeKind getKind() { return kind; }
        String annotationPrefix() {
            StringBuilder text=new StringBuilder();
            for (AnnotationMirror a : annotations) text.append(a).append(' ');
            return text.toString();
        }
        public String toString() { return annotations.isEmpty() ? name : annotationPrefix()+name; }
    }
    static final class None extends Mirror implements NoType {
        None(TypeKind k,String name) { super(k,name); }
        public <R,P> R accept(TypeVisitor<R,P> v,P p) { return v.visitNoType(this,p); }
    }
    static final class Null extends Mirror implements NullType {
        Null() { super(TypeKind.NULL,"<nulltype>"); }
        public <R,P> R accept(TypeVisitor<R,P> v,P p) { return v.visitNull(this,p); }
    }
    static final class Primitive extends Mirror implements PrimitiveType {
        Primitive(TypeKind k) { super(k,k.name().toLowerCase(Locale.ROOT)); }
        public <R,P> R accept(TypeVisitor<R,P> v,P p) { return v.visitPrimitive(this,p); }
    }
    static final class Array extends Mirror implements ArrayType {
        final TypeMirror component;
        Array(TypeMirror c) { super(TypeKind.ARRAY,c+"[]"); component=c; }
        public String toString() {
            StringBuilder dimensions=new StringBuilder();
            TypeMirror current=this;
            while (current instanceof Array) {
                Array dim=(Array)current;
                if (!dim.annotations.isEmpty()) dimensions.append(' ').append(dim.annotationPrefix());
                dimensions.append("[]");
                current=dim.component;
            }
            return current.toString()+dimensions;
        }
        public TypeMirror getComponentType() { return component; }
        public <R,P> R accept(TypeVisitor<R,P> v,P p) { return v.visitArray(this,p); }
    }
    static final class Generic extends Mirror implements TypeVariable {
        final Param param;
        final List<TypeMirror> bounds;
        Generic(Param p) { this(p,p.bounds); }
        Generic(Param p,List<TypeMirror> upper) { super(TypeKind.TYPEVAR,p.name); param=p; bounds=upper; }
        public Element asElement() { return param; }
        public TypeMirror getUpperBound() { return bounds.size()==1 ? bounds.get(0) : new Intersection(bounds); }
        public TypeMirror getLowerBound() { return param.lower; }
        public <R,P> R accept(TypeVisitor<R,P> v,P p) { return v.visitTypeVariable(this,p); }
    }
    static final class Intersection extends Mirror implements IntersectionType {
        final List<TypeMirror> bounds;
        Intersection(List<TypeMirror> b) { super(TypeKind.INTERSECTION,join(b).replace(",","&")); bounds=b; }
        public List<? extends TypeMirror> getBounds() { return Collections.unmodifiableList(bounds); }
        public <R,P> R accept(TypeVisitor<R,P> v,P p) { return v.visitIntersection(this,p); }
    }
    static final class Wild extends Mirror implements WildcardType {
        final TypeMirror upper, lower;
        Wild(TypeMirror a,TypeMirror b) {
            super(TypeKind.WILDCARD,a != null ? "? extends "+a : b != null ? "? super "+b : "?");
            upper=a; lower=b;
        }
        public TypeMirror getExtendsBound() { return upper; }
        public TypeMirror getSuperBound() { return lower; }
        public <R,P> R accept(TypeVisitor<R,P> v,P p) { return v.visitWildcard(this,p); }
    }
    static final class Missing extends Ref implements ErrorType {
        Missing(Decl d,List<TypeMirror> a) { super(d,a); }
        public TypeKind getKind() { return TypeKind.ERROR; }
        public <R,P> R accept(TypeVisitor<R,P> v,P p) { return v.visitError(this,p); }
    }
    static class Ref extends Mirror implements DeclaredType {
        final Decl decl;
        final List<TypeMirror> args;
        final Ref outer;
        Ref(Decl d,List<TypeMirror> a) {
            this(d,a,d.owner instanceof Decl && !d.flags.contains(Modifier.STATIC) ? (Ref)d.owner.asType() : null);
        }
        Ref(Decl d,List<TypeMirror> a,Ref enclosing) {
            super(TypeKind.DECLARED,(enclosing==null ? d.name : enclosing+"."+d.getSimpleName())
                +(a.isEmpty() ? "" : "<"+join(a)+">"));
            decl=d;
            args=a;
            outer=enclosing;
        }
        public String toString() {
            if (annotations.isEmpty()) return name;
            StringBuilder text=new StringBuilder();
            if (outer!=null) text.append(outer).append('.');
            else {
                int dot=decl.name.lastIndexOf('.');
                if (dot>=0) text.append(decl.name.substring(0,dot+1));
            }
            for (AnnotationMirror a : annotations) text.append(a).append(' ');
            text.append(decl.getSimpleName());
            if (!args.isEmpty()) text.append('<').append(join(args)).append('>');
            return text.toString();
        }
        public Element asElement() { return decl; }
        public TypeMirror getEnclosingType() {
            if (outer!=null) return outer;
            return decl.model.mirror("");
        }
        public List<? extends TypeMirror> getTypeArguments() { return Collections.unmodifiableList(args); }
        public <R,P> R accept(TypeVisitor<R,P> v,P p) { return v.visitDeclared(this,p); }
    }
    static String join(List<? extends TypeMirror> list) {
        StringBuilder s = new StringBuilder();
        for (TypeMirror t : list) {
            if (s.length()>0) s.append(',');
            s.append(t);
        }
        return s.toString();
    }
    static final class MirrorList extends AbstractList<TypeMirror> {
        final List<TypeMirror> values;
        MirrorList(List<TypeMirror> list) { values=list; }
        public int size() { return values.size(); }
        public TypeMirror get(int i) { return values.get(i); }
        public String toString() { return join(values); }
    }
    static final class Function extends Mirror implements ExecutableType {
        final Method method;
        final List<TypeMirror> args, thrown;
        final TypeMirror result;
        final List<TypeVariable> vars=new ArrayList<>();
        boolean original;
        Function(Method m) { this(m,parameters(m),m.getReturnType(),m.thrown,false); original=true; }
        Function(Method m,List<TypeMirror> a,TypeMirror r,List<TypeMirror> exceptions,boolean erased) {
            super(TypeKind.EXECUTABLE,(erased ? "" : typeParameters(m,false))+"("+join(a)+")"+r);
            method=m; args=a; result=r; thrown=exceptions;
            if (!erased) for (TypeParameterElement p : m.params) vars.add((TypeVariable)p.asType());
        }
        static List<TypeMirror> parameters(Method m) {
            List<TypeMirror> result = new ArrayList<>();
            for (VariableElement v : m.arguments) result.add(v.asType());
            return result;
        }
        public List<? extends TypeMirror> getParameterTypes() { return Collections.unmodifiableList(args); }
        public TypeMirror getReturnType() { return result; }
        public List<? extends TypeVariable> getTypeVariables() { return Collections.unmodifiableList(vars); }
        public TypeMirror getReceiverType() { return original ? method.getReceiverType() : method.model.getNoType(TypeKind.NONE); }
        public List<? extends TypeMirror> getThrownTypes() { return new MirrorList(thrown); }
        public <R,P> R accept(TypeVisitor<R,P> v,P p) { return v.visitExecutable(this,p); }
    }

    static String decode(String s) {
        return s.replace("%09","\t").replace("%0D","\r").replace("%0C","\f")
            .replace("%0A","\n").replace("%3B",";").replace("%7C","|").replace("%25","%");
    }

    // Commas within literals, nested annotations and arrays do not split values.
    static List<String> parts(String s) {
        List<String> result=new ArrayList<>();
        int depth=0, start=0;
        char quote=0;
        for (int i=0;i<s.length();i++) {
            char c=s.charAt(i);
            if (quote!=0) {
                if (c=='\\') i++;
                else if (c==quote) quote=0;
            } else if (c=='"' || c=='\'') quote=c;
            else if (c=='(' || c=='{') depth++;
            else if (c==')' || c=='}') depth--;
            else if (c==',' && depth==0) {
                result.add(s.substring(start,i).trim());
                start=i+1;
            }
        }
        if (!s.substring(start).trim().isEmpty()) result.add(s.substring(start).trim());
        return result;
    }

    static String unquote(String s) {
        StringBuilder value=new StringBuilder();
        for (int i=1;i<s.length()-1;i++) {
            char c=s.charAt(i);
            if (c=='\\') {
                c=s.charAt(++i);
                if (c=='u') {
                    c=(char)Integer.parseInt(s.substring(i+1,i+5),16);
                    i+=4;
                } else {
                    int index="nrtbf".indexOf(c);
                    if (index>=0) c="\n\r\t\b\f".charAt(index);
                }
            }
            value.append(c);
        }
        return value.toString();
    }

    static final class Value implements AnnotationValue {
        final Node member;
        final String signature, raw;
        String location;
        Use owner;
        String path;
        Value at(Use annotation,String key) {
            owner=annotation;
            path=key;
            if (owner!=null && owner.positions!=null) location=owner.positions.get(key);
            return this;
        }
        final Object literal;
        Value(Node m,Object value) { member=m; signature=m.signature; raw=null; literal=value; }
        Value(Node m,String s) { this(m,m.signature,s); }
        Value(Node m,String t,String s) { member=m; signature=t; raw=s; literal=null; }
        public Object getValue() {
            if (literal!=null) return literal;
            ProcessorModel model=member.model;
            String t=signature;
            // The source model wraps array components in brackets to
            // preserve type-use annotations. Binary signatures use T[].
            boolean array=t.startsWith("[") && t.endsWith("]");
            if (array || t.endsWith("[]")) {
                String component=array ? t.substring(1,t.length()-1) : t.substring(0,t.length()-2);
                List<AnnotationValue> values=new ArrayList<>();
                String list=raw.startsWith("{") ? raw.substring(1,raw.length()-1) : raw;
                for (String s : parts(list)) {
                    // A single element written without braces uses the same
                    // syntax node as its implicit one-element array.
                    String key=raw.startsWith("{") ? path+"."+values.size() : path;
                    values.add(new Value(member,component,s).at(owner,key));
                }
                return Collections.unmodifiableList(values);
            }
            if (raw.startsWith("\"")) return unquote(raw);
            if (raw.endsWith(".class")) return model.mirror(raw.substring(0,raw.length()-6));
            if (raw.startsWith("@")) {
                int left=raw.indexOf('(');
                List<String> pairs=new ArrayList<>();
                pairs.add(t);
                if (left>=0) for (String s : parts(raw.substring(left+1,raw.length()-1))) {
                    int split=s.indexOf('=');
                    pairs.add(split<0 ? "value="+s : s.substring(0,split).trim()+"="+s.substring(split+1).trim());
                }
                return new Use(model.external(t,ElementKind.ANNOTATION_TYPE),pairs.toArray(new String[0]),this);
            }
            if (t.equals("boolean")) return Boolean.valueOf(raw);
            // Source constants retain the type of the expression. Apply
            // assignment conversion to the declared annotation member type.
            String number=raw;
            if (raw.startsWith("'")) number=Integer.toString(unquote(raw).charAt(0));
            if (t.equals("byte")) return Byte.decode(number);
            if (t.equals("short")) return Short.decode(number);
            if (t.equals("char")) return (char)Integer.decode(number).intValue();
            if (t.equals("int")) return Integer.decode(number);
            if (t.equals("long") || t.equals("float") || t.equals("double")) {
                if (number.endsWith("L") || number.endsWith("l")) number=number.substring(0,number.length()-1);
                if (t.equals("long")) return Long.decode(number);
                if (number.endsWith("f") || number.endsWith("F")) {
                    float f=Float.parseFloat(number.substring(0,number.length()-1));
                    if (t.equals("double")) return Double.valueOf((double)f);
                    return Float.valueOf(f);
                }
                if (t.equals("float")) return Float.valueOf(number);
                return Double.valueOf(number);
            }
            TypeElement e=model.getTypeElement(t);
            if (e!=null && e.getKind()==ElementKind.ENUM) {
                String simple=raw.substring(raw.lastIndexOf('.')+1);
                for (Element field : e.getEnclosedElements())
                    if (field.getSimpleName().contentEquals(simple)) return field;
            }
            return raw;
        }
        Object proxyValue(Class<?> c) {
            Object v=getValue();
            if (v instanceof TypeMirror) throw new MirroredTypeException((TypeMirror)v);
            if (v instanceof Use) return ((Use)v).instance(c);
            if (v instanceof VariableElement) return Enum.valueOf((Class)c,((VariableElement)v).getSimpleName().toString());
            if (v instanceof List) {
                List<?> items=(List<?>)v;
                Class<?> component=c.getComponentType();
                if (component==Class.class) {
                    List<TypeMirror> mirrors=new ArrayList<>();
                    for (Object item : items) mirrors.add((TypeMirror)((Value)item).getValue());
                    throw new MirroredTypesException(mirrors);
                }
                Object array=java.lang.reflect.Array.newInstance(component,items.size());
                for (int i=0;i<items.size();i++)
                    java.lang.reflect.Array.set(array,i,((Value)items.get(i)).proxyValue(component));
                return array;
            }
            return v;
        }
        public String toString() {
            Object value=getValue();
            if (value instanceof List) {
                StringBuilder result=new StringBuilder("{");
                for (Object item : (List<?>)value) {
                    if (result.length()>1) result.append(", ");
                    result.append(item);
                }
                return result.append('}').toString();
            }
            if (value instanceof TypeMirror) return value+".class";
            if (value instanceof VariableElement) return ((VariableElement)value).getSimpleName().toString();
            if (value instanceof AnnotationMirror || value instanceof Short) return value.toString();
            if (value instanceof String && !raw.startsWith("\"")) return raw;
            return member.model.getConstantExpression(value);
        }
        public <R,P> R accept(AnnotationValueVisitor<R,P> v, P p) {
            Object o = getValue();
            if (o instanceof String) return v.visitString((String)o,p);
            if (o instanceof Integer) return v.visitInt((Integer)o,p);
            if (o instanceof Boolean) return v.visitBoolean((Boolean)o,p);
            if (o instanceof Character) return v.visitChar((Character)o,p);
            if (o instanceof Byte) return v.visitByte((Byte)o,p);
            if (o instanceof Short) return v.visitShort((Short)o,p);
            if (o instanceof Long) return v.visitLong((Long)o,p);
            if (o instanceof Float) return v.visitFloat((Float)o,p);
            if (o instanceof Double) return v.visitDouble((Double)o,p);
            if (o instanceof TypeMirror) return v.visitType((TypeMirror)o,p);
            if (o instanceof AnnotationMirror) return v.visitAnnotation((AnnotationMirror)o,p);
            if (o instanceof VariableElement) return v.visitEnumConstant((VariableElement)o,p);
            if (o instanceof List) return v.visitArray((List<AnnotationValue>)o,p);
            return v.visitUnknown(this,p);
        }
    }

    static final class Use implements AnnotationMirror, java.lang.reflect.InvocationHandler {
        final Decl type;
        final Map<ExecutableElement,AnnotationValue> values = new LinkedHashMap<>();
        String location, symbolLocation;
        Use root;
        Map<String,String> positions;
        String prefix="";
        boolean mandated;
        Use(Decl t, String[] pairs) { this(t,pairs,null); }
        Use(Decl t, String[] pairs,Value parent) {
            type=t;
            root=this;
            if (parent!=null && parent.owner!=null) {
                root=parent.owner.root;
                location=parent.location;
                positions=parent.owner.positions;
                prefix=parent.path+".";
            }
            for (int i=1; i<pairs.length; i++) {
                String pair=pairs[i];
                int split=pair.indexOf('=');
                String key=pair.substring(0,split);
                String raw=pair.substring(split+1);
                if (parent==null) raw=decode(raw);
                if (key.equals("@written")) continue;
                if (key.equals("@symbol")) { symbolLocation=raw; continue; }
                if (key.equals("@")) { location=raw; continue; }
                if (key.startsWith("@value.")) {
                    if (positions==null) positions=new HashMap<>();
                    positions.put(key.substring(7),raw);
                    continue;
                }
                ExecutableElement method=null;
                for (Element member : t.members)
                    if (member instanceof ExecutableElement && member.getSimpleName().contentEquals(key))
                        method=(ExecutableElement)member;
                if (method==null) method=new Method(t,ElementKind.METHOD,key,"java.lang.Object");
                values.put(method,new Value((Node)method,raw).at(this,prefix+key));
            }
        }
        public DeclaredType getAnnotationType() { return (DeclaredType)type.asType(); }
        public Map<? extends ExecutableElement,? extends AnnotationValue> getElementValues() {
            return Collections.unmodifiableMap(values);
        }
        public String toString() {
            StringBuilder result=new StringBuilder("@").append(type.name);
            if (values.isEmpty()) return result.toString();
            result.append('(');
            int count=0;
            for (ExecutableElement key : values.keySet()) {
                if (count++>0) result.append(", ");
                if (values.size()!=1 || !key.getSimpleName().contentEquals("value"))
                    result.append(key.getSimpleName()).append('=');
                result.append(values.get(key));
            }
            return result.append(')').toString();
        }
        Object instance(Class<?> c) {
            return java.lang.reflect.Proxy.newProxyInstance(c.getClassLoader(),new Class<?>[]{c},this);
        }
        // Compare the declared members including defaults. Class literals are
        // mirrors here, so invoking their accessors would throw instead.
        Object comparableValue(Value v,Class<?> result) {
            Object value=v.getValue();
            if (value instanceof TypeMirror) return value.toString();
            if (value instanceof List) {
                List<Object> list=new ArrayList<>();
                for (Object child : (List<?>)value)
                    list.add(comparableValue((Value)child,result.getComponentType()));
                return list;
            }
            return v.proxyValue(result);
        }
        Map<String,Object> members(Class<?> annotation) {
            Map<String,Object> result=new LinkedHashMap<>();
            Map<? extends ExecutableElement,? extends AnnotationValue> all=type.model.getElementValuesWithDefaults(this);
            for (java.lang.reflect.Method method : annotation.getDeclaredMethods()) {
                String name=method.getName();
                for (ExecutableElement key : all.keySet())
                    if (key.getSimpleName().contentEquals(name))
                        result.put(name,comparableValue((Value)all.get(key),method.getReturnType()));
            }
            return result;
        }
        public Object invoke(Object proxy, java.lang.reflect.Method method, Object[] args) {
            String name = method.getName();
            if (name.equals("annotationType")) return proxy.getClass().getInterfaces()[0];
            if (name.equals("toString")) return toString();
            if (name.equals("hashCode")) {
                Map<String,Object> values=members(proxy.getClass().getInterfaces()[0]);
                int hash=0;
                for (String key : values.keySet())
                    hash+=(127*key.hashCode()) ^ values.get(key).hashCode();
                return hash;
            }
            if (name.equals("equals")) {
                Object other=args[0];
                if (proxy==other) return true;
                Class<?> annotation=proxy.getClass().getInterfaces()[0];
                if (!annotation.isInstance(other) || !java.lang.reflect.Proxy.isProxyClass(other.getClass())) return false;
                Object handler=java.lang.reflect.Proxy.getInvocationHandler(other);
                return handler instanceof Use && members(annotation).equals(((Use)handler).members(annotation));
            }
            Map<? extends ExecutableElement,? extends AnnotationValue> all=type.model.getElementValuesWithDefaults(this);
            for (ExecutableElement key : all.keySet())
                if (key.getSimpleName().contentEquals(name)) return ((Value)all.get(key)).proxyValue(method.getReturnType());
            return method.getDefaultValue();
        }
    }

    static String container(Decl item) {
        for (AnnotationMirror a : item.annotations)
            if (a.getAnnotationType().toString().equals("java.lang.annotation.Repeatable"))
                for (AnnotationValue v : a.getElementValues().values()) return v.getValue().toString();
        return null;
    }

    // Repeatable annotations are exposed as one container in the declaration
    // model. Only getAnnotationsByType expands the container for its caller.
    void groupRepeated(Node node) {
        if (node.annotations.size()<2) return;
        for (int i=0;i<node.annotations.size();i++) {
            Use first=(Use)node.annotations.get(i);
            String name=container(first.type);
            if (name==null) continue;
            List<Use> repeated=new ArrayList<>();
            repeated.add(first);
            for (int j=i+1;j<node.annotations.size();) {
                Use next=(Use)node.annotations.get(j);
                if (next.type!=first.type) { j++; continue; }
                repeated.add(next);
                node.annotations.remove(j);
            }
            if (repeated.size()>1) {
                // Preserve the original mirrors, including each diagnostic
                // location. Their display strings are not a wire format.
                Decl type=external(name,ElementKind.ANNOTATION_TYPE);
                Use group=new Use(type,new String[]{name});
                for (Element e : type.members) {
                    if (!(e instanceof Method) || !e.getSimpleName().contentEquals("value")) continue;
                    Method method=(Method)e;
                    List<AnnotationValue> entries=new ArrayList<>();
                    for (Use use : repeated) entries.add(new Value(method,use));
                    group.values.put(method,new Value(method,Collections.unmodifiableList(entries)));
                }
                group.mandated=true;
                node.annotations.set(i,group);
            }
        }
    }

    Pkg pkg(Mod m,String name) {
        Pkg p=m.packages.get(name);
        if (p==null) {
            p=new Pkg(this,name);
            m.packages.put(name,p);
            p.attach(m);
        }
        return p;
    }
    Mod context(Node node) {
        if (node!=null) {
            Mod m=(Mod)getModuleOf(node);
            if (m!=null) return m;
        }
        return current;
    }
    static String prefix(String name) {
        int dot=name.lastIndexOf('.');
        return dot<0 ? "" : name.substring(0,dot);
    }
    Decl external(String name, ElementKind kind) {
        return external(current,name,kind);
    }
    Decl external(Mod m,String name,ElementKind kind) {
        if (!m.has(name) && owners.containsKey(name)) m=owners.get(name);
        Decl d=m.declarations.get(name);
        if (d==null) {
            String line=m.binaries.get(name);
            if (line!=null) {
                enter(Arrays.asList(line.split("\f",-1)),true);
                d=m.declarations.get(name);
            } else {
                String base = name.equals("java.lang.Object") || kind.isInterface() ? "" : "java.lang.Object";
                d=new Decl(this,pkg(m,prefix(name)),kind,name,base);
                m.declarations.put(name,d);
                index(m,name);
            }
        }
        return d;
    }
    static boolean hasTarget(String targets,String name) {
        // PARAMETER and TYPE_PARAMETER are distinct ElementType constants.
        int pos=targets.indexOf(name);
        while (pos>=0) {
            int end=pos+name.length();
            if ((pos==0 || !Character.isJavaIdentifierPart(targets.charAt(pos-1)))
                && (end==targets.length() || !Character.isJavaIdentifierPart(targets.charAt(end)))) return true;
            pos=targets.indexOf(name,end);
        }
        return false;
    }
    void separateTypeUses(Node node) {
        if (!(node instanceof Var || node instanceof Method || node instanceof Component)) return;
        String target=node.kind.name();
        for (int i=node.annotations.size()-1;i>=0;i--) {
            Use use=(Use)node.annotations.get(i);
            // Record annotations are not visible until the declaration's
            // @Target is known. Keep their original position for re-entry.
            if (use.type.unresolved && (node instanceof Component || node.componentMember)) {
                node.annotations.remove(i);
                continue;
            }
            for (AnnotationMirror meta : use.type.annotations) {
                if (!meta.getAnnotationType().toString().equals("java.lang.annotation.Target")) continue;
                for (AnnotationValue v : meta.getElementValues().values()) {
                    String targets=v.toString();
                    boolean typeUse=hasTarget(targets,"TYPE_USE");
                    if (typeUse && !node.typeUses.contains(use)) node.typeUses.add(0,use);
                    if ((typeUse || node instanceof Component || node.componentMember) && !hasTarget(targets,target))
                        node.annotations.remove(i);
                }
            }
        }
    }

    // Error symbols participate in processor selection but must never
    // become visible to Elements.getTypeElement or reserve a Filer name.
    static final class Deferred {
        final Node node;
        final Annotated target;
        final String[] parts;
        final Use use;
        Deferred(Node n,Annotated t,String[] p,Use u) { node=n; target=t; parts=p; use=u; }
    }
    final List<Deferred> deferred=new ArrayList<>();
    // Until all annotation types exist, keep the source order before
    // @Target separates declarations from type uses. Record members share
    // the same source use but need independent target filtering.
    final Map<Node,List<AnnotationMirror>> pendingAnnotations=new LinkedHashMap<>();
    final Map<Mod,Map<String,Decl>> errors=new HashMap<>();
    Use annotation(Node node,Annotated target,String[] parts,int position) {
        Mod site=context(node);
        String name=parts[0];
        if (parts.length>2 && parts[2].startsWith("@written=")) {
            // A declaration in another, unreadable module cannot resolve
            // this use, even if it has exactly the same qualified name.
            Decl resolved=(Decl)getTypeElement(site,name);
            if (resolved!=null) return new Use(resolved,parts);
            Map<String,Decl> symbols=errors.get(site);
            if (symbols==null) { symbols=new HashMap<>(); errors.put(site,symbols); }
            String written=decode(parts[2].substring(9));
            String key=name+"|"+written;
            Decl type=symbols.get(key);
            if (type==null) {
                Pkg owner=site.packages.get(prefix(name));
                if (owner==null) {
                    owner=new Pkg(this,prefix(name));
                    owner.module=site;
                }
                type=new Decl(this,owner,ElementKind.CLASS,written,"java.lang.Object");
                type.unresolved=true;
                symbols.put(key,type);
            }
            Use use=new Use(type,parts);
            // Signatures can be read repeatedly. Keep the original target
            // for cached bounds and avoid multiplying diagnostics on queries.
            for (Deferred d : deferred)
                if (d.use.symbolLocation.equals(use.symbolLocation)) return d.use;
            deferred.add(position,new Deferred(node,target,parts,use));
            return use;
        }
        return new Use(external(site,name,ElementKind.ANNOTATION_TYPE),parts);
    }
    void resolveDeferred() {
        Map<Use,Use> resolvedUses=new HashMap<>();
        for (int i=deferred.size()-1;i>=0;i--) {
            Deferred d=deferred.get(i);
            Decl resolved=(Decl)getTypeElement(context(d.node),d.parts[0]);
            if (resolved==null) continue;
            Use replacement=new Use(resolved,d.parts);
            if (d.target==d.node) resolvedUses.put(d.use,replacement);
            else {
                int pos=d.target.annotations.indexOf(d.use);
                if (pos>=0) d.target.annotations.set(pos,replacement);
            }
            deferred.remove(i);
        }
        if (resolvedUses.isEmpty()) return;
        List<Node> completed=new ArrayList<>();
        for (Node node : pendingAnnotations.keySet()) {
            List<AnnotationMirror> original=pendingAnnotations.get(node);
            boolean changed=false, unresolved=false;
            for (int i=0;i<original.size();i++) {
                Use use=(Use)original.get(i);
                Use replacement=resolvedUses.get(use);
                if (replacement!=null) {
                    original.set(i,replacement);
                    changed=true;
                } else if (use.type.unresolved) unresolved=true;
            }
            if (!changed) continue;
            node.annotations.clear();
            node.annotations.addAll(original);
            node.typeUses.clear();
            groupRepeated(node);
            separateTypeUses(node);
            if (!unresolved) completed.add(node);
        }
        for (Node node : completed) pendingAnnotations.remove(node);
    }

    final Map<String,List<String>> unresolvedSignatures=new LinkedHashMap<>();
    void clearRound() { roots.clear(); annotated.clear(); annotatedElements.clear(); }

    // Register all types before resolving forward references in annotations,
    // fields and supertypes. Parent indices follow the parser's nesting depth.
    void readRound() throws IOException {
        clearRound();
        List<String> lines = java.nio.file.Files.readAllLines(new File("/generated/.unjw-round").toPath());
        int start=0;
        Map<Pkg,String> packageAnnotations=new LinkedHashMap<>();
        while (start<lines.size() && lines.get(start).startsWith("B\t")) {
            String line=lines.get(start++);
            int pos=line.indexOf('\t',2)+1;
            String name=line.substring(pos,line.indexOf('\t',pos));
            int end=line.indexOf('\f');
            String[] header=(end<0 ? line : line.substring(0,end)).split("\t",-1);
            Mod mod=module(header[10]);
            String owner=header[11];
            if (owner.isEmpty()) {
                owner=prefix(name);
                Pkg p=pkg(mod,owner);
                if (name.endsWith(".package-info")) {
                    if (!header[5].isEmpty() && !packageAnnotations.containsKey(p))
                        packageAnnotations.put(p,header[5]);
                    continue;
                }
            }
            if (mod.binaries.containsKey(name)) continue;
            mod.binaries.put(name,line);
            index(mod,name);
            List<String> children=mod.binaryMembers.get(owner);
            if (children==null) {
                children=new ArrayList<>();
                mod.binaryMembers.put(owner,children);
            }
            children.add(name);
        }
        // Defer service type resolution until getDirectives is called.
        while (start<lines.size() && lines.get(start).startsWith("D\t")) {
            String[] fields=lines.get(start++).split("\t",-1);
            Mod mod=module(fields[1]);
            mod.open=Boolean.parseBoolean(fields[2]);
            mod.automatic=Boolean.parseBoolean(fields[3]);
            mod.descriptor=fields[4];
            if (Boolean.parseBoolean(fields[5])) resolvedModules.add(mod);
        }
        if (current==null) current=module("");
        resolvedModules.add(module(""));
        for (int i=start;i<lines.size();i++) {
            String line=lines.get(i);
            if (line.startsWith("M\t")) sourceModules.add(module(line.substring(2)));
            if (line.equals("MULTI")) multiModule=true;
        }
        resolvedModules.addAll(sourceModules);
        if (sourceModules.size()==1) current=sourceModules.iterator().next();
        enter(lines.subList(start,lines.size()),false);
        for (Pkg p : packageAnnotations.keySet()) {
            if (p.source==null) enterAnnotations(p,packageAnnotations.get(p));
        }
        resolveDeferred();
    }

    void enterAnnotations(Node node,String encoded) {
        for (String entry : encoded.split(";")) {
            Use use=annotation(node,node,entry.split("[|]"),deferred.size());
            node.annotations.add(use);
            if (node instanceof Decl && use.type.name.equals("java.lang.annotation.Inherited"))
                inherited.add((Decl)node);
        }
    }

    void enter(List<String> lines, boolean binary) {
        List<Node> nodes=new ArrayList<>();
        List<Node> parents=new ArrayList<>();
        Mod active=current;
        SourceFile file=null;
        for (String line : lines) {
            if (line.startsWith("S\t")) {
                String[] data=line.split("\t",-1);
                file=new SourceFile(decode(data[1]),decode(data[2]),data.length>3 && data[3].equals("IMPLICIT"));
                continue;
            }
            if (line.equals("MULTI")) continue;
            if (line.startsWith("M\t")) { active=module(line.substring(2)); continue; }
            String[] f=line.split("\t",-1);
            if (f[0].equals("U")) {
                String key=(multiModule ? active.getQualifiedName()+"/" : "")+f[1];
                List<String> diagnostics=unresolvedSignatures.get(key);
                if (diagnostics==null) {
                    diagnostics=new ArrayList<>();
                    unresolvedSignatures.put(key,diagnostics);
                }
                diagnostics.add(decode(f[3])+": ERROR: cannot find symbol\n  symbol:   class "
                    +f[1].substring(f[1].lastIndexOf('.')+1)+"\n  location: class "+f[2]);
                continue;
            }
            int depth=f[0].equals("B") ? 0 : Integer.parseInt(f[0]);
            ElementKind kind=ElementKind.valueOf(f[1]);
            String n=f[2];
            if (binary && depth==0) active=module(f[10]);
            Node owner=depth==0 ? active : parents.get(depth-1);
            if (depth==0 && (kind.isClass() || kind.isInterface())) {
                if (f.length>11 && !f[11].isEmpty()) owner=external(active,f[11],ElementKind.CLASS);
                else owner=pkg(active,prefix(n));
            }
            Node node;
            if (kind==ElementKind.MODULE) {
                node=module(n);
                ((Mod)node).open=f[3].equals("open");
            } else if (kind==ElementKind.PACKAGE) {
                node=pkg(active,n);
            }
            else if (kind.isClass() || kind.isInterface()) {
                if (owner.kind==ElementKind.ENUM_CONSTANT) {
                    Decl parent=(Decl)owner.owner;
                    Decl body=new Decl(this,owner,kind,n,parent.name);
                    body.anonymous=true;
                    body.flags.add(Modifier.FINAL);
                    ((Var)owner).body=body;
                    parent.permitted.add(body.asType());
                    node=body;
                } else {
                    Decl d=new Decl(this,owner,kind,n,f[3]);
                    active.declarations.put(n,d);
                    index(active,n);
                    node=d;
                }
            } else if (kind==ElementKind.METHOD || kind==ElementKind.CONSTRUCTOR) {
                node=new Method(owner,kind,n,f[3]);
            } else if (kind==ElementKind.TYPE_PARAMETER) {
                Param p=new Param(owner,n);
                owner.params.add(p);
                node=p;
            } else if (kind==ElementKind.RECORD_COMPONENT) {
                Component c=new Component(owner,n,f[3]);
                ((Decl)owner).components.add(c);
                node=c;
            } else {
                Var var=new Var(owner,kind,n,f[3]);
                if (kind==ElementKind.PARAMETER) ((Method)owner).arguments.add(var);
                node=var;
            }
            node.source=file;
            if (!binary && file==null && depth==0 && node instanceof Decl) {
                String prefix=multiModule ? active.getQualifiedName()+"/" : "";
                String entry=getBinaryName((Decl)node).toString().replace('.','/')+".class";
                node.source=new ProcessorHost.Output("/classes/"+prefix+entry,JavaFileObject.Kind.CLASS,false);
            }
            if (!binary && depth==0 && (file==null || !file.implicit)) roots.add(node);
            if (owner.kind!=ElementKind.ENUM_CONSTANT && kind!=ElementKind.PARAMETER && kind!=ElementKind.TYPE_PARAMETER && kind!=ElementKind.PACKAGE && kind!=ElementKind.MODULE)
                owner.members.add(node);
            if (!f[4].isEmpty()) for (String flag : f[4].split(",")) if (flag.equals("MANDATED")) node.mandated=true;
                else if (flag.equals("DEPRECATED")) node.deprecated=true;
                else if (!flag.isEmpty()) node.flags.add(Modifier.valueOf(flag));
            if (kind.isInterface()) node.flags.add(Modifier.ABSTRACT);
            if (owner instanceof Decl && (kind.isInterface() || kind==ElementKind.ENUM || kind==ElementKind.RECORD || (kind.isClass() && owner.kind.isInterface())))
                node.flags.add(Modifier.STATIC);
            if (kind==ElementKind.RECORD) node.flags.add(Modifier.FINAL);
            if (f.length>7 && !f[7].isEmpty()) {
                Value v=new Value(node,decode(f[7]));
                if (node instanceof Method) ((Method)node).defaultValue=v;
                if (node instanceof Var) ((Var)node).constant=v;
            }
            if (node instanceof Method && f.length>8) ((Method)node).varargs=!f[8].isEmpty();
            if (f.length>9 && !f[9].isEmpty()) {
                node.markdown=f[9].startsWith("!");
                node.doc=decode(f[9].substring(1));
            }
            if (node instanceof Method && f.length>10) ((Method)node).receiver=f[10];
            if (node instanceof Method && f.length>14) ((Method)node).compact=f[14].equals("COMPACT");
            if (f.length>13) node.location=decode(f[13]);
            if (parents.size()==depth) parents.add(node);
            else parents.set(depth,node);
            nodes.add(node);
        }
        // Enter member signatures before attributing annotations on the
        // members themselves. This is observable in deferred diagnostics.
        Map<Node,String> memberAnnotations=new LinkedHashMap<>();
        int i=0;
        for (String line : lines) {
            if (line.equals("MULTI") || line.startsWith("M\t") || line.startsWith("S\t") || line.startsWith("U\t")) continue;
            String[] f=line.split("\t",-1);
            Node node=nodes.get(i++);
            if (!f[6].isEmpty()) for (String t : f[6].split(";")) {
                if (node instanceof Mod) ((Mod)node).add(t);
                if (node instanceof Decl) ((Decl)node).interfaces.add(mirror(t,node));
                if (node instanceof Param) ((Param)node).bounds.add(mirror(t,node));
                if (node instanceof Method) ((Method)node).thrown.add(mirror(t,node));
            }
            if (node instanceof Param && ((Param)node).bounds.isEmpty())
                ((Param)node).bounds.add(mirror("java.lang.Object"));
            if (node instanceof Decl && f.length>12 && !f[12].isEmpty()) {
                node.flags.add(Modifier.SEALED);
                for (String t : f[12].split(";")) ((Decl)node).permitted.add(mirror(t,node));
            }
            // Register unresolved uses even when processors never query
            // this signature. These are not declaration annotations.
            if (!binary && node.signature.contains("@written=")) mirror(node.signature,node);
            if (node instanceof Method && ((Method)node).receiver.contains("@written="))
                mirror(((Method)node).receiver,node);
            if (!f[5].isEmpty()) {
                if (binary || node instanceof Decl || node instanceof Mod || node instanceof Pkg)
                    enterAnnotations(node,f[5]);
                else memberAnnotations.put(node,f[5]);
            }
        }
        if (binary) return;
        for (Node node : memberAnnotations.keySet()) enterAnnotations(node,memberAnnotations.get(node));
        List<Node> generatedMembers=new ArrayList<>();
        for (Node node : nodes) {
            if (!(node.source instanceof SourceFile)) continue;
            if (node.kind==ElementKind.RECORD) completeRecord((Decl)node,generatedMembers);
            if (node.kind==ElementKind.ENUM) completeEnum((Decl)node);
        }
        nodes.addAll(generatedMembers);
        for (Node node : nodes) {
            for (AnnotationMirror a : node.annotations) {
                if (((Use)a).type.unresolved) {
                    pendingAnnotations.put(node,new ArrayList<>(node.annotations));
                    break;
                }
            }
            groupRepeated(node);
            separateTypeUses(node);
        }
        for (Element root : roots) indexAnnotations((Node)root);
    }

    // Scan the completed element tree in declaration order. Record fields,
    // parameters and accessors are synthesized after the initial parsing.
    void indexAnnotations(Node node) {
        for (AnnotationMirror a : getAllAnnotationMirrors(node)) {
            TypeElement name=(TypeElement)a.getAnnotationType().asElement();
            Set<Element> set=annotated.get(name);
            if (set==null) { set=new LinkedHashSet<>(); annotated.put(name,set); }
            set.add(node);
            annotatedElements.add(node);
        }
        for (TypeParameterElement p : node.params) indexAnnotations((Node)p);
        if (node instanceof Decl)
            for (Element member : node.members) indexAnnotations((Node)member);
        if (node instanceof Method)
            for (VariableElement arg : ((Method)node).arguments) indexAnnotations((Node)arg);
    }

    public PackageElement getPackageElement(CharSequence n) {
        String name=n.toString();
        if (!moduleAware || name.isEmpty()) return lookupPackage(current,name);
        Pkg result=null;
        for (Mod m : resolvedModules) {
            Pkg p=m.packages.get(name);
            if (p==null) continue;
            if (result!=null) return null;
            result=p;
        }
        return result;
    }
    public TypeElement getTypeElement(CharSequence n) {
        String name=n.toString();
        Mod owner=owners.get(name);
        if (owner==null || ambiguous.contains(name)) return null;
        return external(owner,name,ElementKind.CLASS);
    }
    public Map<? extends ExecutableElement,? extends AnnotationValue> getElementValuesWithDefaults(AnnotationMirror a) {
        Map<ExecutableElement,AnnotationValue> all=new LinkedHashMap<>(a.getElementValues());
        for (Element e : a.getAnnotationType().asElement().getEnclosedElements()) {
            if (!(e instanceof ExecutableElement)) continue;
            ExecutableElement key=(ExecutableElement)e;
            if (!all.containsKey(key) && key.getDefaultValue()!=null) all.put(key,key.getDefaultValue());
        }
        return Collections.unmodifiableMap(all);
    }
    static final class SourceFile extends SimpleJavaFileObject {
        final String path,contents;
        final boolean implicit;
        SourceFile(String path,String contents,boolean implicit) {
            super(new File(path).toURI(),JavaFileObject.Kind.SOURCE);
            this.path=path;
            this.contents=contents;
            this.implicit=implicit;
        }
        public String getName() { return path; }
        public CharSequence getCharContent(boolean ignore) { return contents; }
        public Reader openReader(boolean ignore) { return new StringReader(contents); }
        public InputStream openInputStream() {
            return new ByteArrayInputStream(contents.getBytes(java.nio.charset.StandardCharsets.UTF_8));
        }
    }
    // The file manager synthesizes platform declarations from unjw's
    // runtime registry. No host JDK or JDK installation path is involved.
    final ProcessorHost.Inputs inputs=new ProcessorHost.Inputs();
    private JavaFileManager platformFiles;
    JavaFileObject platformFile(Mod module,String name) throws IOException {
        if (platformFiles==null)
            platformFiles=ToolProvider.getSystemJavaCompiler().getStandardFileManager(null,null,null);
        JavaFileManager.Location location=platformFiles.getLocationForModule(StandardLocation.SYSTEM_MODULES,module.name);
        if (location==null) return null;
        return platformFiles.getJavaFileForInput(location,name,JavaFileObject.Kind.CLASS);
    }
    public JavaFileObject getFileObjectOf(Element e) {
        while (e instanceof Node) {
            Node n=(Node)e;
            if (n.source!=null) return n.source;
            if (n instanceof Decl || n instanceof Mod) {
                Mod module=(Mod)getModuleOf(n);
                String name=n instanceof Mod ? "module-info" : getBinaryName((Decl)n).toString();
                try {
                    String owner=module==null ? "" : module.name;
                    String entry="/classpath/"+name.replace('.','/')+".class";
                    if (!owner.isEmpty() && n instanceof Decl) {
                        n.source=inputs.find("patch/"+owner,entry,JavaFileObject.Kind.CLASS);
                        if (n.source!=null) return n.source;
                    }
                    if (!owner.isEmpty() && !inputs.modules.contains(owner)) {
                        n.source=platformFile(module,name);
                    } else if (!owner.isEmpty() || n instanceof Decl) {
                        n.source=inputs.lookup(owner,entry,JavaFileObject.Kind.CLASS);
                    }
                    return n.source;
                } catch (FileNotFoundException ex) {
                    return null;
                } catch (IOException ex) {
                    throw new UncheckedIOException(ex);
                }
            }
            e=n.owner;
        }
        return null;
    }
    public Origin getOrigin(Element e) { return ((Node)e).mandated ? Origin.MANDATED : Origin.EXPLICIT; }
    public Origin getOrigin(ModuleElement m,Directive d) {
        return d instanceof Mod.Requires && ((Mod.Requires)d).mandated ? Origin.MANDATED : Origin.EXPLICIT;
    }
    public Origin getOrigin(javax.lang.model.AnnotatedConstruct e,AnnotationMirror a) {
        return a instanceof Use && ((Use)a).mandated ? Origin.MANDATED : Origin.EXPLICIT;
    }
    public DocCommentKind getDocCommentKind(Element e) {
        Node n=(Node)e;
        if (n.doc==null) return null;
        return n.markdown ? DocCommentKind.END_OF_LINE : DocCommentKind.TRADITIONAL;
    }
    public RecordComponentElement recordComponentFor(ExecutableElement method) {
        if (!(method.getEnclosingElement() instanceof Decl)) return null;
        for (RecordComponentElement c : ((Decl)method.getEnclosingElement()).components)
            if (c.getAccessor()==method) return c;
        return null;
    }
    public boolean isCompactConstructor(ExecutableElement e) { return ((Method)e).compact; }
    public boolean isCanonicalConstructor(ExecutableElement e) {
        if (e.getKind()!=ElementKind.CONSTRUCTOR || e.getEnclosingElement().getKind()!=ElementKind.RECORD) return false;
        Decl record=(Decl)e.getEnclosingElement();
        if (record.components.size()!=e.getParameters().size()) return false;
        for (int i=0;i<record.components.size();i++)
            if (!isSameType(record.components.get(i).asType(),e.getParameters().get(i).asType())) return false;
        return true;
    }
    private void completeEnum(Decl type) {
        type.flags.add(type.permitted.isEmpty() ? Modifier.FINAL : Modifier.SEALED);
        boolean hasConstructor=false;
        for (Element e : type.members) {
            if (e.getKind()==ElementKind.CONSTRUCTOR) {
                hasConstructor=true;
                ((Node)e).flags.add(Modifier.PRIVATE);
            }
            if (e.getModifiers().contains(Modifier.ABSTRACT) && e.getKind()==ElementKind.METHOD)
                type.flags.add(Modifier.ABSTRACT);
        }
        if (!hasConstructor) {
            Method ctor=new Method(type,ElementKind.CONSTRUCTOR,"<init>","void");
            ctor.mandated=true;
            ctor.flags.add(Modifier.PRIVATE);
            type.members.add(0,ctor);
        }
        Method values=new Method(type,ElementKind.METHOD,"values",type.name+"[]");
        Method valueOf=new Method(type,ElementKind.METHOD,"valueOf",type.name);
        valueOf.arguments.add(new Var(valueOf,ElementKind.PARAMETER,"name","java.lang.String"));
        for (Method m : new Method[]{valueOf,values}) {
            m.flags.add(Modifier.PUBLIC);
            m.flags.add(Modifier.STATIC);
            type.members.add(0,m);
        }
    }
    // Copy before filtering by @Target. A single component spelling may
    // denote different declaration and type annotations on each member.
    private void fromComponent(Node component,Node member) {
        member.componentMember=true;
        member.source=component.source;
        member.annotations.addAll(component.annotations);
    }
    private void completeRecord(Decl record,List<Node> generated) {
        boolean canonical=false;
        for (Element e : record.members) {
            if (!(e instanceof Method) || !isCanonicalConstructor((Method)e)) continue;
            canonical=true;
            Method ctor=(Method)e;
            if (ctor.compact) {
                for (int i=0;i<record.components.size();i++)
                    fromComponent((Node)record.components.get(i),(Node)ctor.arguments.get(i));
            }
        }
        if (!canonical) {
            Method ctor=new Method(record,ElementKind.CONSTRUCTOR,"<init>","void");
            ctor.mandated=true;
            for (Modifier flag : record.flags)
                if (flag==Modifier.PUBLIC || flag==Modifier.PROTECTED || flag==Modifier.PRIVATE) ctor.flags.add(flag);
            for (RecordComponentElement c : record.components) {
                Node component=(Node)c;
                Var parameter=new Var(ctor,ElementKind.PARAMETER,component.name,component.signature);
                fromComponent(component,parameter);
                ctor.arguments.add(parameter);
                generated.add(parameter);
            }
            record.members.add(record.components.size(),ctor);
        }
        int fieldIndex=record.components.size();
        for (RecordComponentElement c : record.components) {
            Node component=(Node)c;
            Var field=new Var(record,ElementKind.FIELD,component.name,component.signature);
            field.flags.add(Modifier.PRIVATE);
            field.flags.add(Modifier.FINAL);
            fromComponent(component,field);
            field.location=component.location;
            generated.add(field);
            record.members.add(fieldIndex++,field);
        }
        for (String name : new String[]{"toString","hashCode","equals"}) {
            boolean exists=false;
            for (Element e : record.members) {
                if (!(e instanceof Method) || !e.getSimpleName().contentEquals(name)) continue;
                Method method=(Method)e;
                if (name.equals("equals") ? method.arguments.size()==1 && named(method.arguments.get(0).asType(),"java.lang.Object")
                        : method.arguments.isEmpty()) exists=true;
            }
            if (exists) continue;
            Method m=new Method(record,ElementKind.METHOD,name,name.equals("equals") ? "boolean" : name.equals("hashCode") ? "int" : "java.lang.String");
            m.flags.add(Modifier.PUBLIC);
            m.flags.add(Modifier.FINAL);
            if (name.equals("equals")) m.arguments.add(new Var(m,ElementKind.PARAMETER,"o","java.lang.Object"));
            record.members.add(m);
        }
        for (RecordComponentElement c : record.components) {
            if (c.getAccessor()!=null) continue;
            Node component=(Node)c;
            Method accessor=new Method(record,ElementKind.METHOD,component.name,component.signature);
            accessor.flags.add(Modifier.PUBLIC);
            fromComponent(component,accessor);
            generated.add(accessor);
            record.members.add(accessor);
        }
    }
    public TypeMirror stripAnnotations(TypeMirror t) {
        if (t instanceof Array) return new Array(stripAnnotations(((Array)t).component));
        if (t instanceof Ref) {
            Ref ref=(Ref)t;
            List<TypeMirror> args=new ArrayList<>();
            for (TypeMirror arg : ref.args) args.add(stripAnnotations(arg));
            if (ref instanceof Missing) return new Missing(ref.decl,args);
            return new Ref(ref.decl,args,ref.outer==null ? null : (Ref)stripAnnotations(ref.outer));
        }
        if (t instanceof Generic) return new Generic(((Generic)t).param,((Generic)t).bounds);
        if (t instanceof Primitive) return new Primitive(t.getKind());
        if (t instanceof Wild) {
            Wild w=(Wild)t;
            return new Wild(w.upper==null ? null : stripAnnotations(w.upper),w.lower==null ? null : stripAnnotations(w.lower));
        }
        return t;
    }

    public String getDocComment(Element e) { return ((Node)e).doc; }
    public boolean isDeprecated(Element e) {
        Node node=(Node)e;
        // The attribute on package-info.class belongs to that class file.
        // Source package annotations apply directly to the package symbol.
        if (node instanceof Pkg && node.source==null) return false;
        if (node.deprecated) return true;
        if (node.doc!=null) {
            for (String line : node.doc.split("\n")) {
                String text=line.trim();
                if (text.startsWith("@deprecated") &&
                    (text.length()==11 || Character.isWhitespace(text.charAt(11)))) return true;
            }
        }
        for (AnnotationMirror a : e.getAnnotationMirrors())
            if (a.getAnnotationType().toString().equals("java.lang.Deprecated")) return true;
        return false;
    }
    public TypeElement getEnumConstantBody(VariableElement e) {
        return e.getKind()==ElementKind.ENUM_CONSTANT ? ((Var)e).body : null;
    }
    public Name getBinaryName(TypeElement t) {
        if (((Decl)t).anonymous) return getName(((Decl)t).name);
        Element parent=t.getEnclosingElement();
        if (parent instanceof TypeElement) return getName(getBinaryName((TypeElement)parent)+"$"+t.getSimpleName());
        return t.getQualifiedName();
    }
    public PackageElement getPackageOf(Element e) {
        while (e!=null && !(e instanceof PackageElement)) e=e.getEnclosingElement();
        return (PackageElement)e;
    }
    public List<? extends Element> getAllMembers(TypeElement t) {
        List<Element> result=new ArrayList<>();
        Set<Element> visited=new HashSet<>();
        collect(t,t,result,visited);
        return Collections.unmodifiableList(result);
    }
    boolean accessible(Element e,TypeElement from) {
        Set<Modifier> flags=e.getModifiers();
        if (flags.contains(Modifier.PRIVATE)) return false;
        return flags.contains(Modifier.PUBLIC) || flags.contains(Modifier.PROTECTED)
            || getPackageOf(e)==getPackageOf(from);
    }
    void collect(TypeElement root,TypeElement t,List<Element> result,Set<Element> visited) {
        if (!visited.add(t)) return;
        for (Element e : t.getEnclosedElements()) {
            if (t!=root) {
                if (e.getKind()==ElementKind.CONSTRUCTOR || !accessible(e,root)) continue;
                if (e.getKind()==ElementKind.METHOD) {
                    if (t.getKind().isInterface() && e.getModifiers().contains(Modifier.STATIC)) continue;
                    boolean overridden=false;
                    for (Element prior : result) {
                        if (prior.getKind()==ElementKind.METHOD && overrides((ExecutableElement)prior,(ExecutableElement)e,root)) {
                            overridden=true;
                            break;
                        }
                    }
                    if (overridden) continue;
                }
            }
            result.add(e);
        }
        for (TypeMirror m : directSupertypes(t.asType())) {
            Element e=asElement(m);
            if (e instanceof TypeElement) collect(root,(TypeElement)e,result,visited);
        }
    }
    public List<? extends AnnotationMirror> getAllAnnotationMirrors(Element e) {
        List<AnnotationMirror> all=new ArrayList<>(e.getAnnotationMirrors());
        if (!(e instanceof TypeElement)) return Collections.unmodifiableList(all);
        Set<Element> seen=new HashSet<>();
        Set<String> names=new HashSet<>();
        for (AnnotationMirror a : all) names.add(a.getAnnotationType().toString());
        while (e instanceof TypeElement && seen.add(e)) {
            e=asElement(((TypeElement)e).getSuperclass());
            if (e==null) break;
            for (AnnotationMirror a : e.getAnnotationMirrors()) {
                String n=a.getAnnotationType().toString();
                if (inherited.contains(a.getAnnotationType().asElement()) && names.add(n)) all.add(0,a);
            }
        }
        return Collections.unmodifiableList(all);
    }
    public boolean hides(Element a,Element b) {
        if (a==b || !a.getSimpleName().equals(b.getSimpleName()) || a.getKind()!=b.getKind()) return false;
        Element x=a.getEnclosingElement(), y=b.getEnclosingElement();
        if (x==y || !(x instanceof Decl) || !(y instanceof Decl) || !accessible(b,(Decl)x)) return false;
        if (!isSubtype(x.asType(),erasure(y.asType()))) return false;
        if (a.getKind()==ElementKind.METHOD)
            return a.getModifiers().contains(Modifier.STATIC) && b.getModifiers().contains(Modifier.STATIC)
                && isSubsignature((ExecutableType)a.asType(),(ExecutableType)b.asType());
        return a instanceof Decl || a.getKind()==ElementKind.FIELD;
    }
    public boolean overrides(ExecutableElement a,ExecutableElement b,TypeElement t) {
        if (a==b || a.getKind()!=ElementKind.METHOD || b.getKind()!=ElementKind.METHOD
                || !a.getSimpleName().equals(b.getSimpleName()) || a.getEnclosingElement()==b.getEnclosingElement()
                || a.getModifiers().contains(Modifier.STATIC) || b.getModifiers().contains(Modifier.STATIC)
                || a.getModifiers().contains(Modifier.PRIVATE) || !accessible(b,t)) return false;
        DeclaredType site=(DeclaredType)t.asType();
        if (!isSubtype(site,erasure(a.getEnclosingElement().asType()))
                || !isSubtype(site,erasure(b.getEnclosingElement().asType()))) return false;
        if (!isSubtype(a.getEnclosingElement().asType(),erasure(b.getEnclosingElement().asType()))
                && !b.getEnclosingElement().getKind().isInterface()) return false;
        return isSubsignature((ExecutableType)asMemberOf(site,a),(ExecutableType)asMemberOf(site,b));
    }
    static String hex(int n,int digits) {
        String s=Integer.toHexString(n);
        return "0000".substring(s.length(),digits)+s;
    }
    static String quotedConstant(String text,char quote) {
        StringBuilder result=new StringBuilder().append(quote);
        for (int i=0;i<text.length();i++) {
            char c=text.charAt(i);
            int index="\b\t\n\f\r\"'\\".indexOf(c);
            if (index==5 || index==6) {
                if (c==quote) result.append('\\');
                result.append(c);
            } else if (index>=0) result.append('\\').append("btnfr\"'\\".charAt(index));
            else if (c<' ' || c>'~') result.append("\\u").append(hex(c,4));
            else result.append(c);
        }
        return result.append(quote).toString();
    }
    public String getConstantExpression(Object value) {
        if (value instanceof String) return quotedConstant((String)value,'"');
        if (value instanceof Character) return quotedConstant(value.toString(),'\'');
        if (value instanceof Byte) return "(byte)0x"+hex(((Byte)value).intValue() & 255,2);
        if (value instanceof Short) return "(short)"+value;
        if (value instanceof Integer || value instanceof Boolean) return value.toString();
        if (value instanceof Long) return value+"L";
        if (value instanceof Float || value instanceof Double) {
            String suffix=value instanceof Float ? "f" : "";
            double n=((Number)value).doubleValue();
            if (Double.isNaN(n)) return "0.0"+suffix+"/0.0"+suffix;
            if (Double.isInfinite(n)) return (n<0 ? "-" : "")+"1.0"+suffix+"/0.0"+suffix;
            return value.toString()+suffix;
        }
        throw new IllegalArgumentException();
    }
    static String typeParameters(Node n, boolean bounds) {
        if (n.params.isEmpty()) return "";
        StringBuilder text=new StringBuilder("<");
        for (TypeParameterElement p : n.params) {
            if (text.length()>1) text.append(bounds ? ", " : ",");
            text.append(p.getSimpleName());
            if (!bounds) continue;
            String prefix=" extends ";
            for (TypeMirror bound : p.getBounds()) {
                if (bound.toString().equals("java.lang.Object")) continue;
                text.append(prefix).append(bound);
                prefix=" & ";
            }
        }
        return text.append('>').toString();
    }
    static String parameters(Method m,String indent) {
        boolean names=indent!=null;
        StringBuilder text=new StringBuilder("(");
        for (int i=0;i<m.arguments.size();i++) {
            if (i>0) text.append(names ? ",\n"+indent+"  " : ",");
            VariableElement p=m.arguments.get(i);
            TypeMirror t=p.asType();
            if (m.varargs && i+1==m.arguments.size() && t instanceof ArrayType)
                text.append(((ArrayType)t).getComponentType()).append("...");
            else text.append(t);
            if (names) text.append(' ').append(p.getSimpleName());
        }
        return text.append(')').toString();
    }
    private static void printList(Writer w,String separator,List<?> items) throws IOException {
        if (items==null) return;
        for (Object item : items) {
            w.write(separator+item);
            separator=", ";
        }
    }
    private void printModule(Writer w,Mod mod) throws IOException {
        if (mod.open) w.write("open ");
        w.write("module "+mod.name+" {\n");
        for (Directive d : mod.getDirectives()) {
            w.write("  "+d.getKind().name().toLowerCase(Locale.ROOT)+" ");
            if (d instanceof Mod.Requires) {
                Mod.Requires r=(Mod.Requires)d;
                if (r.phase) w.write("static ");
                if (r.transitive) w.write("transitive ");
                w.write(r.dependency.name);
            } else if (d instanceof Mod.Exports) {
                Mod.Exports e=(Mod.Exports)d;
                w.write(e.pkg.name);
                printList(w," to ",e.targets);
            } else if (d instanceof Mod.Opens) {
                Mod.Opens o=(Mod.Opens)d;
                w.write(o.pkg.name);
                printList(w," to ",o.targets);
            } else if (d instanceof Mod.Uses) w.write(((Mod.Uses)d).service.toString());
            else if (d instanceof Mod.Provides) {
                Mod.Provides p=(Mod.Provides)d;
                w.write(p.service.toString());
                printList(w," with ",p.impl);
            }
            w.write(";\n");
        }
        w.write("}\n");
    }
    private void printDeclaration(Writer w,Node n,String indent) throws IOException {
        if (n instanceof Decl && n.owner instanceof Pkg && !n.owner.name.isEmpty())
            w.write("package "+n.owner.name+";\n\n");
        if (n instanceof Method) w.write("\n");
        if (n.doc!=null) {
            w.write(indent+"/**\n");
            for (String line : n.doc.split("\n")) w.write(indent+" *"+line+"\n");
            w.write(indent+" */\n");
        }
        if (n instanceof Mod) { printModule(w,(Mod)n); return; }
        for (AnnotationMirror a : n.annotations) w.write(indent+a+"\n");
        w.write(indent);
        for (Modifier m : Modifier.values()) {
            if (!n.flags.contains(m)) continue;
            if (m==Modifier.ABSTRACT && (n.kind.isInterface() || n.owner.kind.isInterface())) continue;
            if (m==Modifier.PUBLIC && n.owner.kind.isInterface()) continue;
            if (m==Modifier.SEALED && n.kind==ElementKind.ENUM) continue;
            if (m==Modifier.FINAL && (n.kind==ElementKind.ENUM || n.kind==ElementKind.RECORD)) continue;
            w.write(m.toString()+" ");
        }
        if (n instanceof Decl) {
            Decl t=(Decl)n;
            String keyword=t.kind==ElementKind.ANNOTATION_TYPE ? "@interface" : t.kind.name().toLowerCase(Locale.ROOT);
            w.write(keyword+" "+t.getSimpleName()+typeParameters(t,true));
            if (t.kind==ElementKind.RECORD) {
                w.write("(");
                String separator="";
                for (RecordComponentElement c : t.components) {
                    w.write(separator+c.asType()+" "+c.getSimpleName());
                    separator=", ";
                }
                w.write(")");
            }
            if (t.kind==ElementKind.CLASS && !t.signature.isEmpty() && !t.signature.equals("java.lang.Object"))
                w.write(" extends "+t.getSuperclass());
            if (!t.interfaces.isEmpty() && t.kind!=ElementKind.ANNOTATION_TYPE)
                w.write((t.kind.isInterface() ? " extends " : " implements ")+join(t.interfaces));
            w.write(" {\n");
            if (t.kind==ElementKind.ENUM) {
                String separator="\n";
                for (Element e : t.members) if (e.getKind()==ElementKind.ENUM_CONSTANT) {
                    w.write(separator+indent+"  "+e.getSimpleName());
                    separator=",\n";
                }
                w.write(";\n\n");
            }
            for (Element child : t.members) {
                if (child.getKind()==ElementKind.ENUM_CONSTANT || child.getKind()==ElementKind.RECORD_COMPONENT) continue;
                if (t.kind==ElementKind.RECORD && child.getKind()==ElementKind.CONSTRUCTOR && ((Node)child).mandated) continue;
                printDeclaration(w,(Node)child,indent+"  ");
            }
            w.write(indent+"}\n");
            return;
        }
        if (n instanceof Method) {
            Method m=(Method)n;
            if (!m.params.isEmpty()) w.write(typeParameters(m,true)+" ");
            if (m.kind==ElementKind.CONSTRUCTOR) w.write(m.owner.getSimpleName().toString());
            else w.write(m.getReturnType()+" "+m.name);
            if (m.compact) w.write(" {} /* compact constructor */ ");
            else w.write(parameters(m,indent));
            if (!m.thrown.isEmpty()) w.write(" throws "+join(m.thrown));
            if (m.defaultValue!=null) w.write(" default "+m.defaultValue);
        } else if (n instanceof Var) {
            w.write(n.asType()+" "+n.name);
            Object value=((Var)n).getConstantValue();
            if (value!=null) w.write(" = "+getConstantExpression(value));
        } else if (n instanceof Pkg) w.write("package "+n.name);
        else w.write(n.toString());
        w.write(";\n");
    }
    public void printElements(Writer w,Element... elements) {
        try { for (Element e : elements) printDeclaration(w,(Node)e,""); }
        catch (IOException ex) { throw new UncheckedIOException(ex); }
    }
    public Name getName(CharSequence n) { return new Text(n.toString()); }
    public boolean isFunctionalInterface(TypeElement t) {
        if (t.getKind()!=ElementKind.INTERFACE || t.getModifiers().contains(Modifier.SEALED)) return false;
        DeclaredType site=(DeclaredType)t.asType();
        List<ExecutableType> methods=new ArrayList<>();
        String name=null;
        for (Element e : getAllMembers(t)) {
            if (e.getKind()!=ElementKind.METHOD || !e.getModifiers().contains(Modifier.ABSTRACT)) continue;
            ExecutableType method=(ExecutableType)asMemberOf(site,e);
            String label=e.getSimpleName().toString();
            String signature=label+"("+join(method.getParameterTypes())+")";
            if (signature.equals("equals(java.lang.Object)") || signature.equals("hashCode()") || signature.equals("toString()")) continue;
            if (name!=null && !name.equals(label)) return false;
            name=label;
            methods.add(method);
        }
        // Several inherited declarations may describe one function. One
        // signature must implement every declaration in the parameterized site.
        for (ExecutableType candidate : methods) {
            boolean implementsAll=true;
            for (ExecutableType other : methods) {
                if (candidate==other) continue;
                TypeMirror x=candidate.getReturnType(), y=other.getReturnType();
                if (!isSubsignature(candidate,other)
                    || !(sameInMethod(candidate,x,other,y) || (reference(x) && reference(y) && isAssignable(x,y)))) {
                    implementsAll=false;
                    break;
                }
            }
            if (implementsAll) return true;
        }
        return false;
    }

    TypeMirror mirror(String name) { return mirror(name,null); }
    TypeMirror mirror(String name,Node scope) {
        if (name.startsWith("@{") || name.startsWith("^{")) {
            int end=name.indexOf('}');
            String list=decode(name.substring(2,end).replace("%2C",",").replace("%3C","<")
                .replace("%3E",">").replace("%7D","}"));
            if (name.startsWith("^{")) {
                Ref outer=(Ref)mirror(list,scope);
                Ref member=(Ref)mirror(name.substring(end+1),scope);
                if (member.decl.flags.contains(Modifier.STATIC)) return member;
                return new Ref(member.decl,member.args,outer);
            }
            // javac diagnoses an annotation before descending into the
            // annotated type. Construct the mirror first but reserve its
            // position ahead of diagnostics from the nested type.
            int position=deferred.size();
            Mirror t=(Mirror)mirror(name.substring(end+1),scope);
            for (String a : list.split(";")) {
                int before=deferred.size();
                t.annotations.add(annotation(scope,t,a.split("[|]"),position));
                if (deferred.size()>before) position++;
            }
            return t;
        }
        if (name.startsWith("[") && name.endsWith("]")) return new Array(mirror(name.substring(1,name.length()-1),scope));
        for (Node n=scope; n!=null; n=n.owner)
            for (TypeParameterElement p : n.params)
                if (p.getSimpleName().contentEquals(name)) return p.asType();
        if (name.isEmpty()) return getNoType(TypeKind.NONE);
        if (name.equals("void")) return getNoType(TypeKind.VOID);
        if (name.endsWith("[]")) return new Array(mirror(name.substring(0,name.length()-2),scope));
        if (name.equals("?")) return new Wild(null,null);
        if (name.startsWith("? extends ")) return new Wild(mirror(name.substring(10),scope),null);
        if (name.startsWith("? super ")) return new Wild(null,mirror(name.substring(8),scope));
        if (name.indexOf('.')<0) {
            for (TypeKind k : TypeKind.values())
                if (k.isPrimitive() && k.name().equalsIgnoreCase(name)) return getPrimitiveType(k);
        }
        List<TypeMirror> args=new ArrayList<>();
        int a=name.indexOf('<');
        if (a>=0) {
            int start=a+1, depth=0;
            for (int i=start; i<name.length(); i++) {
                char c=name.charAt(i);
                if ((c==',' || c=='>') && depth==0) {
                    args.add(mirror(name.substring(start,i),scope));
                    start=i+1;
                    if (c=='>' && i+1<name.length() && name.charAt(i+1)=='.') {
                        Ref outer=(Ref)mirror(name.substring(0,i+1),scope);
                        String tail=name.substring(i+2);
                        int next=tail.indexOf('<');
                        String simple=next<0 ? tail : tail.substring(0,next);
                        Ref member=(Ref)mirror(outer.decl.name+"."+tail,scope);
                        return withOuter(member,outer,outer.decl.name+"."+simple);
                    }
                }
                if (c=='<') depth++;
                if (c=='>') depth--;
            }
            name=name.substring(0,a);
        }
        Mod site=context(scope);
        boolean simple=name.startsWith("~");
        if (simple) name=name.substring(1);
        if (scope!=null && !owners.containsKey(name)) {
            String written=simple ? name.substring(name.lastIndexOf('.')+1) : name;
            Decl missing=new Decl(this,pkg(site,prefix(name)),ElementKind.CLASS,written,"java.lang.Object");
            return new Missing(missing,args);
        }
        return new Ref(external(site,name,ElementKind.CLASS),args);
    }

    Ref withOuter(Ref member,Ref outer,String name) {
        if (member.decl.flags.contains(Modifier.STATIC)) return member;
        if (member.outer!=null && !member.decl.name.equals(name))
            return new Ref(member.decl,member.args,withOuter(member.outer,outer,name));
        return new Ref(member.decl,member.args,outer);
    }

    public Element asElement(TypeMirror t) {
        if (t instanceof DeclaredType) return ((DeclaredType)t).asElement();
        if (t instanceof TypeVariable) return ((TypeVariable)t).asElement();
        return null;
    }
    static boolean named(TypeMirror type,String name) {
        return type instanceof Ref && ((Ref)type).decl.name.equals(name) && ((Ref)type).args.isEmpty();
    }
    public boolean isSameType(TypeMirror a,TypeMirror b) {
        if (a.getKind()!=b.getKind() || a instanceof Wild) return false;
        if (a.getKind().isPrimitive()) return true;
        if (a instanceof ExecutableType) {
            ExecutableType x=(ExecutableType)a,y=(ExecutableType)b;
            return sameSignature(x,y) && sameInMethod(x,x.getReturnType(),y,y.getReturnType());
        }
        if (a instanceof Generic) return asElement(a)==asElement(b) && ((Generic)a).bounds==((Generic)b).bounds;
        if (a instanceof Array) return isSameType(((Array)a).component,((Array)b).component);
        if (a instanceof Ref) {
            Ref x=(Ref)a,y=(Ref)b;
            if (x.decl!=y.decl || x.args.size()!=y.args.size()) return false;
            if (x.outer==null ? y.outer!=null : y.outer==null || !isSameType(x.outer,y.outer)) return false;
            for (int i=0;i<x.args.size();i++) {
                TypeMirror p=x.args.get(i),q=y.args.get(i);
                if (p instanceof Wild && q instanceof Wild) {
                    Wild u=(Wild)p,v=(Wild)q;
                    if ((u.upper==null ? v.upper==null : v.upper!=null && isSameType(u.upper,v.upper))
                        && (u.lower==null ? v.lower==null : v.lower!=null && isSameType(u.lower,v.lower))) continue;
                }
                if (!isSameType(p,q)) return false;
            }
            return true;
        }
        return a.toString().equals(b.toString());
    }
    public boolean isSubtype(TypeMirror a,TypeMirror b) {
        if (isSameType(a,b)) return true;
        if (a.getKind()==TypeKind.NULL) return b instanceof DeclaredType || b instanceof ArrayType || b instanceof Generic;
        if (b instanceof Intersection) {
            for (TypeMirror bound : ((Intersection)b).bounds) if (!isSubtype(a,bound)) return false;
            return true;
        }
        if (a instanceof Intersection) {
            for (TypeMirror bound : ((Intersection)a).bounds) if (isSubtype(bound,b)) return true;
            return false;
        }
        if (a instanceof Array && (named(b,"java.lang.Cloneable") || named(b,"java.io.Serializable"))) return true;
        if (a.getKind().isPrimitive()) {
            if (!b.getKind().isPrimitive()) return false;
            String widening="byte short int long float double";
            String from=((Primitive)a).name;
            if (from.equals("char")) from="short";
            int i=widening.indexOf(from);
            return i>=0 && i<widening.indexOf(((Primitive)b).name);
        }
        if (a instanceof ArrayType && b instanceof ArrayType) {
            TypeMirror x=((ArrayType)a).getComponentType(), y=((ArrayType)b).getComponentType();
            return !x.getKind().isPrimitive() && isSubtype(x,y);
        }
        if (a instanceof TypeVariable) return isSubtype(((TypeVariable)a).getUpperBound(),b);
        if (named(b,"java.lang.Object") && (a instanceof ArrayType || a instanceof DeclaredType)) return true;
        if (!(a instanceof Ref) || !(b instanceof Ref)) return false;
        List<TypeMirror> pending=new ArrayList<>();
        Set<String> seen=new HashSet<>();
        pending.add(a);
        for (int i=0; i<pending.size(); i++) {
            TypeMirror t=pending.get(i);
            if (isSameType(t,b)) return true;
            if (t instanceof Ref && ((Ref)t).decl==((Ref)b).decl) {
                List<TypeMirror> actual=((Ref)t).args, expected=((Ref)b).args;
                Ref owner=((Ref)b).outer;
                if (owner!=null && (((Ref)t).outer==null || !isSubtype(((Ref)t).outer,owner))) continue;
                if (expected.isEmpty()) return true;
                boolean ok=actual.size()==expected.size();
                for (int j=0;ok && j<actual.size();j++) ok=contains(expected.get(j),actual.get(j));
                if (ok) return true;
            }
            if (seen.add(t.toString())) pending.addAll(directSupertypes(t));
        }
        return false;
    }
    public boolean isAssignable(TypeMirror a,TypeMirror b) {
        if (isSubtype(a,b)) return true;
        if (a instanceof Ref && b instanceof Ref && !((Ref)b).args.isEmpty()) {
            List<TypeMirror> pending=new ArrayList<>();
            Set<Element> seen=new HashSet<>();
            pending.add(a);
            for (int i=0;i<pending.size();i++) {
                Ref site=(Ref)pending.get(i);
                if (!seen.add(site.decl)) continue;
                if (site.decl==((Ref)b).decl && site.args.isEmpty()) return true;
                pending.addAll(directSupertypes(site));
            }
        }
        if (a instanceof PrimitiveType && b instanceof DeclaredType)
            return isSubtype(boxedClass((PrimitiveType)a).asType(),b);
        // Assignment may unbox through a type-variable bound even though
        // Types.unboxedType itself only accepts the wrapper declaration.
        if (b instanceof PrimitiveType && a instanceof TypeVariable) a=erasure(a);
        if (b instanceof PrimitiveType && a instanceof DeclaredType) {
            try { return isSubtype(unboxedType(a),b); } catch (IllegalArgumentException e) { return false; }
        }
        return false;
    }
    public boolean contains(TypeMirror a,TypeMirror b) {
        if (!(a instanceof Wild)) return isSameType(a,b);
        Wild w=(Wild)a;
        if (w.upper==null && w.lower==null) return true;
        if (b instanceof Wild) {
            Wild other=(Wild)b;
            if (w.lower!=null) return other.lower!=null && isSubtype(w.lower,other.lower);
            return isSubtype(other.upper==null ? mirror("java.lang.Object") : other.upper,w.upper);
        }
        return w.lower!=null ? isSubtype(w.lower,b) : isSubtype(b,w.upper);
    }
    // Compare method variables by their positions, including occurrences
    // inside bounds and parameterized parameter types. Variables declared
    // outside the two methods keep their declaration identities.
    static int variableIndex(ExecutableType method,TypeVariable v) {
        List<? extends TypeVariable> vars=method.getTypeVariables();
        for (int i=0;i<vars.size();i++)
            if (vars.get(i).asElement()==v.asElement()) return i;
        return -1;
    }
    boolean sameInMethod(ExecutableType a,TypeMirror x,ExecutableType b,TypeMirror y) {
        if (x==null || y==null) return x==y;
        if (x.getKind()!=y.getKind()) return false;
        if (x instanceof TypeVariable) {
            int left=variableIndex(a,(TypeVariable)x);
            int right=variableIndex(b,(TypeVariable)y);
            return left<0 && right<0 ? asElement(x)==asElement(y) : left==right;
        }
        if (x instanceof Array)
            return sameInMethod(a,((Array)x).component,b,((Array)y).component);
        if (x instanceof Ref) {
            Ref r=(Ref)x,s=(Ref)y;
            return r.decl==s.decl && sameInMethod(a,r.outer,b,s.outer) && sameList(a,r.args,b,s.args);
        }
        if (x instanceof Wild) {
            Wild r=(Wild)x,s=(Wild)y;
            return sameInMethod(a,r.upper,b,s.upper) && sameInMethod(a,r.lower,b,s.lower);
        }
        if (x instanceof Intersection)
            return sameList(a,((Intersection)x).bounds,b,((Intersection)y).bounds);
        return isSameType(x,y);
    }
    boolean sameList(ExecutableType a,List<? extends TypeMirror> x,ExecutableType b,List<? extends TypeMirror> y) {
        if (x.size()!=y.size()) return false;
        for (int i=0;i<x.size();i++)
            if (!sameInMethod(a,x.get(i),b,y.get(i))) return false;
        return true;
    }
    boolean sameSignature(ExecutableType a,ExecutableType b) {
        List<? extends TypeVariable> x=a.getTypeVariables(), y=b.getTypeVariables();
        if (x.size()!=y.size()) return false;
        for (int i=0;i<x.size();i++)
            if (!sameInMethod(a,x.get(i).getUpperBound(),b,y.get(i).getUpperBound())) return false;
        return sameList(a,a.getParameterTypes(),b,b.getParameterTypes());
    }
    public boolean isSubsignature(ExecutableType a,ExecutableType b) {
        return sameSignature(a,b) || sameSignature(a,(ExecutableType)erasure(b));
    }
    public List<? extends TypeMirror> directSupertypes(TypeMirror t) {
        List<TypeMirror> result=new ArrayList<>();
        if (t instanceof DeclaredType) {
            TypeElement d=(TypeElement)asElement(t);
            TypeMirror parent=d.getSuperclass();
            Ref ref=(Ref)t;
            if (parent.getKind()!=TypeKind.NONE) result.add(adapt(parent,ref));
            else if (d.getKind().isInterface()) result.add(mirror("java.lang.Object"));
            for (TypeMirror iface : d.getInterfaces()) result.add(adapt(iface,ref));
        } else if (t instanceof TypeVariable) {
            TypeMirror bound=((TypeVariable)t).getUpperBound();
            if (bound instanceof IntersectionType) result.addAll(((IntersectionType)bound).getBounds());
            else result.add(bound);
        } else if (t instanceof IntersectionType) result.addAll(((IntersectionType)t).getBounds());
        else if (t instanceof ArrayType) {
            TypeMirror component=((ArrayType)t).getComponentType();
            if (component.getKind().isPrimitive() || named(component,"java.lang.Object")) {
                List<TypeMirror> bounds=new ArrayList<>();
                bounds.add(mirror("java.lang.Object"));
                bounds.add(mirror("java.io.Serializable"));
                bounds.add(mirror("java.lang.Cloneable"));
                result.add(new Intersection(bounds));
            } else {
                TypeMirror parent;
                if (component instanceof ArrayType) parent=directSupertypes(component).get(0);
                else if (component instanceof DeclaredType && asElement(component).getKind().isInterface())
                    parent=mirror("java.lang.Object");
                else {
                    List<? extends TypeMirror> parents=directSupertypes(component);
                    parent=parents.isEmpty() ? mirror("java.lang.Object") : parents.get(0);
                }
                result.add(new Array(parent));
            }
        }
        return result;
    }
    public TypeMirror erasure(TypeMirror t) {
        if (t instanceof Primitive) return new Primitive(t.getKind());
        if (t instanceof Function) return transform(t,null);
        if (t instanceof Intersection) return erasure(((Intersection)t).bounds.get(0));
        if (t instanceof Ref) {
            Ref r=(Ref)t;
            return new Ref(r.decl,Collections.emptyList(),r.outer==null ? null : (Ref)erasure(r.outer));
        }
        if (t instanceof ArrayType) return new Array(erasure(((ArrayType)t).getComponentType()));
        if (t instanceof TypeVariable) return erasure(((TypeVariable)t).getUpperBound());
        return t;
    }
    static String wrapper(TypeKind k) {
        if (k==TypeKind.INT) return "java.lang.Integer";
        if (k==TypeKind.CHAR) return "java.lang.Character";
        return "java.lang."+k.name().substring(0,1)+k.name().substring(1).toLowerCase(Locale.ROOT);
    }
    public TypeElement boxedClass(PrimitiveType t) { return external(wrapper(t.getKind()),ElementKind.CLASS); }
    public PrimitiveType unboxedType(TypeMirror t) {
        for (TypeKind k : TypeKind.values())
            if (k.isPrimitive() && named(t,wrapper(k))) return new Primitive(k);
        throw new IllegalArgumentException(t.toString());
    }
    int nextCapture;
    public TypeMirror capture(TypeMirror t) {
        if (!(t instanceof Ref)) return t;
        Ref ref=(Ref)t;
        List<TypeMirror> args=new ArrayList<>(ref.args);
        Ref captured=new Ref(ref.decl,args,ref.outer);
        for (int i=0;i<args.size();i++) {
            TypeMirror arg=args.get(i);
            if (!(arg instanceof Wild)) continue;
            Param p=new Param(ref.decl,"capture#"+(++nextCapture)+" of "+arg);
            p.bounds.add(mirror("java.lang.Object"));
            args.set(i,p.asType());
        }
        for (int i=0;i<args.size();i++) {
            if (!(ref.args.get(i) instanceof Wild)) continue;
            Wild w=(Wild)ref.args.get(i);
            Param p=((Generic)args.get(i)).param;
            if (w.lower!=null) p.lower=w.lower;
            if (i<ref.decl.params.size()) {
                p.bounds.clear();
                for (TypeMirror bound : ref.decl.params.get(i).getBounds()) p.bounds.add(transform(bound,captured));
            }
            if (w.upper!=null) {
                // Keep the most specific bounds of glb(wildcard, formal).
                // A remaining class bound must precede any interfaces.
                boolean implied=false;
                for (TypeMirror bound : p.bounds) {
                    if (isSubtype(bound,w.upper)) { implied=true; break; }
                }
                if (!implied) {
                    for (int j=p.bounds.size()-1;j>=0;j--)
                        if (isSubtype(w.upper,p.bounds.get(j))) p.bounds.remove(j);
                    Element e=asElement(w.upper);
                    if (e!=null && e.getKind().isInterface()) p.bounds.add(w.upper);
                    else p.bounds.add(0,w.upper);
                }
            }
        }
        return new Ref(ref.decl,args,ref.outer);
    }
    public PrimitiveType getPrimitiveType(TypeKind k) {
        if (!k.isPrimitive()) throw new IllegalArgumentException();
        return new Primitive(k);
    }
    public NullType getNullType() { return new Null(); }
    public NoType getNoType(TypeKind k) {
        if (k==TypeKind.NONE) return new None(k,"none");
        if (k==TypeKind.VOID) return new None(k,"void");
        throw new IllegalArgumentException();
    }
    static boolean reference(TypeMirror t) {
        return t instanceof DeclaredType || t instanceof ArrayType || t instanceof TypeVariable;
    }
    public ArrayType getArrayType(TypeMirror t) {
        if (!t.getKind().isPrimitive() && !reference(t)) throw new IllegalArgumentException(t.toString());
        return new Array(t);
    }
    public WildcardType getWildcardType(TypeMirror a,TypeMirror b) {
        if ((a!=null && b!=null) || (a!=null && !reference(a)) || (b!=null && !reference(b)))
            throw new IllegalArgumentException();
        return new Wild(a,b);
    }
    static List<TypeMirror> typeArguments(TypeElement t,TypeMirror[] args) {
        if (args.length!=t.getTypeParameters().size())
            throw new IllegalArgumentException(t.toString());
        List<TypeMirror> result=new ArrayList<>();
        for (TypeMirror arg : args) {
            if (!reference(arg) && !(arg instanceof WildcardType)) throw new IllegalArgumentException(arg.toString());
            result.add(arg);
        }
        return result;
    }
    // An intermediate member without parameters can still carry arguments
    // from an enclosing type, as in Outer<Integer>.Plain.Deep<String>.
    static boolean parameterized(Ref ref) {
        for (Ref site=ref;site!=null;site=site.outer)
            if (!site.args.isEmpty()) return true;
        return false;
    }
    public DeclaredType getDeclaredType(TypeElement t, TypeMirror... args) {
        Ref declaration=(Ref)t.asType();
        if (args.length==0) return (DeclaredType)erasure(declaration);
        if (parameterized(declaration.outer)) throw new IllegalArgumentException(t.toString());
        return new Ref((Decl)t,typeArguments(t,args),declaration.outer);
    }
    public DeclaredType getDeclaredType(DeclaredType owner,TypeElement t,TypeMirror... args) {
        if (owner==null) return getDeclaredType(t,args);
        if (t.getEnclosingElement()!=owner.asElement()) throw new IllegalArgumentException(t.toString());
        if (!parameterized((Ref)owner)) return getDeclaredType(t,args);
        return new Ref((Decl)t,typeArguments(t,args),(Ref)owner);
    }
    TypeMirror adapt(TypeMirror t,Ref ref) {
        for (Ref site=ref;site!=null;site=site.outer)
            if (site.args.isEmpty() && !site.decl.params.isEmpty()) return erasure(t);
        return transform(t,ref);
    }
    List<TypeMirror> transformList(List<TypeMirror> types,Ref ref,Map<Param,Generic> vars) {
        List<TypeMirror> result=new ArrayList<>();
        for (TypeMirror t : types) result.add(transform(t,ref,vars));
        return result;
    }
    // If an owner argument changes a method bound, allocate all method
    // variables first. Their bounds may refer to each other or themselves.
    Function transformMethod(Function f,Ref ref) {
        Map<Param,Generic> vars=new LinkedHashMap<>();
        if (ref!=null) {
            for (TypeVariable v : f.vars) {
                Generic g=(Generic)v;
                List<TypeMirror> bounds=transformList(g.bounds,ref,vars);
                if (sameList(f,g.bounds,f,bounds)) continue;
                for (TypeVariable variable : f.vars) {
                    Param p=((Generic)variable).param;
                    vars.put(p,new Generic(p,new ArrayList<>()));
                }
                for (TypeVariable variable : f.vars) {
                    Generic old=(Generic)variable;
                    vars.get(old.param).bounds.addAll(transformList(old.bounds,ref,vars));
                }
                break;
            }
        }
        Function result=new Function(f.method,transformList(f.args,ref,vars),transform(f.result,ref,vars),
            transformList(f.thrown,ref,vars),ref==null);
        if (!vars.isEmpty()) {
            result.vars.clear();
            result.vars.addAll(vars.values());
        }
        // javac keeps the explicit receiver only when no replacement
        // executable signature was necessary.
        if (vars.isEmpty() && f.vars.size()==result.vars.size()
            && sameList(f,f.args,result,result.args)
            && sameInMethod(f,f.result,result,result.result)
            && sameList(f,f.thrown,result,result.thrown)) return f;
        return result;
    }
    TypeMirror transform(TypeMirror t,Ref ref) {
        if (t instanceof Function) return transformMethod((Function)t,ref);
        return transform(t,ref,null);
    }
    TypeMirror transform(TypeMirror t,Ref ref,Map<Param,Generic> vars) {
        if (ref==null) return erasure(t);
        if (t instanceof Generic) {
            Param p=((Generic)t).param;
            if (vars!=null && vars.containsKey(p)) return vars.get(p);
            for (Ref site=ref;site!=null;site=site.outer) {
                int i=site.decl.params.indexOf(p);
                if (i>=0 && i<site.args.size()) return site.args.get(i);
            }
        }
        // Preserve annotations on the surrounding type, but use the
        // actual argument's own annotations for a substituted variable.
        Mirror result;
        if (t instanceof Array) result=new Array(transform(((Array)t).component,ref,vars));
        else if (t instanceof Ref) {
            Ref r=(Ref)t;
            Ref outer=r.outer==null ? null : (Ref)transform(r.outer,ref,vars);
            List<TypeMirror> args=transformList(r.args,ref,vars);
            result=r instanceof Missing ? new Missing(r.decl,args) : new Ref(r.decl,args,outer);
        } else if (t instanceof Wild) {
            Wild w=(Wild)t;
            result=new Wild(w.upper==null ? null : transform(w.upper,ref,vars),w.lower==null ? null : transform(w.lower,ref,vars));
        } else return t;
        result.annotations.addAll(((Mirror)t).annotations);
        return result;
    }
    public TypeMirror asMemberOf(DeclaredType type,Element member) {
        List<TypeMirror> todo=new ArrayList<>();
        Set<Element> seen=new HashSet<>();
        todo.add(type);
        for (int i=0;i<todo.size();i++) {
            Ref ref=(Ref)todo.get(i);
            if (!seen.add(ref.decl)) continue;
            if (member.getEnclosingElement()==ref.decl) {
                if (member.getModifiers().contains(Modifier.STATIC)) return member.asType();
                return adapt(member.asType(),ref);
            }
            todo.addAll(directSupertypes(ref));
        }
        throw new IllegalArgumentException(member.toString());
    }
}
