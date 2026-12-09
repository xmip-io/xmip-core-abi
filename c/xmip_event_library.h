/* SPDX-License-Identifier: Apache-2.0 */
/* Copyright the Xmip authors. */

/*
 * xmip_event_library.h - the runtime's library loaded by path, and the
 * symbols of xmip_operate.h section 11 a subscriber calls, looked up once by
 * the names the header gives them: subscribing, draining, listening,
 * publishing, handing the hub the program's policy of who may subscribe
 * (being in the process admits nobody), and who in the cluster is not heard.
 *
 * Loading is all this does. Which Events a filter matches, whether a
 * subscriber may see them, the queue and the audit are the runtime's
 * (ADR-0065); a C program calls the function pointers below directly.
 *
 * C23 (ISO/IEC 9899:2024), in the part of it every compiler Rust requires
 * takes, MSVC's C compiler under /std:clatest included: attributes and empty
 * initializers, not nullptr or constexpr.
 */

#ifndef XMIP_EVENT_LIBRARY_H
#define XMIP_EVENT_LIBRARY_H

#include <string.h>

#include "xmip_operate.h"

#ifdef _WIN32
#ifndef WIN32_LEAN_AND_MEAN
#define WIN32_LEAN_AND_MEAN
#endif
#include <windows.h>
#else
#include <dlfcn.h>
#endif

typedef struct
{
    void *handle;
    XmipEventSubscribeFn subscribe;
    XmipEventNextFn next;
    XmipEventBatchFreeFn batch_free;
    XmipEventListenFn listen;
    XmipEventUnsubscribeFn unsubscribe;
    XmipEventPublishFn publish;
    XmipEventAuthorizeFn authorize;
    XmipEventBatchUnheardFn batch_unheard;
    XmipEventUnheardFn unheard;
} XmipEventLibrary;

/* A borrowed XmipStr over a null-terminated C string. */
static inline XmipStr xmip_str(const char *text)
{
    return (XmipStr){.ptr = (const uint8_t *)text, .len = text ? strlen(text) : 0};
}

/*
 * How many bytes of a buffer of cap a call wrote, given the true length it
 * reported: every length the header hands back is the true one, whether or
 * not it fit.
 */
static inline size_t xmip_written(size_t len, size_t cap)
{
    return len < cap ? len : cap;
}

/* An entrypoint's address, until the caller converts it to the type it has. */
typedef void (*XmipEventEntry)(void);

static inline XmipEventEntry xmip_event_symbol(void *handle, const char *name)
{
#ifdef _WIN32
    return (XmipEventEntry)GetProcAddress((HMODULE)handle, name);
#else
    /*
     * dlsym gives a function's address as an object pointer of the same
     * representation (POSIX); ISO C converts the one to the other only by
     * copying it.
     */
    void *address = dlsym(handle, name);
    XmipEventEntry entry;
    static_assert(sizeof entry == sizeof address);
    memcpy(&entry, &address, sizeof entry);
    return entry;
#endif
}

static inline void xmip_event_library_close(XmipEventLibrary *library)
{
    if (library->handle)
    {
#ifdef _WIN32
        FreeLibrary((HMODULE)library->handle);
#else
        dlclose(library->handle);
#endif
    }
    *library = (XmipEventLibrary){};
}

/*
 * Load the runtime's library at path and resolve every section 11 symbol.
 * XMIP_OK, or XMIP_E_NOT_FOUND when the library or a symbol is missing,
 * with the library left closed.
 */
[[nodiscard]] static inline XmipStatus xmip_event_library_open(const char *path,
                                                               XmipEventLibrary *library)
{
    *library = (XmipEventLibrary){};
#ifdef _WIN32
    library->handle = (void *)LoadLibraryA(path);
#else
    library->handle = dlopen(path, RTLD_NOW | RTLD_LOCAL);
#endif
    if (!library->handle)
    {
        return XMIP_E_NOT_FOUND;
    }
    void *h = library->handle;
    library->subscribe =
        (XmipEventSubscribeFn)xmip_event_symbol(h, XMIP_EVENT_SUBSCRIBE_ENTRYPOINT);
    library->next = (XmipEventNextFn)xmip_event_symbol(h, XMIP_EVENT_NEXT_ENTRYPOINT);
    library->batch_free =
        (XmipEventBatchFreeFn)xmip_event_symbol(h, XMIP_EVENT_BATCH_FREE_ENTRYPOINT);
    library->listen = (XmipEventListenFn)xmip_event_symbol(h, XMIP_EVENT_LISTEN_ENTRYPOINT);
    library->unsubscribe =
        (XmipEventUnsubscribeFn)xmip_event_symbol(h, XMIP_EVENT_UNSUBSCRIBE_ENTRYPOINT);
    library->publish = (XmipEventPublishFn)xmip_event_symbol(h, XMIP_EVENT_PUBLISH_ENTRYPOINT);
    library->authorize =
        (XmipEventAuthorizeFn)xmip_event_symbol(h, XMIP_EVENT_AUTHORIZE_ENTRYPOINT);
    library->batch_unheard =
        (XmipEventBatchUnheardFn)xmip_event_symbol(h, XMIP_EVENT_BATCH_UNHEARD_ENTRYPOINT);
    library->unheard = (XmipEventUnheardFn)xmip_event_symbol(h, XMIP_EVENT_UNHEARD_ENTRYPOINT);
    if (!library->subscribe || !library->next || !library->batch_free || !library->listen ||
        !library->unsubscribe || !library->publish || !library->authorize ||
        !library->batch_unheard || !library->unheard)
    {
        xmip_event_library_close(library);
        return XMIP_E_NOT_FOUND;
    }
    return XMIP_OK;
}

#endif /* XMIP_EVENT_LIBRARY_H */
