// SPDX-License-Identifier: Apache-2.0
// Copyright the Xmip authors.

package se.xmip.event;

import java.io.IOException;
import java.lang.reflect.Field;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Map;
import java.util.Optional;
import java.util.TreeMap;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

/**
 * The Java binding through the runtime's real library: the header's numbers
 * and names, and a program subscribing that names no Party of its own. It is
 * the account the operating system says it runs as, resolved through the
 * Parties of the node serving in its process (ADR-0019, amendment
 * 2026-11-11); this test's process serves no node, so subscribe and listen
 * are refused XMIP_E_AUTH with the sentence, and publish, the policy and who
 * is unheard still cross.
 *
 * <pre>java --enable-native-access=ALL-UNNAMED -cp build/java se.xmip.event.EventBindingTest
 *     &lt;runtime library&gt; &lt;audit directory&gt; &lt;include directory&gt;</pre>
 *
 * Exit 0 when every check is OK.
 */
public final class EventBindingTest {
    private static final String PROGRAM = "xmip-core-abi java test";
    private static final String NO_PARTY = "is no Party of a node serving in this process";

    private static int failures;

    private EventBindingTest() {
    }

    private static void check(boolean ok, String what) {
        System.out.println((ok ? "OK      " : "FAILED  ") + what);
        if (!ok) {
            failures++;
        }
    }

    public static void main(String[] args) throws IOException {
        if (args.length < 3) {
            System.err.println("usage: EventBindingTest <runtime library> <audit directory>"
                    + " <include directory>");
            System.exit(2);
        }
        String directory = args[1];
        Map<String, Integer> statuses = theHeaderNumbersAreTheBindings(Path.of(args[2]));
        check(refused(Library.load(Path.of("no such library")), Library.E_NOT_FOUND),
                "a library that does not load is XMIP_E_NOT_FOUND");
        switch (Library.load(Path.of(args[0]))) {
            case Answer.Refusal(var _, var said) -> check(false, "the library loads: " + said);
            case Answer.Given(var loaded) -> {
                try (Library xmip = loaded) {
                    aProgramSubscribingNamesNoPartyOfItsOwn(xmip, directory,
                            statuses.get("E_AUTH"));
                    anEventPublishedHereCrossesWhole(xmip, statuses.get("E_MALFORMED"));
                }
            }
        }
        if (failures > 0) {
            System.out.println("FAILED. " + failures + " check(s) of the Java binding");
            System.exit(1);
        }
        System.out.println("OK. Java binding");
    }

    /** Whether {@code answer} is a refusal with {@code status}. */
    private static boolean refused(Answer<?> answer, int status) {
        return answer instanceof Answer.Refusal(var actual, _) && actual == status;
    }

    /** The sentence of a refusal with {@code status}; a subscription given is closed. */
    private static Optional<String> refusal(Answer<EventSubscription> answer, int status) {
        return switch (answer) {
            case Answer.Given(var subscription) -> {
                subscription.close();
                yield Optional.empty();
            }
            case Answer.Refusal(var actual, var said) ->
                actual == status ? Optional.of(said) : Optional.empty();
        };
    }

    private static Map<String, Integer> numbers(String header, String pattern) {
        Map<String, Integer> found = new TreeMap<>();
        Matcher m = Pattern.compile(pattern).matcher(header);
        while (m.find()) {
            found.put(m.group(1), Integer.parseInt(m.group(2)));
        }
        return found;
    }

    /** Every check of the header's numbers and names; the statuses, by name. */
    private static Map<String, Integer> theHeaderNumbersAreTheBindings(Path include)
            throws IOException {
        String operate = Files.readString(include.resolve("xmip_operate.h"));
        String module = Files.readString(include.resolve("xmip_module.h"));
        Map<String, Integer> outcomes = new TreeMap<>();
        for (Outcome outcome : Outcome.values()) {
            outcomes.put(outcome.name(), outcome.code());
        }
        check(outcomes.equals(numbers(operate, "XMIP_OUTCOME_(\\w+)\\s*=\\s*(\\d+)")),
                "XmipOutcome is the header's");
        Map<String, Integer> actions = new TreeMap<>();
        for (Action action : Action.values()) {
            actions.put(action.name(), action.code());
        }
        check(actions.equals(numbers(operate, "XMIP_ACTION_(\\w+)\\s*=\\s*(\\d+)")),
                "XmipAction is the header's");

        Map<String, String> entrypoints = new TreeMap<>();
        Matcher m = Pattern.compile("#define XMIP_EVENT_(\\w+)_ENTRYPOINT\\s+\"(\\w+)\"")
                .matcher(operate);
        while (m.find()) {
            entrypoints.put(m.group(1) + "_ENTRYPOINT", m.group(2));
        }
        Map<String, String> bound = new TreeMap<>();
        for (Field field : Library.class.getFields()) {
            if (field.getName().endsWith("_ENTRYPOINT")) {
                bound.put(field.getName(), (String) get(field));
            }
        }
        // What an operator lists and does of Event subscriptions is section
        // 11's too and bound by the operator surfaces, not by a program's
        // binding: every name this binds is the header's.
        check(!bound.isEmpty() && entrypoints.entrySet().containsAll(bound.entrySet()),
                "the entrypoint names are the header's");

        Map<String, Integer> statuses =
                numbers(module, "#define XMIP_(OK|E_\\w+)\\s+\\(?(-?\\d+)\\)?");
        Map<String, Integer> named = Map.of("OK", Library.OK,
                "E_NOT_FOUND", Library.E_NOT_FOUND, "E_TIMEOUT", Library.E_TIMEOUT);
        check(statuses.entrySet().containsAll(named.entrySet()),
                "XMIP_OK, XMIP_E_NOT_FOUND and XMIP_E_TIMEOUT are the header's");
        return statuses;
    }

    private static Object get(Field field) {
        try {
            return field.get(null);
        } catch (IllegalAccessException failed) {
            throw new IllegalStateException("a public constant is not readable", failed);
        }
    }

    private static void aProgramSubscribingNamesNoPartyOfItsOwn(Library xmip, String directory,
            int auth) {
        // Whatever the policy allows, a subscriber must prove to be a Party.
        xmip.authorizeBy(_ -> Boolean.TRUE);
        Filter here = Filter.at("xmip:///java-proven");
        Optional<String> said = refusal(xmip.subscribe(PROGRAM, directory, here, 0), auth);
        check(said.isPresent(), "subscribe where no node serves is XMIP_E_AUTH");
        check(said.filter(sentence -> sentence.contains(NO_PARTY)).isPresent(),
                "the sentence says no Party holds the account");
        System.out.println("        said: " + said.orElse(""));
        check(refusal(xmip.listen(PROGRAM, directory, here, 0, _ -> { }), auth).isPresent(),
                "listen is refused alike");
    }

    private static void anEventPublishedHereCrossesWhole(Library xmip, int malformed) {
        String scope = "xmip:///java-proven/node/n1/ReceiveLocation/orders";
        Event raised = new Event("", "se.xmip.receive.failure", 0, Action.RECEIVE,
                Outcome.FAILURE, scope, "", "", "", "", "", "orders", "",
                Map.of("status", "refused"));
        check(xmip.publish(raised) instanceof Answer.Given(var taken) && taken == 0L,
                "an Event is published, and no subscription here takes it");
        Event notUuid = new Event("", "se.xmip.receive.failure", 0, Action.RECEIVE,
                Outcome.FAILURE, scope, "not a uuid", "", "", "", "", "orders", "", Map.of());
        check(refused(xmip.publish(notUuid), malformed),
                "an identifier that is not a UUID is XMIP_E_MALFORMED");
        check(xmip.unheard().equals("{\"unheard\":[]}"), "nobody unheard is said so");
    }
}
