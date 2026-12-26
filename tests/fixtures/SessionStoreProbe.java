package probe;

import jakarta.enterprise.context.Dependent;
import jakarta.enterprise.inject.Produces;
import jakarta.inject.Named;
import jakarta.nosql.Template;
import jakarta.nosql.QueryMapper;
import java.time.Duration;
import jakarta.servlet.annotation.WebServlet;
import jakarta.servlet.http.*;
import java.io.*;
import java.util.Optional;

// Test-only provider persists one row between server processes. No container API.
@jakarta.annotation.security.DeclareRoles("reader")
@WebServlet("/")
public class SessionStoreProbe extends HttpServlet {
    private static boolean rejectNext;
    private static int attempts;
    @Dependent
    public static class Provider {
        @Produces @Named("fixture") Template store() { return new Store(); }
    }

    public static class Store implements Template {
        public <T> T update(T row) { return insert(row); }
        public <T> T insert(T entity, Duration ttl) { throw new UnsupportedOperationException(); }
        public <T> Iterable<T> insert(Iterable<T> entities) { throw new UnsupportedOperationException(); }
        public <T> Iterable<T> insert(Iterable<T> entities, Duration ttl) { throw new UnsupportedOperationException(); }
        public <T> Iterable<T> update(Iterable<T> entities) { throw new UnsupportedOperationException(); }
        public <T> QueryMapper.MapperFrom select(Class<T> type) { throw new UnsupportedOperationException(); }
        public <T> QueryMapper.MapperDeleteFrom delete(Class<T> type) { throw new UnsupportedOperationException(); }
        private final SessionBackend backend = new SessionBackend();
        public <T> T insert(T row) {
            attempts++;
            if (rejectNext) {
                rejectNext = false;
                throw new IllegalStateException("fixture write rejected");
            }
            Class<?> type = row.getClass();
            ByteArrayOutputStream buffer = new ByteArrayOutputStream();
            try (DataOutputStream out = new DataOutputStream(buffer)) {
                String key = (String)type.getField("key").get(row);
                out.writeUTF(key);
                out.writeUTF((String)type.getField("attributes").get(row));
                out.writeLong(type.getField("created").getLong(row));
                out.writeLong(type.getField("accessed").getLong(row));
                out.writeLong(type.getField("saved").getLong(row));
                int interval = type.getField("interval").getInt(row);
                out.writeInt(interval);
                out.flush();
                backend.save(key, buffer.toByteArray(), interval);
                return row;
            } catch (Exception e) { throw new IllegalStateException(e); }
        }
        public <T,K> Optional<T> find(Class<T> type, K key) {
            byte[] data = backend.load((String)key);
            if (data == null) return Optional.empty();
            try (DataInputStream in = new DataInputStream(new ByteArrayInputStream(data))) {
                String id = in.readUTF();
                if (!id.equals(key)) return Optional.empty();
                T row = type.getConstructor().newInstance();
                type.getField("key").set(row, id);
                type.getField("attributes").set(row, in.readUTF());
                type.getField("created").setLong(row, in.readLong());
                type.getField("accessed").setLong(row, in.readLong());
                type.getField("saved").setLong(row, in.readLong());
                type.getField("interval").setInt(row, in.readInt());
                return Optional.of(row);
            } catch (Exception e) { throw new IllegalStateException(e); }
        }
        public <T,K> void delete(Class<T> type, K key) {
            backend.remove((String)key);
        }
    }

    protected void doGet(HttpServletRequest req, HttpServletResponse res) throws IOException, jakarta.servlet.ServletException {
        String path = req.getRequestURI();
        HttpSession s = req.getSession("/set".equals(path) || "/scalars".equals(path));
        if (s == null) { res.getWriter().print("missing"); return; }
        if ("/sync".equals(path)) {
            int before = attempts;
            s.setAttribute("n", 43);
            if (attempts != ++before) throw new AssertionError("set");
            s.removeAttribute("n");
            if (attempts != ++before) throw new AssertionError("remove");
            s.setAttribute("n", 42);
            if (attempts != ++before) throw new AssertionError("restore");
            s.setMaxInactiveInterval(1800);
            if (attempts != ++before) throw new AssertionError("timeout");
            rejectNext = true;
            try {
                s.setAttribute("n", 99);
                throw new AssertionError("write failure missing");
            } catch (IllegalStateException expected) {
                if (req.getSession(false) != null) throw new AssertionError("stale cache");
            }
            res.getWriter().print("rejected");
            return;
        }
        if ("/login".equals(path) || "/identity".equals(path)) {
            if ("/login".equals(path)) req.login("session-user", "fixture");
            res.getWriter().print(req.getRemoteUser() + "/" + (req.getUserPrincipal() != null)
                + "/" + req.isUserInRole("reader") + "/" + s.getAttribute("n"));
            return;
        }
        if ("/scalars".equals(path) || "/check-scalars".equals(path)) {
            Object[] values = {"", "a:b;\0\n\uD83C\uDF0D", Long.MIN_VALUE, Integer.MAX_VALUE,
                    Short.MIN_VALUE, Byte.MAX_VALUE, '\u3042', Boolean.FALSE,
                    Float.NEGATIVE_INFINITY, -0.0d, Double.NaN, 0.125f};
            for (int i = 0; i < values.length; i++) {
                String key = "x:\uD83C\uDF0D;" + i;
                if ("/scalars".equals(path)) s.setAttribute(key, values[i]);
                else if (!values[i].equals(s.getAttribute(key)))
                    throw new AssertionError("attribute type or value " + i);
            }
            res.getWriter().print("scalars");
            return;
        }
        if ("/set".equals(path)) {
            s.setAttribute("n", 42);
            s.setAttribute("s", "x:y");
            s.setAttribute("ignored", new Object());
        }
        if ("/short".equals(path)) s.setMaxInactiveInterval(1);
        if ("/rotate".equals(path)) req.changeSessionId();
        if ("/delete".equals(path)) { s.invalidate(); res.getWriter().print("deleted"); return; }
        res.getWriter().print(s.isNew() + "/" + s.getAttribute("n") + "/" + s.getAttribute("s")
            + "/" + (s.getAttribute("ignored") == null));
    }
}
