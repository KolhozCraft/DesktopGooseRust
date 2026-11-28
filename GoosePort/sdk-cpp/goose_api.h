// Goose C ABI. Mirrors goose-sdk/src/lib.rs - keep the two in sync.
// Used by the host (host/*.cpp) and by C++ mods (see goose_mod.h).
#pragma once
#include <stdint.h>
#include <stddef.h>

#define GOOSE_API_VERSION 2u

#ifdef __cplusplus
extern "C" {
#endif

typedef struct { float x, y; } GooseVec2;

typedef struct {
    float dt;
    float time;               // seconds since the host started
    GooseVec2 cursor;
    uint8_t lmb_down, esc_down, window_closed, _pad;
    int32_t screen_w, screen_h;   // work area of the primary monitor
} GooseInput;

enum {
    GOOSE_DRAW_ELLIPSE = 0,   // a = center, b = radii
    GOOSE_DRAW_LINE = 1,      // a -> b, `width`, round caps
    GOOSE_DRAW_RECT = 2,      // a = top-left, b = size
    GOOSE_DRAW_SHADOW = 3,    // ellipse with the dithered shadow pattern
    GOOSE_DRAW_QUIT_BAR = 4   // a.y = y, b.x = progress, width = alpha
};
typedef struct {
    uint32_t kind;
    int32_t id;
    GooseVec2 a, b;
    float width;
    uint32_t argb;       // 0xAARRGGBB, straight alpha
} GooseDrawCmd;

enum {
    GOOSE_EV_SOUND = 0, GOOSE_EV_SET_CURSOR = 1, GOOSE_EV_QUIT = 2,
    GOOSE_EV_CLIP_CURSOR = 3,   // pos,size; sent each frame while active
    GOOSE_EV_WINDOW_SHOW = 4,   // id = GOOSE_WIN_*
    GOOSE_EV_WINDOW_MOVE = 5,   // pos
    GOOSE_EV_FOCUS = 6
};
enum { GOOSE_WIN_IMAGE = 0, GOOSE_WIN_NOTEPAD = 1, GOOSE_WIN_DONATE = 2 };
enum { GOOSE_SND_HONK = 0, GOOSE_SND_BITE = 1, GOOSE_SND_PAT = 2, GOOSE_SND_MUD = 3 };
typedef struct {
    uint32_t kind;
    int32_t id;
    GooseVec2 pos, size;
} GooseEvent;

enum {
    GOOSE_TASK_WANDER = 0, GOOSE_TASK_NAB_MOUSE = 1, GOOSE_TASK_COLLECT_MEME = 2,
    GOOSE_TASK_COLLECT_NOTEPAD = 3, GOOSE_TASK_COLLECT_DONATE = 4,
    GOOSE_TASK_COLLECT_ACTIVE = 5, GOOSE_TASK_TRACK_MUD = 6
};
enum { GOOSE_CMD_SET_SPEED_MUL = 0, GOOSE_CMD_FORCE_TASK = 1 };
typedef struct {
    uint32_t kind;
    int32_t id;
    float value;
} GooseCommand;

typedef struct {
    GooseVec2 pos;
    GooseVec2 head;        // original head2EndPoint
    GooseVec2 neck_head;   // original neckHeadPoint (back of the head)
    GooseVec2 vel;
    float direction;       // degrees, 0 = right, 90 = down
    int32_t task;
    float speed_mul;
} GooseView;

typedef struct {
    uint32_t api_version;
    // log level: 0 info, 1 warn, 2 error
    void  (*log)(int32_t level, const char* msg);
    float (*rand01)(void);
} GooseHostApi;

typedef struct {
    float dt, time;
    GooseView goose;
    GooseInput input;
    void* host;
    void (*emit_draw)(void* host, const GooseDrawCmd*);
    void (*emit_event)(void* host, const GooseEvent*);
    void (*emit_command)(void* host, const GooseCommand*);
} GooseTickCtx;

// Every mod MUST declare its language.
enum { GOOSE_LANG_RUST = 0, GOOSE_LANG_CPP = 1 };

typedef struct {
    uint32_t api_version;
    uint32_t lang;                       // GOOSE_LANG_*
    const char* name;                    // NUL-terminated UTF-8
    void (*on_load)(const GooseHostApi*);
    void (*on_tick)(const GooseTickCtx*);
    void (*on_unload)(void);
} GooseModVTable;

#ifdef __cplusplus
}
#endif
