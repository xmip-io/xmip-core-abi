# The Xmip module ABI

**Status:** Accepted.
**ABI version:** 1
**Header:** [`include/xmip_module.h`](../include/xmip_module.h)
**Decided by:** ADR-0012 (the module boundary), ADR-0011 (naming), ADR-0010 (capability boundaries)

ADR-0012 decided the shape of the boundary and deliberately left the content
open. This document is that content: the rules a module must obey, and the
function tables it must fill. The header is normative. Where this document and
the header disagree, the header wins and this document is a bug.

Scope is the universal boundary plus the four traits in creation wave one —
transport, message, path and contract — and the tables of two kinds of
compiled unit, a Work Process unit's and a Promote unit's (section 10). The
remaining thirteen traits are not
specified here. ADR-0012's reasoning still holds: a trait table designed
without an implementation in front of it is a guess, and guesses become
`v1` and then become permanent.

---

## 1. What a module is

A module is a shared library — `.so`, `.dll` or `.dylib` — that exports exactly
one symbol and answers through function tables.

It is not a Rust crate. Nothing in the boundary is Rust, and nothing in the
boundary may become Rust. A module written in C, Zig, Go or Rust is the same
module to the host, and the host cannot tell which it loaded. That is the
point. Xmip is written in Rust; Xmip's boundary is not.

A module is the unit of loading and runtime upgrade. A repository is the unit
of source, build and release. One repository may ship several modules.

---

## 2. Versioning

Three versions travel in the descriptor, and they answer three different
questions.

| field | question | who compares it |
| --- | --- | --- |
| `abi_version` | do we speak the same protocol at all | the loader, first |
| `trait_major` / `trait_minor` | is this table the shape I expect | the core module owning the trait |
| `module_major/minor/patch` | which build of this module is it | operators and audit, never the loader |

**ABI version** is the whole boundary — the primitives, the descriptor, the
handshake, the vtable header. It changes only when one of those changes, which
should be close to never. A mismatch is a refusal to load. The entrypoint name
carries it (`xmip_create_module_v1`) so two ABI generations can coexist in one
process during a migration.

**Trait version** is per trait, and each trait moves on its own clock. The
transport trait gaining a function does not renumber the path trait. Rules:

- Same `trait_major` is compatible when the module's `trait_minor` is less
  than or equal to the host's: a module never asks for more than the host
  offers, and a host refuses a module newer in `trait_minor` than itself
  (ADR-0012, *Compatibility*; the owner, 2026-09-26, settling the two
  readings this section and ADR-0012 once gave).
- A minor bump may only append. Fields are added at the end of the table, never
  inserted, never reordered, never repurposed.
- A major bump may do anything. It is a different trait for compatibility
  purposes and the host will not load it against the old one.
- A module built against a lower `trait_minor` than the host's is loadable. The
  host must not call past the end of what the module declared. This is the only
  case where the host reads `trait_minor` to decide behavior rather than to
  accept or reject.

**Module version** carries no compatibility meaning to the host at all. It
exists so an operator can say which build is running and so audit can record it.

---

## 3. Loading

1. The host resolves `xmip_create_module_v1` in the library. Absent: reject.
2. The host calls it with a `XmipHost` that outlives the module.
3. The module checks `host->abi_version`. If it cannot support it, it returns
   `XMIP_E_UNSUPPORTED` and leaves `*out` untouched. It must fail here, not
   later.
4. The module fills `*out` and returns `XMIP_OK`.
5. The host checks the descriptor by ADR-0012's compatibility rule:
   `abi_version` is its own; `provider` and `module` are named, and
   `standard` too unless the provider is `core`; `module` names the trait
   of the core module loading it; `trait_major` equals that module's and
   `trait_minor` is no greater (`abi::accepts`). Then the table's own
   header: its `trait_major` and `trait_minor` equal the descriptor's. Any
   mismatch is a rejection and the host calls `destroy`, having called
   nothing on the table.
6. `configure` with the artifact's TOML fragment. Once.
7. `start`. Trait calls are legal only between `start` and `stop`.
8. `stop`, then `destroy`. `start` may follow `stop` again. A module asked to
   `start` is stopped before `destroy` whatever `start` answered; one that
   refused `configure` is destroyed without a `start`.

Steps 6 to 8 hold for every trait, a Work Process or Promote unit's included:
the host takes a module started, once, however many callers share it, and
stops it when the last lets it go.

The descriptor's three name parts are the same three parts as the repository
name under ADR-0011. `xmip-saxon-transform-xslt` reports `provider="saxon"`,
`module="transform"`, `standard="xslt"`. A module whose descriptor disagrees
with its own repository name is malformed (section 11, rule 2). The name is
not decoration; it is how the host knows what it is holding.

`vtable` is selected by `descriptor.module`, not cast on faith. A module that
says `module="path"` and hands back a transport table has lied about a value
the host read first, and the host will have already rejected it.

---

### Finding the library

Naming is a platform convention, not a Xmip decision, and the **host** applies it — a module
author never writes these names:

| platform | file |
| --- | --- |
| Linux | `libxmip_core_transport_http.so` |
| macOS | `libxmip_core_transport_http.dylib` |
| Windows | `xmip_core_transport_http.dll` |

The repository name with hyphens replaced by underscores, the platform prefix where the
platform has one, the platform suffix always. `XMIP_MODULE_PREFIX` and
`XMIP_MODULE_SUFFIX` in the header resolve to the right pair at compile time.

**The host loads by absolute path**: a `[[modules]]` entry's `library_path`, read against
the folder the node's configuration is in. It does not search. `LD_LIBRARY_PATH`, `DYLD_LIBRARY_PATH` and the Windows DLL search order are all
ways for something other than the intended file to be loaded, and a platform that runs other
people's modules cannot afford that. On Windows this means `LoadLibraryExW` with
`LOAD_WITH_ALTERED_SEARCH_PATH` and a full path, never `LoadLibraryA` with a bare name.

**Load privately.** `dlopen` with `RTLD_LOCAL`, never `RTLD_GLOBAL`. Two modules may
legitimately contain the same symbol — two XSLT engines both statically linking a
compression library, say — and a global namespace makes the second one silently bind to the
first one's copy. Symbol collisions between independently published modules are expected,
not a fault.

### Exporting the entrypoint

The symbol needs C linkage and external visibility. Windows exports nothing unless asked;
ELF and Mach-O export everything unless the build hides it. A module should build with
`-fvisibility=hidden` and use the macro to put one symbol back:

```c
XMIP_EXPORT XmipStatus
xmip_create_module_v1(const XmipHost *host, XmipModule *out);
```

A Rust module writes `#[no_mangle] pub extern "C"` and needs no macro.

### Unloading

`destroy` first, then unload. Never the reverse, and never while anything is in flight.

Unloading a library frees its code. Any pointer still held into it — a vtable, a
`XmipBuffer.release` function, a `last_error` string, a thread the module started — becomes
a jump into unmapped memory. The crash appears far from the cause and blames the host.

So before `dlclose` or `FreeLibrary`:

1. every module instance from this library has had `destroy` called,
2. every `XmipBuffer` it produced has been released,
3. no borrowed `XmipStr` from it is still held,
4. any thread it started has been joined — `stop` must not return until they have.

When a host cannot prove all four, **not unloading is the correct answer**. Leaking a
mapping is survivable; unloading a live one is not. Runtime upgrade of a sub-module depends
on getting this right, which is why it is stated here rather than left to the loader.

## 4. Ownership

There is one rule and it has no exceptions:

> **Whoever allocates, releases. No allocator is shared across the boundary.**

The host and the module may be built by different compilers, against different
runtimes, with different allocators. `free()` on a pointer the other side
allocated is undefined behavior, and it is the single most likely way to
crash a production node at three in the morning.

Consequences:

- Anything passed **in** is borrowed for the duration of that call only. A
  module that needs to keep it copies it. `XmipSlice` and `XmipStr` are always
  borrowed and never freed by the receiver.
- Anything handed **out** that owns memory is a `XmipBuffer`, which carries
  its own `release` and its own `owner`. The receiver calls
  `XMIP_BUFFER_RELEASE`. Nothing else.
- Anything handed out that is *borrowed* says so and states its lifetime:
  `last_error` and `XmipDiagnostic`, valid only until the next call on the
  same instance; a message tree's names and values, valid while its root is
  alive; what a Work Process unit's `declared` lends, valid until `destroy`;
  and what a promotion sink is handed, valid for that call. A caller that
  needs one longer copies it.
- Opaque handles — `XmipValue`, the `void*` from `compile`, `load` and `open` — are
  released by the module that produced them, through that module's `release`.
  They are meaningless to anyone else and must not outlive their producer's
  `stop`.

Where a result set has an unknown size, the caller supplies the buffer and the
module reports the true count. `evaluate` works this way. The module never
allocates on the caller's behalf and the caller re-calls with a larger buffer
if it was short. This costs a second call in the rare case and removes an
ownership question in every case.

---

## 5. Threading

A module instance is **not** required to be thread-safe. The host serializes
calls on one instance unless the trait says otherwise. In ABI version 1 two
traits do, for one call each, since their modules keep nothing between
calls: a Work Process unit's `advance` and a promotion step's `promote`
(section 10), each callable from any thread between `start` and `stop`, many
at once.

Concurrency is achieved by creating more instances, not by locking one. Each
instance is created by its own call to the entrypoint and has its own `state`.

Two exceptions:

- `XmipDeliverySink.deliver` is called *by* the module, on whatever thread the
  module chooses, and possibly on several at once. The host's sink is
  thread-safe. This is the only inbound concurrency in the boundary.
- `XmipHost.cancelled` and `XmipHost.log` are callable from any thread at any
  time between `create` and `destroy`.

`destroy` must not be called while any call on that instance is in flight.

---

## 6. Unwinding

**No exception, panic or unwind may cross the boundary.** Ever.

Unwinding across a foreign function interface (FFI) boundary is undefined behavior, not merely
discouraged, and it stays undefined even when both sides happen to be the same
language. A module that unwinds into the host has corrupted a process that
was carrying other people's messages.

Every function a module exports catches everything at its own edge and returns
`XMIP_E_PANIC`. In Rust that means `catch_unwind` at the outermost frame of
every entry; in C++ a `catch (...)`. The same applies in reverse: the host
catches at the edge of every function it puts in `XmipHost` and `XmipWriter`.
Xmip's own Rust does it once: `guarded` in the Rust binding (`xmip-core-abi`,
`unwind`) is that frame, and every export and callback Xmip's Rust hands
across the boundary, a module's and the runtime's library's alike, runs its
body through it.

`XMIP_E_PANIC` is terminal. The instance that produced it is unusable — its
invariants are unknown by definition. The host destroys it, records the event
and does not retry against it.

---

## 7. Errors

`XmipStatus` is a negative integer or `XMIP_OK`. The header groups the codes by
who is at fault, because that determines who gets paged:

- **Caller error** (`-1` to `-9`) — the call was wrong. Repeating it unchanged
  fails again.
- **Data** (`-10` to `-19`) — the input is at fault. Neither the caller nor the
  environment. This is the group that goes to the party who sent the message,
  not to the operator.
- **Environment** (`-20` to `-29`) — something outside the process.
- **Control** (`-30` to `-39`) — not failures.
- **Terminal** (`-40` to `-49`) — the instance is unusable.

The split between `XMIP_E_MALFORMED` and `XMIP_E_CONTRACT` is load-bearing.
Malformed means it is not the standard it claims to be — invalid XML, a broken
X12 envelope. Contract means it parses perfectly and violates the rules —
a missing required element, a value out of range. The first is a sender bug in
their serializer; the second is a sender bug in their data. Different people
fix them.

**Retryability is a property of the code**, expressed once in
`XMIP_IS_RETRYABLE` and not re-decided per call site. `xmip-core-resilience`
reads it and does not need to know which module it is retrying. Only
`TIMEOUT`, `UNAVAILABLE`, `CAPACITY` and `AGAIN` are retryable. Notably
`XMIP_E_IO` is not: an I/O error is as likely to be a full disk as a blip, and
a module that knows its I/O error is transient returns `UNAVAILABLE` and says
so.

Detail beyond the code comes from `last_error`, which is borrowed and valid
until the next call. It is for humans. Nothing in Xmip may parse it.

Where an operator needs structure — contract validation above all — a trait
returns `XmipDiagnostic` instead: a code, a severity, a message, a path
expression saying *where*, and a byte offset. An error refuses the stream; a
warning and information are said and let it through. A validator that reports only "invalid" against a
40 MB EDI file has told the operator nothing.

---

## 8. Streams

A Xmip stream may be larger than memory. It never crosses the boundary as a
buffer; it crosses as `XmipReader` or `XmipWriter` — a context pointer and one
or two functions.

This is what makes a transfer-depth journey possible. A module that only moves
bytes never materializes them, and a 4 GB file costs the same memory as a 4 KB
one.

- `read` returns bytes written, `0` at end of stream, or a negative status. **A
  short read is not end of stream.** A caller that treats it as one will
  truncate large messages under load and nowhere else, which is the worst
  possible failure schedule.
- `write` returns bytes accepted or a negative status. A partial write is
  legal; the caller re-offers the remainder.
- `finish` is called exactly once, **including on the failure path**, with the
  outcome so far. A sink must be able to distinguish a stream that completed
  from one that was abandoned — an archive module that cannot tell will commit
  half a message.

---

## 9. Cancellation

Cooperative. `XmipHost.cancelled` returns non-zero and the module unwinds its
own work and returns `XMIP_E_CANCELLED`. There is no forced termination,
because there is no safe way to force-terminate code holding a socket and a
half-written file.

A module doing long work polls it. In a read loop, per iteration is right.
`cancelled` is cheap by contract.

---

## 10. The wave-one traits

### Transport

Direction-neutral, per ADR-0010. One module may declare `XMIP_DIR_RECEIVE`,
`XMIP_DIR_SEND` or both, and the artifact decides which is used. HTTP is the
same protocol whether Xmip is listening or calling, and the previous split into
`xmip-receive-*` and `xmip-send-*` duplicated 44 repositories to say so twice.

Receiving is push: the host installs a `XmipDeliverySink` before `start` and
the module calls `deliver` when a stream arrives, on its own thread. Sending is
pull: the host calls `send`. A module that declares both implements both; a
module that declares one returns `XMIP_E_UNSUPPORTED` from the other.

`deliver` carries a `reply` writer, which is NULL when the transport has no
reply channel. A transport that *has* one supplies it even when the artifact
turns out not to use it — whether a reply is possible is a fact about SFTP
versus HTTP, not a fact about the artifact.

### Message

A content handler. It parses a representation into a tree and writes a tree
back out. It does not address into the tree and it does not judge it.

`probe` exists for content negotiation: given the head of a stream, how
confident is this module that the stream is its representation, 0 to 100. It
must not block and must not allocate — the host may call twenty of them to
decide one message.

The tree interface is four functions and no iterator, because an iterator is
state and state across an FFI boundary is a lifetime question. `child_at` by
index is duller and answers no questions.

### Path

A path module never parses. It receives the *message module's* vtable and a
root, and walks whatever representation that table exposes.

This is the whole reason Contract, Message and Path are three traits and not
one. `xmip-core-path-xpath` over a JSON message is not a special case to be
written; it is what falls out when the path module addresses an abstract tree.
The same holds for JSONPath over XML, and for `xmip-core-path-dot` over
anything at all.

`evaluate` fills up to `cap` results and reports the true count in `out_len`.
A predicate may match more than one node, so the path trait is a node-set
trait, and a single-node result is a set of one.

### Contract

A contract judges a stream against a standard. `descriptor` is whatever
identifies the contract in that standard's own terms — a schema document, a
profile URL, a resource name — and only the module interprets it. Xmip does not
model schemas; it models the act of validating against one.

`implies` is the contract-implication idea from the manifest, made concrete.
It answers what the contract already determines, so an artifact does not
restate it. A FHIR contract implies its message representation. An EDI X12
contract implies its delimiters. `XMIP_E_NOT_FOUND` where the standard implies
nothing about the key. This is what keeps artifact configuration short and what
stops an operator setting a delimiter that the standard already fixed.

### Work process

Header section 13 (ADR-0066, amendment 2026-10-22). A Work Process unit is a
flow advanced one turn at a time: the descriptor's module is `work-process` and
its standard the unit's name. `declared` lends what the unit declares — its
name, the Correlations it follows, the names it reads of a Message — in
`xmip-core-process`'s declared form, until `destroy`. `advance` takes one turn,
the Instance, the event and the time in `xmip-core-process`'s turn form, and
writes into the host's buffer the Instance as the turn left it and the acts the
host carries out, or why it refused; where the buffer is too small it writes
nothing, sets `out_len` to the bytes needed and answers `XMIP_E_CAPACITY`. The
host keeps the Instance in the Ledger and hands it in whole every turn: the
module keeps nothing between turns, so between `start` and `stop` (section 3)
any thread may call `advance` at any time, many at once. A unit compiled from
a design carries its program and runs `xmip-core-process`'s engine over it; a
unit written by hand runs its own.

### Promote

Header section 14 (ADR-0066, amendment 2026-10-22; ADR-0075). A Promote unit
reads values out of a Message's content into its context, at receive alone; as
a Work Process unit's, the descriptor's module is `promote` and its standard
the unit's name, and a library holds one unit. `open` is called once for each
step entry that calls the unit, never per Message, with the stage word and the
entry's settings, read through the unit's declaration in its manifest with
every default filled in, as one JSON object, the transfer form of its
`settings` table, and gives back the step, or refuses the settings with `XMIP_E_CONTRACT` and why
in `last_error`; `release` lets it go. `promote` reads the content through its
reader and hands each value found to the host's sink under the property it is
promoted into, with its kind and its bytes as the message trait writes a leaf;
a value not found is not handed on. A step keeps nothing between Messages, so
any thread may call `promote` on it at any time, many at once. A unit written
in .NET is published with NativeAOT over `Xmip.Module`, which exports this
table; the runtime's loader is `ffi/loaded_promotion.rs`.

### Design format

Header section 16 (ADR-0066). A format a Work Process is designed in: the
descriptor's module is `design-format` and its standard the word a design names
the format by, `bpmn`. `view` answers the design as a designer draws it and
`edit` the design's text with one edit made, a view and an edit JSON in the
format's own shape; `compile` answers, in `xmip-core-process`'s compiled form,
the program or every refusal by the element it names. Each writes into the
host's buffer, answers `XMIP_E_CAPACITY` with the bytes it needs where that is
too small, and `XMIP_E_CONTRACT` with why, in the buffer, where the design or
the edit does not read. The design's text is all a format is given. A Rust
format implements `process::DesignFormat`, and `process::export_design_format!`
exports this table; the runtime's loader is `ffi/loaded_design_format.rs`.

---

## 11. Conformance

A module conforms when:

1. It exports `xmip_create_module_v1` and nothing else that Xmip requires.
2. Its descriptor's three name parts match its repository name under ADR-0011.
3. No unwind escapes any exported function.
4. It frees nothing it did not allocate, and releases everything it did.
5. It holds no borrowed pointer past the call it arrived in.
6. It returns a retryable status only for a condition that is actually
   retryable.
7. It tolerates `stop` without `start`, `destroy` without `stop`, and
   `configure` with a TOML fragment containing keys it does not recognize.

Point 7 is not politeness. A host crashing during recovery calls these in
orders that a happy path never produces.

A conformance suite belongs in `xmip-core-module-conformance` and can drive
every one of these from outside the module. It does not exist yet. Rule 1
is driven today by the runtime's loader, exported as
`xmip_module_probe_v1` (section 15, the operator boundary's section 26).

---

## 12. Deliberately absent

- **An allocator in `XmipHost`.** Sharing one would let a module hand back
  memory the host frees, which reintroduces the problem section 4 removes.
- **A clock.** A module that needs time asks the operating system. A module
  that needs *journey* time is asking for something the journey model owns.
- **Async.** There is no future, no poll, no waker. Async models do not
  survive an FFI boundary intact, and any attempt to carry one across pins both
  sides to one language's runtime — which is precisely what this boundary
  exists to avoid. Concurrency is instances and threads.
- **Generics of any kind.** They do not exist in C and they cannot be faked
  without inventing a type system in the descriptor.
- **`dyn Trait`, `Box`, `String`, `Vec`, or any Rust type.** Per ADR-0012.
  These are not stable across compiler versions, let alone languages.
- **Thirteen of the seventeen traits.** By design.

## 13. Bindings

`xmip-core-abi` is Xmip's Rust binding of this header, and anyone may publish
another in whatever language they work in. That `abi` is a surface module any
provider may extend under its own name, and how that name is formed, are
ADR-0012 clause 11 and ADR-0011 in the estate's decision record; that a binding
is a convenience over this header and never normative is ADR-0012 clause 2.
This specification does not restate a decision.

---

## 14. The license of the boundary

`include/xmip_module.h`, this specification and everything else in
xmip-core-abi are Apache-2.0, where the rest of Xmip is AGPL-3.0-or-later:
what a module links or compiles into itself is permissive, so a module stays
its author's to license. The decision and its reasoning are ADR-0075 and the
amendments of 2026-11-24 to ADR-0012 clause 9, ADR-0023 and ADR-0061 decision
6 in the estate's decision record; this specification does not restate a
decision.

## 15. The operator boundary

This document specifies the boundary a Module plugs *into*. There is a second
boundary, for the surfaces that drive Xmip *from outside* — the `xmip`
executable, the PowerShell module, the GUI — and it is a separate header:
`include/xmip_operate.h`, decided by ADR-0027.

It shares sections 2, 3 and 5 of `xmip_module.h` — `XmipStr`, the status
codes, the reader and writer pair — by including that header, and defines
nothing above those that the module header defines. It versions apart:
`XMIP_OPERATE_VERSION` is not `XMIP_ABI_VERSION`, because a surface gains a
command far more often than a trait gains a method, and an optional symbol
added to a section leaves `XMIP_OPERATE_VERSION` as it is. A value changed in
place moves it: section 8's bands and columns, renumbered for the Reference
Environment's map on 2026-12-05, made it 2, so a surface built against 1 is
refused by a library of 2 at `xmip_operate_v1`, and the other way, rather
than drawing a band or a column as another (the estate code review,
2026-12-06). What came of an act gained `XMIP_ACTED_UNCERTAIN` on 2026-12-25,
an act that may have been done, and made it 3: a surface built against 2
would have said such an act was refused. Before the first release the change is made in place and
nothing keeps the old numbers.

Its shape is the opposite of this one's. A Module implements a table Xmip
calls; a surface calls functions Xmip implements. A data call reads a
snapshot the runtime published, and no call makes execution wait — the thing
that watches must not be able to stop the thing it watches (ADR-0027 clause
6). xmip-core-operate's library implements it over the runtime (ADR-0058,
amendment 2026-11-16).

Each section of the header says what its exports do, and the header is the
one home of that. What follows says where each section is mirrored. The Rust
mirror is in this crate, `.src/operate.rs` and `.src/operate/`, whose tests
read the header and check every constant. .NET declares every export in
`dotnet/Xmip.Abi` (`OperateAbi`), and xmip-core-operate's `Xmip.Operate`
calls it: `Operator` for the table and a node's start, each other section
the member of `RuntimeRules` named below.

| Section | What | Rust mirror | `RuntimeRules` |
| --- | --- | --- | --- |
| 1–5 | Version and entrypoint, scope, health, measurement, the operator table | `operate.rs` | `Operator` |
| 6 | Starting and validating a node | `operate.rs` | `Operator` |
| 7 | The rules a surface calls instead of keeping its own: health, roles, stages, scopes, a node's capability | `operate.rs`, `rule` | itself |
| 8 | A publication, read by the runtime | `operate/publication.rs` | `Publications` |
| 9 | A program's audit record, and the audit read with its chains and fragments | `operate/audit.rs` | `Audit` |
| 10 | `cluster.xmip` read, edited and sliced | `operate/design.rs` | `Design` |
| 11 | Events, subscribed and published, and the Event subscriptions an operator lists and acts on | `operate/event.rs` | `Events`, `EventSubscriptions` |
| 12 | The technologies a runtime carries, and what each declares | `operate/catalogue.rs` | `Catalogue` |
| 13 | A System Process, declared | `operate/process.rs` | `Processes` |
| 14 | A node's Subscriptions, seen | `operate/subscription.rs` | `Subscriptions` |
| 15 | A node's Dead Message Queue | `operate/dead_message.rs` | `DeadMessages` |
| 16 | The Messages that failed, listed | `operate/message.rs` | `Messages` |
| 17 | A node reached at its operate listener | `operate/remote.rs` | `Remotes` |
| 18 | The role a caller holds, and the one check every act passes | `operate/remote.rs` | `SecurityRoles` |
| 19 | A person's certificate, requested and signed | none | `Certificates` |
| 20 | A database's schema, its upgrade between two releases | none | `Databases` |
| 21 | A web host's secure surface, protected by Xmip itself | none | `Hosting` |
| 22 | A node's certificate, issued by the cluster's own authority | none | `Certificates` |
| 23 | The cluster's authority, and certificates across an air gap | none | `Certificates` |
| 24 | A secret a Location presents, set through a node | `operate/secret.rs` | `Remotes` |
| 25 | Every Report, listed; one opened | `operate/report.rs` | `Reports` |
| 26 | A module library, probed | `operate/module_probe.rs` | `Modules` |
| 27 | A configuration document, read, written and one key set | `operate/document.rs` | `Documents` |
| 28 | The surface: a publication's scope tree (28.1), a surface opened, read, followed and asked to act (28.2), and what every surface says (28.3) | `operate/scope_index.rs`, `surface.rs`, `words.rs` | `ScopeIndexes`, `Surfaces`, `Sentences` |
| 29 | A Work Process's Instances, listed | `operate/instance.rs` | `Instances` |
| 30 | Actions: what the type of an object does, each type's actions declared once, and the preview a confirmation asks (ADR-0052, amendment 2026-12-09) | `operate/action.rs` | `Actions` |

Section 26 is conformance rule 1 of section 11 driven from outside the
module: the runtime's one loader opens the library as a node opens one and
judges its descriptor by `abi::validate_module_abi`, for `xmip probe` and
`Get-XmipModuleDescriptor` alike (ADR-0012, amendment 2026-11-17).

Section 11's Events are bound for every language that subscribes in
process: C and C++ over the header, .NET in `Xmip.Operate`, Java and Python
(this repository's `README.md`). The bindings decide nothing: the matching,
the authorization of the subscriber and the audit are `xmip-core-event`'s,
forwarded by the runtime's library.

A node's membership of its cluster takes no section of its own (ADR-0056,
amendment 2026-11-13): it is a health record, `<node>/membership`, read as
every record is, through section 8 or a follow, and its words are the
runtime's (`runtime::membership`).
