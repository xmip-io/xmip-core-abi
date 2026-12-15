// SPDX-License-Identifier: Apache-2.0
// Copyright the Xmip authors.

// xmip_event.hpp - xmip_operate.h section 11 for C++23: the runtime's
// library loaded once by path, an EventSubscription that unsubscribes when it
// goes, a Batch that frees when it goes, and a callback as a std::function.
//
// Header-only and thin (ADR-0065): which Events a filter matches, whether a
// subscriber may see them, the queue and the audit are the runtime's. An
// EventView's strings are std::string_view borrowing from the Batch it came
// in, or valid for the callback it was handed to. A Library outlives every
// EventSubscription it made.
//
// An expected outcome is a value the caller tests, never an exception: a
// library that does not load, a subscription refused and an Event the
// runtime does not take are a std::expected holding a Refusal, and nothing
// arriving is an empty std::optional. Only a status the header says a call
// cannot answer - a defect, or draining a listening subscription - throws
// std::logic_error.

#ifndef XMIP_EVENT_HPP
#define XMIP_EVENT_HPP

#include <algorithm>
#include <cstdint>
#include <expected>
#include <functional>
#include <memory>
#include <optional>
#include <span>
#include <stdexcept>
#include <string>
#include <string_view>
#include <utility>
#include <vector>

#include "xmip_operate.h"

#ifdef _WIN32
#ifndef WIN32_LEAN_AND_MEAN
#define WIN32_LEAN_AND_MEAN
#endif
#include <windows.h>
#else
#include <dlfcn.h>
#endif

namespace xmip::event
{

    // A status other than XMIP_OK the runtime answered with, and the sentence
    // it said, empty where it said none.
    struct Refusal
    {
        XmipStatus status = XMIP_OK;
        std::string said;
    };

    // A status the header says the call does not answer.
    [[noreturn]] inline void unanswerable(XmipStatus status)
    {
        throw std::logic_error("Xmip status " + std::to_string(status) +
                               " is not an answer this call gives");
    }

    inline XmipStr str(std::string_view text) noexcept
    {
        return XmipStr{reinterpret_cast<const uint8_t *>(text.data()), text.size()};
    }

    inline std::string_view view(XmipStr value) noexcept
    {
        return value.len ? std::string_view(reinterpret_cast<const char *>(value.ptr), value.len)
                         : std::string_view();
    }

    // One Event as the runtime handed it over; borrowed, never owned.
    class EventView
    {
    public:
        explicit EventView(const XmipEvent &event) noexcept : event_(&event)
        {
        }

        std::string_view id() const noexcept
        {
            return view(event_->id);
        }
        std::string_view type() const noexcept
        {
            return view(event_->type);
        }
        int64_t time_unix_nanos() const noexcept
        {
            return event_->time_unix_nanos;
        }
        XmipAction action() const noexcept
        {
            return static_cast<XmipAction>(event_->action);
        }
        XmipOutcome outcome() const noexcept
        {
            return static_cast<XmipOutcome>(event_->outcome);
        }
        std::string_view scope() const noexcept
        {
            return view(event_->scope);
        }
        std::string_view journey() const noexcept
        {
            return view(event_->journey);
        }
        std::string_view message() const noexcept
        {
            return view(event_->message);
        }
        std::string_view stream() const noexcept
        {
            return view(event_->stream);
        }
        std::string_view endpoint() const noexcept
        {
            return view(event_->endpoint);
        }
        std::string_view module() const noexcept
        {
            return view(event_->module);
        }
        std::string_view artifact() const noexcept
        {
            return view(event_->artifact);
        }
        std::string_view party() const noexcept
        {
            return view(event_->party);
        }

        // Diagnostics as name and value pairs.
        std::size_t diagnostics() const noexcept
        {
            return event_->diagnostics_len / 2;
        }
        std::pair<std::string_view, std::string_view> diagnostic(std::size_t index) const noexcept
        {
            return {view(event_->diagnostics[2 * index]), view(event_->diagnostics[2 * index + 1])};
        }

        const XmipEvent &raw() const noexcept
        {
            return *event_;
        }

    private:
        const XmipEvent *event_;
    };

    // What a subscription asks for; every empty list or string is any.
    struct Filter
    {
        std::vector<std::string> types{};
        std::vector<XmipOutcome> outcomes{};
        std::string scope{};
        std::string party{};
    };

    // An Event to publish. An empty id is minted and a time of 0 is now; the
    // strings are borrowed for the publish call only.
    struct Draft
    {
        std::string_view id{};
        std::string_view type{};
        int64_t time_unix_nanos = 0;
        XmipAction action = XMIP_ACTION_RECEIVE;
        XmipOutcome outcome = XMIP_OUTCOME_SUCCESS;
        std::string_view scope{};
        std::string_view journey{};
        std::string_view message{};
        std::string_view stream{};
        std::string_view endpoint{};
        std::string_view module{};
        std::string_view artifact{};
        std::string_view party{};
        std::vector<std::pair<std::string_view, std::string_view>> diagnostics{};
    };

    // The symbols of section 11 a subscriber calls, resolved once.
    struct Symbols
    {
        XmipEventSubscribeFn subscribe = nullptr;
        XmipEventNextFn next = nullptr;
        XmipEventBatchFreeFn batch_free = nullptr;
        XmipEventListenFn listen = nullptr;
        XmipEventUnsubscribeFn unsubscribe = nullptr;
        XmipEventPublishFn publish = nullptr;
        XmipEventAuthorizeFn authorize = nullptr;
        XmipEventBatchUnheardFn batch_unheard = nullptr;
        XmipEventUnheardFn unheard = nullptr;
    };

    // What a call that writes JSON into a buffer wrote, asked again with room
    // where the first buffer was too small.
    template <typename Write>
    std::string written(Write write)
    {
        std::string out;
        std::size_t room = 4096;
        for (;;)
        {
            std::size_t length = 0;
            XmipStatus status = XMIP_OK;
            auto fill = [&](char *buffer, std::size_t size)
            {
                status = write(reinterpret_cast<uint8_t *>(buffer), size, &length);
                return status == XMIP_OK && length <= size ? length : 0;
            };
            out.resize_and_overwrite(room, fill);
            if (status != XMIP_OK)
            {
                unanswerable(status);
            }
            if (length <= room)
            {
                return out;
            }
            room = length;
        }
    }

    // A drained batch; frees itself, and every EventView of it with it.
    class Batch
    {
    public:
        Batch(const Symbols &symbols, XmipEventBatch *batch, std::span<const XmipEvent> events,
              uint64_t refused) noexcept
            : batch_(batch, Free{&symbols}), events_(events), refused_(refused)
        {
        }

        std::size_t size() const noexcept
        {
            return events_.size();
        }
        EventView operator[](std::size_t index) const noexcept
        {
            return EventView(events_[index]);
        }
        // How many Events a full queue refused since the last drain.
        uint64_t refused() const noexcept
        {
            return refused_;
        }
        // Who was not heard when it was drained, as the header writes it:
        // {"changed":..,"unheard":[{"by","node","since_unix_nanos","why","said"}]}.
        // A member of the cluster whose Events are not among any delivered.
        [[nodiscard]] std::string unheard() const
        {
            const Symbols *symbols = batch_.get_deleter().symbols;
            const XmipEventBatch *batch = batch_.get();
            auto write = [symbols, batch](uint8_t *out, std::size_t cap, std::size_t *length)
            {
                return symbols->batch_unheard(batch, out, cap, length);
            };
            return written(write);
        }

    private:
        struct Free
        {
            const Symbols *symbols;
            void operator()(XmipEventBatch *batch) const noexcept
            {
                symbols->batch_free(batch);
            }
        };

        std::unique_ptr<XmipEventBatch, Free> batch_;
        std::span<const XmipEvent> events_;
        uint64_t refused_ = 0;
    };

    using Callback = std::function<void(const EventView &)>;

    // The program's policy of who may subscribe: the attempt's Party, mechanism,
    // value, scope and Event type, answered with a XmipEventDecision.
    using Decide = std::function<int32_t(std::string_view, std::string_view, std::string_view,
                                         std::string_view, std::string_view)>;

    // A subscription, drained or listening; unsubscribes when it goes.
    class EventSubscription
    {
    public:
        // Up to max Events, waiting up to timeout_ms for the first; nothing
        // when none arrived. Draining a listening subscription is unanswerable.
        [[nodiscard]] std::optional<Batch> next(uint32_t timeout_ms, std::size_t max = 64) const
        {
            XmipEventBatch *batch = nullptr;
            const XmipEvent *events = nullptr;
            std::size_t len = 0;
            uint64_t refused = 0;
            XmipStatus status = held_->symbols->next(held_->handle, timeout_ms, max, &batch,
                                                     &events, &len, &refused);
            if (status == XMIP_E_TIMEOUT)
            {
                return std::nullopt;
            }
            if (status != XMIP_OK)
            {
                unanswerable(status);
            }
            return Batch(*held_->symbols, batch, {events, len}, refused);
        }

    private:
        friend class Library;

        // The handle and the callback it calls: the handle is let go first,
        // so no callback runs once the callback is freed.
        struct Held
        {
            Held(const Symbols *symbols, XmipEventSubscription *handle,
                 std::unique_ptr<Callback> callback) noexcept
                : symbols(symbols), handle(handle), callback(std::move(callback))
            {
            }
            Held(const Held &) = delete;
            Held &operator=(const Held &) = delete;
            ~Held()
            {
                symbols->unsubscribe(handle);
            }

            const Symbols *symbols;
            XmipEventSubscription *handle;
            std::unique_ptr<Callback> callback;
        };

        explicit EventSubscription(std::unique_ptr<Held> held) noexcept : held_(std::move(held))
        {
        }

        std::unique_ptr<Held> held_;
    };

    // The runtime's library, loaded by path; symbols resolved once.
    class Library
    {
    public:
        // Load the runtime's library at path and resolve the symbols a
        // subscriber calls; XMIP_E_NOT_FOUND where it does not load or lacks one.
        [[nodiscard]] static std::expected<Library, Refusal> open(const std::string &path)
        {
            auto loaded = std::make_unique<Loaded>();
#ifdef _WIN32
            loaded->handle = reinterpret_cast<void *>(LoadLibraryA(path.c_str()));
#else
            loaded->handle = dlopen(path.c_str(), RTLD_NOW | RTLD_LOCAL);
#endif
            if (!loaded->handle)
            {
                return std::unexpected(Refusal{XMIP_E_NOT_FOUND, "cannot load " + path});
            }
            if (const char *lacking = loaded->resolve())
            {
                return std::unexpected(
                    Refusal{XMIP_E_NOT_FOUND, std::string("the library has no ") + lacking});
            }
            return Library(std::move(loaded));
        }

        // Subscribe to drain, as the Party this process proves to be: the account
        // it runs as, resolved through the Parties of the node serving in it; no
        // argument names one. Refused with the sentence that refused it.
        [[nodiscard]] std::expected<EventSubscription, Refusal> subscribe(
            std::string_view program, std::string_view directory, const Filter &filter,
            std::size_t capacity = 0) const
        {
            return subscription(program, directory, filter, capacity, nullptr);
        }

        // Subscribe to be called back on a runtime thread, one call at a time.
        // An exception the callback throws is dropped: nothing unwinds into the
        // runtime.
        [[nodiscard]] std::expected<EventSubscription, Refusal> listen(
            std::string_view program, std::string_view directory, const Filter &filter,
            Callback callback, std::size_t capacity = 0) const
        {
            return subscription(program, directory, filter, capacity,
                                std::make_unique<Callback>(std::move(callback)));
        }

        // Hand this process's hub the program's policy of who may subscribe:
        // decide(party, mechanism, value, scope, type) answers XMIP_EVENT_ALLOW,
        // XMIP_EVENT_DENY or XMIP_EVENT_NO_OPINION, and nothing having an
        // opinion is a refusal. It replaces the policy handed before; an empty
        // one hands none, and being in the process admits nobody. An exception
        // it throws is no opinion. Every policy handed lives as long as this
        // Library: the hub may still ask one it read before the next was
        // handed (open problem 66).
        void authorize_by(Decide decide)
        {
            auto held = decide ? std::make_unique<Decide>(std::move(decide)) : nullptr;
            XmipStatus status =
                loaded_->symbols.authorize(held ? &Library::decided : nullptr, held.get());
            if (status != XMIP_OK)
            {
                unanswerable(status);
            }
            if (held)
            {
                loaded_->policies.push_back(std::move(held));
            }
        }

        // Who this process's hub does not hear now, as the header writes it:
        // {"unheard":[...]}. What a listening subscription asks.
        [[nodiscard]] std::string unheard() const
        {
            const Symbols &symbols = loaded_->symbols;
            auto write = [&symbols](uint8_t *out, std::size_t cap, std::size_t *length)
            {
                return symbols.unheard(out, cap, length);
            };
            return written(write);
        }

        // Hand an Event to every matching subscription; how many queues took
        // it. An Event the runtime does not take - a type or scope empty, an
        // identifier that is no UUID - is refused with its status.
        [[nodiscard]] std::expected<std::size_t, Refusal> publish(const Draft &draft) const
        {
            std::vector<XmipStr> diagnostics;
            diagnostics.reserve(draft.diagnostics.size() * 2);
            for (const auto &[name, value] : draft.diagnostics)
            {
                diagnostics.push_back(str(name));
                diagnostics.push_back(str(value));
            }
            const XmipEvent event{
                .id = str(draft.id),
                .type = str(draft.type),
                .time_unix_nanos = draft.time_unix_nanos,
                .action = draft.action,
                .outcome = draft.outcome,
                .scope = str(draft.scope),
                .journey = str(draft.journey),
                .message = str(draft.message),
                .stream = str(draft.stream),
                .endpoint = str(draft.endpoint),
                .module = str(draft.module),
                .artifact = str(draft.artifact),
                .party = str(draft.party),
                .diagnostics = diagnostics.data(),
                .diagnostics_len = diagnostics.size(),
            };
            std::size_t delivered = 0;
            if (XmipStatus status = loaded_->symbols.publish(&event, &delivered); status != XMIP_OK)
            {
                return std::unexpected(Refusal{status, {}});
            }
            return delivered;
        }

        const Symbols &symbols() const noexcept
        {
            return loaded_->symbols;
        }

    private:
        // The library's handle, its symbols and the policies handed to it, at one
        // address for as long as the Library lives, moved or not.
        struct Loaded
        {
            Loaded() = default;
            Loaded(const Loaded &) = delete;
            Loaded &operator=(const Loaded &) = delete;
            ~Loaded()
            {
                if (handle)
                {
#ifdef _WIN32
                    FreeLibrary(static_cast<HMODULE>(handle));
#else
                    dlclose(handle);
#endif
                }
            }

            // Resolve every symbol; the name of the first the library lacks, or
            // nullptr when it has them all.
            const char *resolve() noexcept
            {
                const char *lacking = nullptr;
                auto find = [&]<typename Fn>(Fn &out, const char *name)
                {
#ifdef _WIN32
                    auto found = reinterpret_cast<void *>(
                        GetProcAddress(static_cast<HMODULE>(handle), name));
#else
                    void *found = dlsym(handle, name);
#endif
                    out = reinterpret_cast<Fn>(found);
                    if (!found && !lacking)
                    {
                        lacking = name;
                    }
                };
                find(symbols.subscribe, XMIP_EVENT_SUBSCRIBE_ENTRYPOINT);
                find(symbols.next, XMIP_EVENT_NEXT_ENTRYPOINT);
                find(symbols.batch_free, XMIP_EVENT_BATCH_FREE_ENTRYPOINT);
                find(symbols.listen, XMIP_EVENT_LISTEN_ENTRYPOINT);
                find(symbols.unsubscribe, XMIP_EVENT_UNSUBSCRIBE_ENTRYPOINT);
                find(symbols.publish, XMIP_EVENT_PUBLISH_ENTRYPOINT);
                find(symbols.authorize, XMIP_EVENT_AUTHORIZE_ENTRYPOINT);
                find(symbols.batch_unheard, XMIP_EVENT_BATCH_UNHEARD_ENTRYPOINT);
                find(symbols.unheard, XMIP_EVENT_UNHEARD_ENTRYPOINT);
                return lacking;
            }

            void *handle = nullptr;
            Symbols symbols;
            std::vector<std::unique_ptr<Decide>> policies;
        };

        explicit Library(std::unique_ptr<Loaded> loaded) noexcept : loaded_(std::move(loaded))
        {
        }

        static int32_t decided(void *context, XmipStr party, XmipStr mechanism, XmipStr value,
                               XmipScope scope, XmipStr type) noexcept
        {
            try
            {
                return (*static_cast<Decide *>(context))(view(party), view(mechanism), view(value),
                                                         view(scope), view(type));
            }
            catch (...)
            {
                return XMIP_EVENT_NO_OPINION;
            }
        }

        static void trampoline(void *context, const XmipEvent *event) noexcept
        {
            try
            {
                (*static_cast<Callback *>(context))(EventView(*event));
            }
            catch (...)
            {
                // Nothing unwinds into the runtime's thread.
            }
        }

        std::expected<EventSubscription, Refusal> subscription(
            std::string_view program, std::string_view directory, const Filter &filter,
            std::size_t capacity, std::unique_ptr<Callback> callback) const
        {
            std::vector<XmipStr> types;
            types.reserve(filter.types.size());
            for (const auto &type : filter.types)
            {
                types.push_back(str(type));
            }
            std::vector<int32_t> outcomes(filter.outcomes.begin(), filter.outcomes.end());
            const XmipEventFilter wire{
                .types = types.data(),
                .types_len = types.size(),
                .outcomes = outcomes.data(),
                .outcomes_len = outcomes.size(),
                .scope = str(filter.scope),
                .party = str(filter.party),
            };

            const Symbols &symbols = loaded_->symbols;
            XmipEventSubscription *handle = nullptr;
            uint8_t said[512];
            std::size_t said_len = 0;
            XmipStatus status = callback
                                    ? symbols.listen(str(program), str(directory), &wire, capacity,
                                                     &Library::trampoline, callback.get(), &handle,
                                                     said, sizeof said, &said_len)
                                    : symbols.subscribe(str(program), str(directory), &wire,
                                                        capacity, &handle, said, sizeof said,
                                                        &said_len);
            if (status != XMIP_OK)
            {
                return std::unexpected(
                    Refusal{status, std::string(reinterpret_cast<const char *>(said),
                                                (std::min)(said_len, sizeof said))});
            }
            return EventSubscription(
                std::make_unique<EventSubscription::Held>(&symbols, handle, std::move(callback)));
        }

        std::unique_ptr<Loaded> loaded_;
    };

} // namespace xmip::event

#endif // XMIP_EVENT_HPP
