// SPDX-License-Identifier: Apache-2.0
// Copyright the Xmip authors.

// xmip_event_test.cpp - include/xmip_event.hpp through the runtime's real
// library: a program subscribing names no Party of its own. It is the
// account the operating system says it runs as, resolved through the
// Parties of the node serving in its process (ADR-0019, amendment
// 2026-11-11); this test's process serves no node, so subscribe and listen
// are refused XMIP_E_AUTH with the sentence, a value the test reads, and
// publish, the policy and who is unheard still cross.
//
//     xmip_event_test <runtime library> <audit directory>
//
// Both default to XMIP_RUNTIME_LIBRARY and XMIP_EVENT_AUDIT_DIRECTORY; the
// audit directory is never empty here. Exit 0 when every check is OK.

#include <cstdio>
#include <cstdlib>
#include <string>
#include <string_view>

#include "xmip_event.hpp"

namespace
{

    using namespace xmip::event;

    constexpr std::string_view program = "xmip-core-abi cpp test";
    constexpr std::string_view no_party = "is no Party of a node serving in this process";

    int failures = 0;

    void check(bool ok, std::string_view what)
    {
        std::printf("%s  %.*s\n", ok ? "OK    " : "FAILED", static_cast<int>(what.size()),
                    what.data());
        failures += ok ? 0 : 1;
    }

    // Whether answer is the refusal status, with what it said.
    template <typename T>
    bool refused(const std::expected<T, Refusal> &answer, XmipStatus status)
    {
        return !answer && answer.error().status == status;
    }

    Draft raised(std::string_view scope)
    {
        return {
            .type = "se.xmip.receive.failure",
            .action = XMIP_ACTION_RECEIVE,
            .outcome = XMIP_OUTCOME_FAILURE,
            .scope = scope,
            .artifact = "orders",
            .diagnostics = {{"status", "refused"}},
        };
    }

    void a_program_subscribing_names_no_party_of_its_own(Library &xmip,
                                                         std::string_view directory)
    {
        // Whatever the policy allows, a subscriber must prove to be a Party.
        auto allow = [](auto &&...)
        {
            return XMIP_EVENT_ALLOW;
        };
        xmip.authorize_by(allow);
        const Filter filter{.scope = "xmip:///cpp-proven"};
        auto subscribed = xmip.subscribe(program, directory, filter);
        check(refused(subscribed, XMIP_E_AUTH), "subscribe where no node serves is XMIP_E_AUTH");
        if (!subscribed)
        {
            const std::string &said = subscribed.error().said;
            check(said.contains(no_party), "the sentence says no Party holds the account");
            std::printf("        said: %s\n", said.c_str());
        }
        auto listening = xmip.listen(program, directory, filter, [](const EventView &) {});
        check(refused(listening, XMIP_E_AUTH), "listen is refused alike");
    }

    void an_event_published_here_crosses_whole(const Library &xmip)
    {
        auto published = xmip.publish(raised("xmip:///cpp-proven/node/n1/ReceiveLocation/orders"));
        check(published && *published == 0,
              "an Event is published, and no subscription here takes it");
        Draft malformed = raised("xmip:///cpp-proven/node/n1");
        malformed.journey = "not a uuid";
        check(refused(xmip.publish(malformed), XMIP_E_MALFORMED),
              "an identifier that is not a UUID is XMIP_E_MALFORMED");
        check(xmip.unheard() == R"({"unheard":[]})", "nobody unheard is said so");
    }

} // namespace

int main(int argc, char **argv)
{
    const char *path = argc > 1 ? argv[1] : std::getenv("XMIP_RUNTIME_LIBRARY");
    const char *directory = argc > 2 ? argv[2] : std::getenv("XMIP_EVENT_AUDIT_DIRECTORY");
    if (!path || !directory || !*directory)
    {
        std::fprintf(stderr, "usage: xmip_event_test <runtime library> <audit directory>\n");
        return 2;
    }
    auto xmip = Library::open(path);
    if (!xmip)
    {
        std::fprintf(stderr, "FAILED. %s\n", xmip.error().said.c_str());
        return 1;
    }
    check(refused(Library::open("no such library"), XMIP_E_NOT_FOUND),
          "a library that does not load is XMIP_E_NOT_FOUND");
    a_program_subscribing_names_no_party_of_its_own(*xmip, directory);
    an_event_published_here_crosses_whole(*xmip);
    if (failures)
    {
        std::printf("FAILED. %d check(s) of the C++ binding\n", failures);
        return 1;
    }
    std::printf("OK. C++ binding\n");
    return 0;
}
