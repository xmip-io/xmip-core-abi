// SPDX-License-Identifier: Apache-2.0
// Copyright the Xmip authors.

package se.xmip.event;

import static java.lang.foreign.ValueLayout.ADDRESS;
import static java.lang.foreign.ValueLayout.JAVA_INT;
import static java.lang.foreign.ValueLayout.JAVA_LONG;
import static java.nio.charset.StandardCharsets.UTF_8;

import java.lang.foreign.Arena;
import java.lang.foreign.FunctionDescriptor;
import java.lang.foreign.Linker;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.SymbolLookup;
import java.lang.invoke.MethodHandle;
import java.lang.invoke.MethodHandles;
import java.lang.invoke.MethodType;
import java.nio.file.Path;
import java.util.List;
import java.util.function.Consumer;
import java.util.function.Function;

/**
 * The runtime's library, loaded by path, and the symbols of xmip_operate.h
 * section 11 a subscriber calls, looked up once by the names the header gives
 * them. Thin: which Events a filter matches, whether a subscriber may see
 * them, the queue and the audit are the runtime's (ADR-0065). Outlives every
 * EventSubscription.
 *
 * <p>An expected outcome is an {@link Answer}; an exception is a defect or a
 * caller's mistake, never a refusal.
 */
public final class Library implements AutoCloseable {
    public static final String SUBSCRIBE_ENTRYPOINT = "xmip_event_subscribe_v1";
    public static final String NEXT_ENTRYPOINT = "xmip_event_next_v1";
    public static final String BATCH_FREE_ENTRYPOINT = "xmip_event_batch_free_v1";
    public static final String LISTEN_ENTRYPOINT = "xmip_event_listen_v1";
    public static final String UNSUBSCRIBE_ENTRYPOINT = "xmip_event_unsubscribe_v1";
    public static final String PUBLISH_ENTRYPOINT = "xmip_event_publish_v1";
    public static final String AUTHORIZE_ENTRYPOINT = "xmip_event_authorize_v1";
    public static final String BATCH_UNHEARD_ENTRYPOINT = "xmip_event_batch_unheard_v1";
    public static final String UNHEARD_ENTRYPOINT = "xmip_event_unheard_v1";

    /** {@code XMIP_OK}, xmip_module.h section 3. */
    static final int OK = 0;
    /** {@code XMIP_E_NOT_FOUND}: a library that does not load, or lacks a symbol. */
    static final int E_NOT_FOUND = -4;
    /** {@code XMIP_E_TIMEOUT}: nothing arrived while a drain waited. */
    static final int E_TIMEOUT = -21;

    private static final List<String> ENTRYPOINTS = List.of(SUBSCRIBE_ENTRYPOINT,
            NEXT_ENTRYPOINT, BATCH_FREE_ENTRYPOINT, LISTEN_ENTRYPOINT, UNSUBSCRIBE_ENTRYPOINT,
            PUBLISH_ENTRYPOINT, AUTHORIZE_ENTRYPOINT, BATCH_UNHEARD_ENTRYPOINT,
            UNHEARD_ENTRYPOINT);

    /** The room the sentence that refused a subscription is given. */
    private static final long SAID = 512;

    private static final FunctionDescriptor CALLBACK =
            FunctionDescriptor.ofVoid(ADDRESS, ADDRESS);
    private static final FunctionDescriptor DECIDE = FunctionDescriptor.of(JAVA_INT, ADDRESS,
            Layout.STR, Layout.STR, Layout.STR, Layout.STR, Layout.STR);

    /** The listening upcall's target, bound to each callback. */
    private static final MethodHandle CALLED = target("called", MethodType.methodType(
            void.class, Consumer.class, MemorySegment.class, MemorySegment.class));
    /** The policy's upcall target, bound to each policy. */
    private static final MethodHandle DECIDED = target("decided", MethodType.methodType(
            int.class, Function.class, MemorySegment.class, MemorySegment.class,
            MemorySegment.class, MemorySegment.class, MemorySegment.class,
            MemorySegment.class));

    private final Arena loaded;
    private final Linker linker = Linker.nativeLinker();
    private final MethodHandle subscribe;
    private final MethodHandle next;
    private final MethodHandle batchFree;
    private final MethodHandle listen;
    private final MethodHandle unsubscribe;
    private final MethodHandle publish;
    private final MethodHandle authorize;
    private final MethodHandle batchUnheard;
    private final MethodHandle unheard;

    private Library(Arena loaded, SymbolLookup lookup) {
        this.loaded = loaded;
        subscribe = bind(lookup, SUBSCRIBE_ENTRYPOINT, FunctionDescriptor.of(JAVA_INT,
                Layout.STR, Layout.STR, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS, JAVA_LONG,
                ADDRESS));
        next = bind(lookup, NEXT_ENTRYPOINT, FunctionDescriptor.of(JAVA_INT,
                ADDRESS, JAVA_INT, JAVA_LONG, ADDRESS, ADDRESS, ADDRESS, ADDRESS));
        batchFree = bind(lookup, BATCH_FREE_ENTRYPOINT, FunctionDescriptor.ofVoid(ADDRESS));
        listen = bind(lookup, LISTEN_ENTRYPOINT, FunctionDescriptor.of(JAVA_INT,
                Layout.STR, Layout.STR, ADDRESS, JAVA_LONG, ADDRESS, ADDRESS, ADDRESS,
                ADDRESS, JAVA_LONG, ADDRESS));
        unsubscribe = bind(lookup, UNSUBSCRIBE_ENTRYPOINT, FunctionDescriptor.ofVoid(ADDRESS));
        publish = bind(lookup, PUBLISH_ENTRYPOINT,
                FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));
        authorize = bind(lookup, AUTHORIZE_ENTRYPOINT,
                FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS));
        batchUnheard = bind(lookup, BATCH_UNHEARD_ENTRYPOINT,
                FunctionDescriptor.of(JAVA_INT, ADDRESS, ADDRESS, JAVA_LONG, ADDRESS));
        unheard = bind(lookup, UNHEARD_ENTRYPOINT,
                FunctionDescriptor.of(JAVA_INT, ADDRESS, JAVA_LONG, ADDRESS));
    }

    /**
     * Load the runtime's library at {@code path}: refused
     * {@code XMIP_E_NOT_FOUND} where it does not load or lacks a symbol.
     */
    public static Answer<Library> load(Path path) {
        Arena loaded = Arena.ofShared();
        SymbolLookup lookup;
        try {
            lookup = SymbolLookup.libraryLookup(path, loaded);
        } catch (IllegalArgumentException _) {
            // The JDK says a library that does not load by throwing; the
            // caller is told by a value.
            loaded.close();
            return new Answer.Refusal<>(E_NOT_FOUND, "cannot load " + path);
        }
        for (String name : ENTRYPOINTS) {
            if (lookup.find(name).isEmpty()) {
                loaded.close();
                return new Answer.Refusal<>(E_NOT_FOUND, "the library has no " + name);
            }
        }
        return new Answer.Given<>(new Library(loaded, lookup));
    }

    /** {@code name}'s downcall; load found every name before the library was made. */
    private MethodHandle bind(SymbolLookup lookup, String name, FunctionDescriptor shape) {
        return linker.downcallHandle(lookup.findOrThrow(name), shape);
    }

    /**
     * Subscribe to drain. {@code program} and {@code directory} say where the
     * subscription is audited (an empty directory: the capability decides).
     * No argument names the subscriber: it is the account this process runs
     * as, resolved through the Parties of the node serving in the process
     * (ADR-0019, amendment 2026-11-11). Refused {@code XMIP_E_AUTH}, with the
     * sentence that refused it, where no node serves or no Party holds the
     * account, or where the authorization gate refuses the Party.
     */
    public Answer<EventSubscription> subscribe(String program, String directory, Filter filter,
            long capacity) {
        return subscription(program, directory, filter, capacity, null);
    }

    /**
     * Subscribe to be called back with each Event, on a thread the runtime
     * starts for this subscription, one call at a time. An exception the
     * callback throws is dropped, since nothing may unwind into the runtime.
     */
    public Answer<EventSubscription> listen(String program, String directory, Filter filter,
            long capacity, Consumer<Event> callback) {
        return subscription(program, directory, filter, capacity, callback);
    }

    /** One attempt to subscribe, as the program's policy is asked of it. */
    public record Asked(String party, String mechanism, String value, String scope,
            String type) {
    }

    /**
     * Hand this process's hub {@code decide} as its policy of who may
     * subscribe: it answers {@code TRUE} (allow), {@code FALSE} (deny) or
     * {@code null} (no opinion), and nothing having an opinion is a refusal.
     * It replaces the policy handed before; {@code null} hands none. An
     * exception it throws is no opinion.
     */
    public void authorizeBy(Function<Asked, Boolean> decide) {
        // Never closed: the hub may still ask a policy it read before the
        // next was handed (open problem 66), so every upcall handed stays.
        Arena handed = decide == null ? null : Arena.ofShared();
        try {
            MemorySegment stub = decide == null ? MemorySegment.NULL
                    : linker.upcallStub(DECIDED.bindTo(decide), DECIDE, handed);
            int status = (int) authorize.invokeExact(stub, MemorySegment.NULL);
            if (status != OK) {
                throw unanswerable(status, AUTHORIZE_ENTRYPOINT);
            }
        } catch (Throwable failed) {
            release(handed);
            throw rethrown(failed);
        }
    }

    /** The policy's upcall: one attempt, read, decided. */
    @SuppressWarnings("unused")
    private static int decided(Function<Asked, Boolean> decide, MemorySegment context,
            MemorySegment party, MemorySegment mechanism, MemorySegment value,
            MemorySegment scope, MemorySegment type) {
        try {
            Boolean said = decide.apply(new Asked(Layout.text(party, 0),
                    Layout.text(mechanism, 0), Layout.text(value, 0), Layout.text(scope, 0),
                    Layout.text(type, 0)));
            return said == null ? 0 : said ? 1 : -1;
        } catch (Throwable _) {
            return 0;
        }
    }

    /**
     * The members of the cluster this process's hub does not hear now, as
     * the header writes them: {@code {"unheard":[{"by","node",
     * "since_unix_nanos","why","said"}]}}. What a listening subscription,
     * which is never drained, asks.
     */
    public String unheard() {
        return written((out, cap, len) -> (int) unheard.invokeExact(out, cap, len),
                UNHEARD_ENTRYPOINT);
    }

    /** Who was not heard when {@code batch} was drained, as the header writes it. */
    String batchUnheard(MemorySegment batch) {
        return written((out, cap, len) -> (int) batchUnheard.invokeExact(batch, out, cap, len),
                BATCH_UNHEARD_ENTRYPOINT);
    }

    /** A call that writes JSON into a buffer. */
    private interface Writer {
        int write(MemorySegment out, long cap, MemorySegment len) throws Throwable;
    }

    /** What {@code writer} wrote, asked again with room where it did not fit. */
    private static String written(Writer writer, String call) {
        long size = 4096;
        while (true) {
            try (Arena arena = Arena.ofConfined()) {
                MemorySegment out = arena.allocate(size, 1);
                MemorySegment len = arena.allocate(JAVA_LONG);
                int status = writer.write(out, size, len);
                if (status != OK) {
                    throw unanswerable(status, call);
                }
                long length = len.get(JAVA_LONG, 0);
                if (length <= size) {
                    return out.getString(0, UTF_8, length);
                }
                size = length;
            } catch (Throwable failed) {
                throw rethrown(failed);
            }
        }
    }

    /**
     * Hand {@code event} to every matching subscription: how many queues took
     * it, or the refusal of an Event that is not one ({@code XMIP_E_INVALID},
     * {@code XMIP_E_MALFORMED}).
     */
    public Answer<Long> publish(Event event) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment delivered = arena.allocate(JAVA_LONG);
            int status = (int) publish.invokeExact(Layout.event(arena, event), delivered);
            if (status != OK) {
                return new Answer.Refusal<>(status, "");
            }
            return new Answer.Given<>(delivered.get(JAVA_LONG, 0));
        } catch (Throwable failed) {
            throw rethrown(failed);
        }
    }

    /**
     * Release the library, which stays in the process (xmip_operate.h section 1).
     * Every EventSubscription must be closed first.
     */
    @Override
    public void close() {
        loaded.close();
    }

    private Answer<EventSubscription> subscription(String program, String directory,
            Filter filter, long capacity, Consumer<Event> callback) {
        Arena upcall = callback == null ? null : Arena.ofShared();
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(ADDRESS);
            MemorySegment said = arena.allocate(SAID, 1);
            MemorySegment saidLen = arena.allocate(JAVA_LONG);
            MemorySegment wire = Layout.filter(arena, filter);
            MemorySegment p = Layout.str(arena, program);
            MemorySegment d = Layout.str(arena, directory);
            int status;
            if (callback == null) {
                status = (int) subscribe.invokeExact(p, d, wire, capacity, out, said, SAID,
                        saidLen);
            } else {
                MemorySegment stub = linker.upcallStub(CALLED.bindTo(callback), CALLBACK, upcall);
                status = (int) listen.invokeExact(p, d, wire, capacity, stub,
                        MemorySegment.NULL, out, said, SAID, saidLen);
            }
            if (status != OK) {
                release(upcall);
                // said_len is the sentence's true length, whether or not it fit.
                long length = Math.min(saidLen.get(JAVA_LONG, 0), SAID);
                return new Answer.Refusal<>(status, said.getString(0, UTF_8, length));
            }
            return new Answer.Given<>(new EventSubscription(this, out.get(ADDRESS, 0), upcall));
        } catch (Throwable failed) {
            release(upcall);
            throw rethrown(failed);
        }
    }

    /** The listening upcall: one Event, copied out, handed to the callback. */
    @SuppressWarnings("unused")
    private static void called(Consumer<Event> callback, MemorySegment context,
            MemorySegment event) {
        try {
            callback.accept(Layout.event(event));
        } catch (Throwable _) {
            // Nothing may unwind into the runtime's thread: the JVM would end.
        }
    }

    int next(MemorySegment handle, int millis, long max, MemorySegment batch,
            MemorySegment events, MemorySegment len, MemorySegment refused) {
        try {
            return (int) next.invokeExact(handle, millis, max, batch, events, len, refused);
        } catch (Throwable failed) {
            throw rethrown(failed);
        }
    }

    void batchFree(MemorySegment batch) {
        try {
            batchFree.invokeExact(batch);
        } catch (Throwable failed) {
            throw rethrown(failed);
        }
    }

    void unsubscribe(MemorySegment handle) {
        try {
            unsubscribe.invokeExact(handle);
        } catch (Throwable failed) {
            throw rethrown(failed);
        }
    }

    /** A status the header does not give from {@code call}: a defect, never a refusal. */
    static IllegalStateException unanswerable(int status, String call) {
        return new IllegalStateException(
                "Xmip status " + status + " is not an answer " + call + " gives");
    }

    /** {@code failed} itself where it is unchecked; else in an IllegalStateException. */
    private static RuntimeException rethrown(Throwable failed) {
        return switch (failed) {
            case RuntimeException unchecked -> unchecked;
            case Error error -> throw error;
            default -> new IllegalStateException(failed);
        };
    }

    private static void release(Arena arena) {
        if (arena != null) {
            arena.close();
        }
    }

    /** One of this class's upcall targets, found once. */
    private static MethodHandle target(String name, MethodType type) {
        try {
            return MethodHandles.lookup().findStatic(Library.class, name, type);
        } catch (ReflectiveOperationException missing) {
            throw new IllegalStateException("Library has no upcall target " + name, missing);
        }
    }
}
