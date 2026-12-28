package unjw.management;

import java.rmi.dgc.VMID;
import java.rmi.server.ObjID;
import java.util.HashMap;
import java.util.Iterator;
import java.util.Map;

/** JRMP references to exported RMIConnections. All times use System.nanoTime(). */
final class ConnectionLeases {
    static final long MILLIS = 600_000L;
    private static final long DURATION = MILLIS * 1_000_000L;

    private static final class Reference {
        long sequence;
        long deadline;
        boolean live;
    }

    private static final class Connection {
        final String name;
        final long registrationDeadline;
        final Map<VMID, Reference> references = new HashMap<>();
        boolean registered;

        Connection(String name, long now) {
            this.name = name;
            registrationDeadline = now + DURATION;
        }

        boolean expired(long now) {
            boolean live = false;
            Iterator<Reference> it = references.values().iterator();
            while (it.hasNext()) {
                Reference ref = it.next();
                if (now - ref.deadline >= 0) it.remove();
                else if (ref.live) live = true;
            }
            return registered ? !live : now - registrationDeadline >= 0;
        }
    }

    private final Map<ObjID, Connection> connections = new HashMap<>();
    private long serial;

    synchronized ObjID open(long now) {
        ObjID id = new ObjID();
        connections.put(id, new Connection("rmi:  " + ++serial, now));
        return id;
    }

    synchronized String lookup(ObjID id, long now) {
        Connection c = connections.get(id);
        if (c == null) return null;
        if (!c.expired(now)) return c.name;
        connections.remove(id);
        return null;
    }

    synchronized void close(ObjID id) { connections.remove(id); }
    synchronized void clear() { connections.clear(); }

    synchronized boolean sweep(long now) {
        Iterator<Connection> it = connections.values().iterator();
        while (it.hasNext()) if (it.next().expired(now)) it.remove();
        return !connections.isEmpty();
    }

    synchronized void dirty(ObjID[] ids, long sequence, VMID owner, long now) {
        sweep(now);
        // A renewal may have an empty ID list. It covers all references of this VM.
        for (Connection c : connections.values()) {
            Reference ref = c.references.get(owner);
            if (ref != null) ref.deadline = now + DURATION;
        }
        for (ObjID id : ids) {
            Connection c = connections.get(id);
            if (c == null) continue;
            Reference ref = c.references.get(owner);
            if (ref != null && sequence <= ref.sequence) continue;
            if (ref == null) {
                ref = new Reference();
                c.references.put(owner, ref);
            }
            ref.sequence = sequence;
            ref.deadline = now + DURATION;
            ref.live = true;
            c.registered = true;
        }
    }

    synchronized void clean(ObjID[] ids, long sequence, VMID owner, boolean strong, long now) {
        for (ObjID id : ids) {
            Connection c = connections.get(id);
            if (c == null) continue;
            Reference ref = c.references.get(owner);
            if (ref != null && sequence < ref.sequence) continue;
            if (strong) {
                // Keep the sequence barrier against a delayed dirty call.
                if (ref == null) {
                    ref = new Reference();
                    c.references.put(owner, ref);
                }
                ref.live = false;
                ref.sequence = sequence;
                ref.deadline = now + DURATION;
            } else if (ref != null && ref.live) {
                c.references.remove(owner);
            }
            if (c.expired(now)) connections.remove(id);
        }
    }
}
