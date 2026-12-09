# Xmip Events from Java

`se.xmip.event` binds `include/xmip_operate.h` section 11 over the Java
foreign function and memory API (ADR-0065). It crosses the boundary and
nothing more: which Events a filter matches, whether a subscriber may see
them, the queue and the audit are the runtime's.

| Type | What it is |
| --- | --- |
| `Library` | Loads the runtime's library by path and looks up the entrypoints a subscriber calls once; `subscribe`, `listen`, `publish`; `authorizeBy` hands the hub the program's policy of who may subscribe — being in the process admits nobody (ADR-0065, amendment 2026-09-26) — and `unheard` is who in the cluster the process's hub does not hear now, as the header's JSON. |
| `EventSubscription` | `next(timeout, max)` drains; `close()` unsubscribes. |
| `Event`, `Filter`, `Delivery` | The header's `XmipEvent`, `XmipEventFilter` and one drain, copied into Java; a `Delivery` carries who was not heard when it was drained, as the header's JSON (amendment 2026-10-02). |
| `Action`, `Outcome` | `XmipAction` and `XmipOutcome` with the header's numbers. |
| `Answer` | What `load`, `subscribe`, `listen` and `publish` answer: `Answer.Given` with what the call gives, or `Answer.Refusal` with the status and, for a refused subscription, the sentence that refused it. An expected outcome is a value tested with a pattern, never an exception; a status the header does not give from a call is a defect and throws `IllegalStateException`. |

## Java 27

The foreign function and memory API is final since Java 22. The binding
compiles with `--release 27`, the current JDK the estate installs
(ADR-0021), and runs with `--enable-native-access=ALL-UNNAMED`, which grants
the restricted methods it exists to call; javac's `restricted` lint is off
for the same reason. It uses `Arena`, `Linker.nativeLinker`,
`SymbolLookup.libraryLookup(Path, Arena)` and `findOrThrow` (23),
`MemorySegment.reinterpret`, `elements`, `get` and `set` with a
`ValueLayout`, and Java 27's `MemorySegment.getString(offset, charset,
byteLength)` and `allocateFrom(string, charset, start, count)`, which read
and write an `XmipStr`'s bytes with no terminator. The binding supports
64-bit platforms, where `size_t` is a Java `long`.

## Use

```java
if (!(Library.load(Path.of("xmip_core_operate.dll")) instanceof Answer.Given(var loaded))) {
    return;
}
try (Library xmip = loaded) {
    Filter failures = new Filter(List.of(), List.of(Outcome.FAILURE), "xmip:///CL1", "");
    switch (xmip.subscribe("my-program", "/var/log/my-program", failures, 0)) {
        case Answer.Refusal(var status, var said) -> System.err.println(status + " " + said);
        case Answer.Given(var subscription) -> {
            try (subscription) {
                subscription.next(Duration.ofSeconds(1), 64)
                        .ifPresent(delivery -> delivery.events().forEach(System.out::println));
            }
        }
    }
}
```

No argument names the subscriber: it is the account this process runs as,
through the Parties of the node serving in the process (ADR-0019,
amendment 2026-11-11); where no node serves, or no Party holds the account,
`subscribe` and `listen` answer `Answer.Refusal` with `XMIP_E_AUTH` and the
sentence. Only code in a node's own process can subscribe, and no export
lets a node serve in a Java program's process yet, so the snippet above is
refused there today (open problem 66). `listen` takes a `Consumer<Event>`
instead, called through an upcall on a thread the runtime starts, one call
at a time. `next` blocks until an Event arrives or the timeout passes;
close a subscription only after its draining thread has returned. The
directory is where the subscription is audited; an empty one lets the
capability decide, which on Windows is the Event Log.

## Build and run the test

From the repository root, without a build tool (the test is a `main` that
exits non-zero on a failure):

```sh
javac --release 27 -d build/java $(find java -name '*.java')
java --enable-native-access=ALL-UNNAMED -cp build/java \
    se.xmip.event.EventBindingTest <runtime library> <audit directory> include
```

The test runs where no node serves: it proves subscribe and listen are
refused there with the sentence, and that publish, the policy and who is
unheard cross; it also holds `Action`, `Outcome` and the entrypoint names to
the header. Untested until a node serves in the test's process (open
problem 66): draining, the upcall `Library.called` and its latency. Or with
the other bindings:

```powershell
./verify-event-bindings.ps1 -Language Java -Library <runtime library>
```
