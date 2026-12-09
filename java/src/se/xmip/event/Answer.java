// SPDX-License-Identifier: Apache-2.0
// Copyright the Xmip authors.

package se.xmip.event;

/**
 * What a call answers: what it gives, or the refusal the runtime said. An
 * expected outcome (not found, refused, invalid input) is this value, which
 * the caller tests with a pattern; an exception is only a defect or a
 * caller's mistake.
 *
 * <pre>{@code
 * switch (xmip.subscribe(program, directory, filter, 0)) {
 *     case Answer.Given(var subscription) -> drain(subscription);
 *     case Answer.Refusal(var status, var said) -> System.err.println(said);
 * }
 * }</pre>
 */
public sealed interface Answer<T> {
    /** What the call gives. */
    record Given<T>(T value) implements Answer<T> {
    }

    /**
     * The {@code XmipStatus} the call answered, as xmip_module.h section 3
     * numbers it, and the sentence the runtime said about it; empty where it
     * said none.
     */
    record Refusal<T>(int status, String said) implements Answer<T> {
    }
}
