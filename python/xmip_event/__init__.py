# SPDX-License-Identifier: Apache-2.0
# Copyright the Xmip authors.

"""Xmip's Events, subscribed from Python over ctypes (xmip_operate.h section 11).

The runtime's library is loaded by path and its symbols looked up once by
the names the header gives them. Thin (ADR-0065): which Events a filter
matches, whether a subscriber may see them, the queue and the audit are the
runtime's. Events are copied out of the batch or callback they arrived in.

A subscriber is the account this process runs as, resolved through the
Parties of the node serving in the process, and no argument names it.
Being in the process admits it to nothing: the program hands the hub its
policy of who may subscribe (Library.authorize_by). Every drain says which
members of the cluster are not heard now (Delivery.unheard), so nothing
missing is silent.

An expected outcome (not found, refused, invalid input) is a Refusal the
caller tests, returned in place of what the call gives; an exception is only
a defect or a caller's mistake.
"""

import ctypes
import enum
import functools
import json
from collections.abc import Callable
from dataclasses import dataclass, field
from typing import Self

__all__ = [
    "Action", "Decide", "Delivery", "Event", "Filter", "Library", "Outcome", "Refusal",
    "Subscription", "Unheard", "ENTRYPOINTS",
]

#: The header's XMIP_EVENT_*_ENTRYPOINT names, by what follows XMIP_EVENT_.
ENTRYPOINTS = {
    "SUBSCRIBE": "xmip_event_subscribe_v1",
    "NEXT": "xmip_event_next_v1",
    "BATCH_FREE": "xmip_event_batch_free_v1",
    "LISTEN": "xmip_event_listen_v1",
    "UNSUBSCRIBE": "xmip_event_unsubscribe_v1",
    "PUBLISH": "xmip_event_publish_v1",
    "AUTHORIZE": "xmip_event_authorize_v1",
    "BATCH_UNHEARD": "xmip_event_batch_unheard_v1",
    "UNHEARD": "xmip_event_unheard_v1",
}

#: XMIP_OK, XMIP_E_NOT_FOUND, XMIP_E_TIMEOUT: xmip_module.h section 3.
OK = 0
E_NOT_FOUND = -4
E_TIMEOUT = -21

#: The room the sentence that refused a subscription is given.
_SAID = 512

#: The program's policy of who may subscribe: (party, mechanism, value, scope,
#: type) answered True (allow), False (deny) or None (no opinion).
type Decide = Callable[[str, str, str, str, str], bool | None]


class Action(enum.IntEnum):
    """XmipAction: the stage whose action completed."""

    RECEIVE = 0
    PROCESS = 1
    SEND = 2


class Outcome(enum.IntEnum):
    """XmipOutcome: how an action ended."""

    SUCCESS = 0
    FAILURE = 1
    REJECTION = 2
    WAITING = 3
    PAUSE = 4
    TIMEOUT = 5
    EXHAUSTED_RETRIES = 6
    DISMISSAL = 7


@dataclass(frozen=True, slots=True)
class Refusal:
    """The XmipStatus a call answered other than XMIP_OK, as xmip_module.h
    section 3 numbers it, and the sentence the runtime said about it; empty
    where it said none."""

    status: int
    said: str = ""


@dataclass(frozen=True, slots=True)
class Event:
    """XmipEvent: references, never a payload. An empty id is minted and a
    time of 0 is now when published; every optional string is empty where
    there is none."""

    type: str
    action: Action
    outcome: Outcome
    scope: str
    id: str = ""
    time_unix_nanos: int = 0
    journey: str = ""
    message: str = ""
    stream: str = ""
    endpoint: str = ""
    module: str = ""
    artifact: str = ""
    party: str = ""
    diagnostics: dict[str, str] = field(default_factory=dict)


@dataclass(frozen=True, slots=True)
class Filter:
    """XmipEventFilter: every empty list or string is any."""

    types: tuple[str, ...] = ()
    outcomes: tuple[Outcome, ...] = ()
    scope: str = ""
    party: str = ""


@dataclass(frozen=True, slots=True)
class Unheard:
    """A member of the cluster a node does not hear now: its Events are not
    among any delivered until it is heard again. said is the one line every
    surface shows: "not hearing <node> since <time>: <why>"."""

    by: str
    node: str
    since_unix_nanos: int
    why: str
    said: str


def _unheard(listed: list[dict[str, object]]) -> list[Unheard]:
    return [Unheard(**entry) for entry in listed]


@dataclass(slots=True)
class Delivery:
    """One drain: the Events, how many a full queue refused since the last,
    who is not heard now, and whether that changed since the last drain - a
    drain wakes for that alone, with no Event."""

    events: list[Event]
    refused: int
    unheard: list[Unheard] = field(default_factory=list)
    unheard_changed: bool = False


class _Str(ctypes.Structure):
    _fields_ = [("ptr", ctypes.c_void_p), ("len", ctypes.c_size_t)]


_TEXTS = ("journey", "message", "stream", "endpoint", "module", "artifact", "party")
_SET = ("id", "type", "scope", *_TEXTS)


class _Event(ctypes.Structure):
    _fields_ = [
        ("id", _Str), ("type", _Str), ("time_unix_nanos", ctypes.c_int64),
        ("action", ctypes.c_int32), ("outcome", ctypes.c_int32), ("scope", _Str),
        *[(name, _Str) for name in _TEXTS],
        ("diagnostics", ctypes.POINTER(_Str)), ("diagnostics_len", ctypes.c_size_t),
    ]


class _Filter(ctypes.Structure):
    _fields_ = [
        ("types", ctypes.POINTER(_Str)), ("types_len", ctypes.c_size_t),
        ("outcomes", ctypes.POINTER(ctypes.c_int32)), ("outcomes_len", ctypes.c_size_t),
        ("scope", _Str), ("party", _Str),
    ]


_CALLBACK = ctypes.CFUNCTYPE(None, ctypes.c_void_p, ctypes.POINTER(_Event))
_DECIDE = ctypes.CFUNCTYPE(ctypes.c_int32, ctypes.c_void_p, _Str, _Str, _Str, _Str, _Str)
_P = ctypes.c_void_p
_SIZE = ctypes.c_size_t
_SIZE_P = ctypes.POINTER(ctypes.c_size_t)
_SHAPES = {
    "SUBSCRIBE": (ctypes.c_int32, [_Str, _Str, ctypes.POINTER(_Filter), _SIZE,
                                   ctypes.POINTER(_P), _P, _SIZE, _SIZE_P]),
    "NEXT": (ctypes.c_int32, [_P, ctypes.c_uint32, _SIZE, ctypes.POINTER(_P),
                              ctypes.POINTER(ctypes.POINTER(_Event)), _SIZE_P,
                              ctypes.POINTER(ctypes.c_uint64)]),
    "BATCH_FREE": (None, [_P]),
    "LISTEN": (ctypes.c_int32, [_Str, _Str, ctypes.POINTER(_Filter), _SIZE, _CALLBACK,
                                _P, ctypes.POINTER(_P), _P, _SIZE, _SIZE_P]),
    "UNSUBSCRIBE": (None, [_P]),
    "PUBLISH": (ctypes.c_int32, [ctypes.POINTER(_Event), _SIZE_P]),
    "AUTHORIZE": (ctypes.c_int32, [_P, _P]),
    "BATCH_UNHEARD": (ctypes.c_int32, [_P, _P, _SIZE, _SIZE_P]),
    "UNHEARD": (ctypes.c_int32, [_P, _SIZE, _SIZE_P]),
}


def _unanswerable(status: int, name: str) -> RuntimeError:
    """A status the header does not give from the call: a defect, never a refusal."""
    return RuntimeError(f"Xmip status {status} is not an answer {ENTRYPOINTS[name]} gives")


def _written(write: Callable[..., int], name: str) -> dict:
    """What a call that writes JSON into a buffer wrote, asked again with
    room where the first buffer was too small."""
    size = 4096
    while True:
        out, length = ctypes.create_string_buffer(size), ctypes.c_size_t()
        status = write(out, size, ctypes.byref(length))
        if status != OK:
            raise _unanswerable(status, name)
        if length.value <= size:
            return json.loads(out.raw[:length.value])
        size = length.value


def _text(value: _Str) -> str:
    """The string an XmipStr borrows, decoded straight from the runtime's memory."""
    if not value.len:
        return ""
    return str(ctypes.memoryview_at(value.ptr, value.len, readonly=True), "utf-8")


class _Keep:
    """Encoded strings kept alive for the call they are borrowed by."""

    __slots__ = ("kept",)

    def __init__(self) -> None:
        self.kept: list[ctypes.c_char_p] = []

    def borrow(self, text: str) -> _Str:
        if not text:
            return _Str(None, 0)
        # The pointer into the encoded bytes, read without a foreign call:
        # every publish marshals a dozen of these.
        data = text.encode("utf-8")
        held = ctypes.c_char_p(data)
        self.kept.append(held)
        return _Str(ctypes.c_void_p.from_buffer(held).value, len(data))


def _copied(event: _Event) -> Event:
    pairs = [_text(event.diagnostics[i]) for i in range(event.diagnostics_len)]
    return Event(
        type=_text(event.type), action=Action(event.action), outcome=Outcome(event.outcome),
        scope=_text(event.scope), id=_text(event.id), time_unix_nanos=event.time_unix_nanos,
        **{name: _text(getattr(event, name)) for name in _TEXTS},
        diagnostics=dict(zip(pairs[0::2], pairs[1::2])),
    )


class Subscription:
    """A subscription the runtime holds, drained or listening. Closing it
    unsubscribes; for a listening one, once the callback in progress returned."""

    __slots__ = ("_library", "_handle", "_callback")

    def __init__(self, library: Library, handle: ctypes.c_void_p, callback=None) -> None:
        self._library = library
        self._handle = handle
        self._callback = callback

    def next(self, timeout_ms: int, max: int = 64) -> Delivery | None:
        """Up to max Events, waiting up to timeout_ms for the first; None when
        none arrived. The wait ends when an Event does, not on a timer. A
        listening subscription is called back, never drained."""
        if self._callback is not None:
            raise RuntimeError("a listening subscription is never drained")
        if not self._handle:
            raise RuntimeError("unsubscribed")
        batch, events = ctypes.c_void_p(), ctypes.POINTER(_Event)()
        length, refused = ctypes.c_size_t(), ctypes.c_uint64()
        status = self._library._fn["NEXT"](
            self._handle, timeout_ms, max, ctypes.byref(batch), ctypes.byref(events),
            ctypes.byref(length), ctypes.byref(refused))
        if status == E_TIMEOUT:
            return None
        if status != OK:
            raise _unanswerable(status, "NEXT")
        try:
            copied = [_copied(events[i]) for i in range(length.value)]
            told = _written(functools.partial(self._library._fn["BATCH_UNHEARD"], batch),
                            "BATCH_UNHEARD")
            return Delivery(copied, refused.value, _unheard(told["unheard"]), told["changed"])
        finally:
            self._library._fn["BATCH_FREE"](batch)

    def close(self) -> None:
        """Unsubscribe; nothing is delivered afterwards. Idempotent."""
        if self._handle:
            self._library._fn["UNSUBSCRIBE"](self._handle)
            self._handle = None
            self._callback = None

    def __enter__(self) -> Self:
        return self

    def __exit__(self, *_: object) -> None:
        self.close()


class Library:
    """The runtime's library, loaded by path. Outlives every Subscription."""

    __slots__ = ("_dll", "_fn", "_policies")

    def __init__(self, dll: ctypes.CDLL, functions: dict) -> None:
        """Library.load makes one; this keeps what it found."""
        self._dll = dll
        self._fn = functions
        # Every policy handed, kept while the library lives: the hub may
        # still ask one it read before the next was handed (open problem 66).
        self._policies: list[_DECIDE] = []

    @classmethod
    def load(cls, path: str) -> Self | Refusal:
        """Load the runtime's library at path: refused XMIP_E_NOT_FOUND where
        it does not load or lacks a symbol."""
        try:
            dll = ctypes.CDLL(path)
        except OSError:
            # ctypes says a library that does not load by raising; the caller
            # is told by a value.
            return Refusal(E_NOT_FOUND, f"cannot load {path}")
        functions = {}
        for name, (result, arguments) in _SHAPES.items():
            function = getattr(dll, ENTRYPOINTS[name], None)
            if function is None:
                return Refusal(E_NOT_FOUND, f"the library has no {ENTRYPOINTS[name]}")
            function.restype, function.argtypes = result, arguments
            functions[name] = function
        return cls(dll, functions)

    def subscribe(self, program: str, directory: str, filter: Filter = Filter(),
                  capacity: int = 0) -> Subscription | Refusal:
        """Subscribe to drain. program and directory say where it is audited
        (an empty directory: the capability decides). No argument names the
        subscriber: it is the account this process runs as, resolved through
        the Parties of the node serving in the process (ADR-0019, amendment
        2026-11-11). Refused XMIP_E_AUTH with the sentence that refused it
        where no node serves or no Party holds the account, or the gate
        refuses."""
        return self._subscription(program, directory, filter, capacity, None)

    def listen(self, program: str, directory: str, filter: Filter,
               callback: Callable[[Event], None],
               capacity: int = 0) -> Subscription | Refusal:
        """Subscribe to have callback(event) called on a thread the runtime
        starts, one call at a time. An exception it raises is printed by
        ctypes and goes no further."""
        def called(_context, event):
            callback(_copied(event.contents))
        return self._subscription(program, directory, filter, capacity, _CALLBACK(called))

    def authorize_by(self, decide: Decide | None) -> None:
        """Hand this process's hub decide as its policy of who may subscribe:
        decide(party, mechanism, value, scope, type) answers True (allow),
        False (deny) or None (no opinion), and nothing having an opinion is a
        refusal. It replaces the policy handed before; None hands none. An
        exception it raises is no opinion."""
        if decide is None:
            status = self._fn["AUTHORIZE"](None, None)
        else:
            def asked(_context, party, mechanism, value, scope, kind):
                try:
                    said = decide(_text(party), _text(mechanism), _text(value),
                                  _text(scope), _text(kind))
                except Exception:  # Nothing may unwind into the runtime.
                    return 0
                return {True: 1, False: -1}.get(said, 0)
            handed = _DECIDE(asked)
            self._policies.append(handed)
            status = self._fn["AUTHORIZE"](ctypes.cast(handed, _P), None)
        if status != OK:
            raise _unanswerable(status, "AUTHORIZE")

    def unheard(self) -> list[Unheard]:
        """The members of the cluster this process's hub does not hear now:
        what a listening subscription, which is never drained, asks."""
        return _unheard(_written(self._fn["UNHEARD"], "UNHEARD")["unheard"])

    def publish(self, event: Event) -> int | Refusal:
        """Hand event to every matching subscription: how many queues took
        it, or the refusal of an Event that is not one (XMIP_E_INVALID,
        XMIP_E_MALFORMED)."""
        keep = _Keep()
        wire = _Event(time_unix_nanos=event.time_unix_nanos, action=int(event.action),
                      outcome=int(event.outcome))
        # Only what is there: the struct starts zeroed, and an empty string
        # is a zeroed XmipStr. Every publish marshals this.
        for name in _SET:
            text = getattr(event, name)
            if text:
                setattr(wire, name, keep.borrow(text))
        if event.diagnostics:
            pairs = [keep.borrow(text) for kv in event.diagnostics.items() for text in kv]
            wire.diagnostics = (_Str * len(pairs))(*pairs)
            wire.diagnostics_len = len(pairs)
        delivered = ctypes.c_size_t()
        status = self._fn["PUBLISH"](ctypes.byref(wire), ctypes.byref(delivered))
        if status != OK:
            return Refusal(status)
        return delivered.value

    def _subscription(self, program, directory, filter, capacity,
                      callback) -> Subscription | Refusal:
        keep = _Keep()
        types = [keep.borrow(text) for text in filter.types]
        outcomes = [int(outcome) for outcome in filter.outcomes]
        wire = _Filter(
            types=(_Str * len(types))(*types), types_len=len(types),
            outcomes=(ctypes.c_int32 * len(outcomes))(*outcomes),
            outcomes_len=len(outcomes),
            scope=keep.borrow(filter.scope), party=keep.borrow(filter.party),
        )
        handle = ctypes.c_void_p()
        said = ctypes.create_string_buffer(_SAID)
        said_len = ctypes.c_size_t()
        who = (keep.borrow(program), keep.borrow(directory))
        if callback is None:
            status = self._fn["SUBSCRIBE"](*who, ctypes.byref(wire), capacity,
                                           ctypes.byref(handle), said, _SAID,
                                           ctypes.byref(said_len))
        else:
            status = self._fn["LISTEN"](*who, ctypes.byref(wire), capacity, callback, None,
                                        ctypes.byref(handle), said, _SAID,
                                        ctypes.byref(said_len))
        if status != OK:
            # said_len is the sentence's true length, whether or not it fit.
            sentence = said.raw[:min(said_len.value, _SAID)]
            return Refusal(status, sentence.decode("utf-8", "replace"))
        return Subscription(self, handle, callback)
