// Host-side view of the Rust core (goose-core/src/ffi.rs).
#pragma once
#include "../sdk-cpp/goose_api.h"

#ifdef __cplusplus
extern "C" {
#endif
typedef struct {
    const GooseDrawCmd* cmds; size_t n_cmds;
    const GooseEvent*   evs;  size_t n_evs;
} GooseFrame;

void*      goose_create(const char* base_dir_utf8);
GooseFrame goose_tick(void* g, const GooseInput* in);  // pointers valid until next tick
void       goose_destroy(void* g);
#ifdef __cplusplus
}
#endif
