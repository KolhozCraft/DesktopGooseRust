// Write a goose mod in C++: include this header, implement on_load/on_tick,
// and use GOOSE_EXPORT_MOD. Build as a SHARED library named <something>.dll
// and drop it into the `mods/` folder next to goose.exe.
#pragma once
#include "goose_api.h"

#ifdef _WIN32
#  define GOOSE_DLLEXPORT __declspec(dllexport)
#else
#  define GOOSE_DLLEXPORT __attribute__((visibility("default")))
#endif

#ifdef __cplusplus
namespace goose {
inline const GooseHostApi*& host() { static const GooseHostApi* h = nullptr; return h; }
inline void log(int level, const char* msg) { if (host()) host()->log(level, msg); }
inline float rand01() { return host() ? host()->rand01() : 0.5f; }

inline void draw(const GooseTickCtx* c, const GooseDrawCmd& d) { c->emit_draw(c->host, &d); }
inline void event(const GooseTickCtx* c, const GooseEvent& e) { c->emit_event(c->host, &e); }
inline void command(const GooseTickCtx* c, const GooseCommand& k) { c->emit_command(c->host, &k); }

inline GooseDrawCmd ellipse(GooseVec2 center, GooseVec2 radii, uint32_t argb) {
    return GooseDrawCmd{GOOSE_DRAW_ELLIPSE, 0, center, radii, 0.f, argb};
}
inline GooseDrawCmd line(GooseVec2 a, GooseVec2 b, float w, uint32_t argb) {
    return GooseDrawCmd{GOOSE_DRAW_LINE, 0, a, b, w, argb};
}
inline GooseDrawCmd rect(GooseVec2 pos, GooseVec2 size, uint32_t argb) {
    return GooseDrawCmd{GOOSE_DRAW_RECT, 0, pos, size, 0.f, argb};
}
} // namespace goose

// Exceptions must not cross the DLL boundary, so callbacks are wrapped in try/catch.
#define GOOSE_EXPORT_MOD(NAME, ON_LOAD, ON_TICK)                                           \
    static void goose_load_(const GooseHostApi* h) {                                       \
        goose::host() = h;                                                                 \
        try { ON_LOAD(h); } catch (...) {}                                                 \
    }                                                                                      \
    static void goose_tick_(const GooseTickCtx* c) { try { ON_TICK(c); } catch (...) {} }  \
    static const GooseModVTable goose_vt_ = {                                              \
        GOOSE_API_VERSION, GOOSE_LANG_CPP, NAME, goose_load_, goose_tick_, nullptr };      \
    extern "C" GOOSE_DLLEXPORT const GooseModVTable* goose_mod_entry(void) { return &goose_vt_; }
#endif
