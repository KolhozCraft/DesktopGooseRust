#include <algorithm>
#include <windows.h>
#include <string>
using std::min;
using std::max;
#include <gdiplus.h>
#include "goose.h"
#include "overlay.h"
#include "popups.h"
#include "audio.h"

static std::wstring exeDir() {
    wchar_t buf[MAX_PATH * 2];
    DWORD n = GetModuleFileNameW(nullptr, buf, (DWORD)(sizeof buf / sizeof *buf));
    std::wstring p(buf, n);
    return p.substr(0, p.find_last_of(L"\\/"));
}

static std::string utf8(const std::wstring& w) {
    int n = WideCharToMultiByte(CP_UTF8, 0, w.c_str(), -1, nullptr, 0, nullptr, nullptr);
    std::string s(n > 0 ? n - 1 : 0, '\0');
    WideCharToMultiByte(CP_UTF8, 0, w.c_str(), -1, s.data(), n, nullptr, nullptr);
    return s;
}

int WINAPI wWinMain(HINSTANCE hi, HINSTANCE, PWSTR, int) {
    // Deliberately NOT DPI-aware: the original isn't either, so on scaled displays
    // Windows enlarges the goose exactly like it does for the original.
    timeBeginPeriod(1);
    Gdiplus::GdiplusStartupInput gsi;
    ULONG_PTR gdipToken = 0;
    Gdiplus::GdiplusStartup(&gdipToken, &gsi, nullptr);

    {
        const std::wstring base = exeDir();
        Overlay overlay;
        if (!overlay.init(hi)) {
            MessageBoxW(nullptr, L"Failed to create overlay window", L"Goose", MB_ICONERROR);
            return 1;
        }
        void* goose = goose_create(utf8(base).c_str());
        if (!goose) {
            MessageBoxW(nullptr, L"Failed to start goose core", L"Goose", MB_ICONERROR);
            return 1;
        }
        Audio audio(base);
        Popups popups(hi, base);

        LARGE_INTEGER freq, start, prev;
        QueryPerformanceFrequency(&freq);
        QueryPerformanceCounter(&start);
        prev = start;
        bool running = true, clipped = false;

        while (running) {
            MSG msg;
            while (PeekMessageW(&msg, nullptr, 0, 0, PM_REMOVE)) {
                if (msg.message == WM_QUIT) running = false;
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }

            LARGE_INTEGER now;
            QueryPerformanceCounter(&now);
            GooseInput in{};
            in.dt = (float)((double)(now.QuadPart - prev.QuadPart) / (double)freq.QuadPart);
            in.time = (float)((double)(now.QuadPart - start.QuadPart) / (double)freq.QuadPart);
            prev = now;

            POINT p{};
            GetCursorPos(&p);
            in.cursor = {(float)p.x, (float)p.y};
            in.lmb_down = (GetAsyncKeyState(VK_LBUTTON) & 0x8000) ? 1 : 0;
            in.esc_down = (GetAsyncKeyState(VK_ESCAPE) != 0) ? 1 : 0;   // same test as the original
            in.window_closed = popups.takeClosed() ? 1 : 0;
            in.screen_w = overlay.width();
            in.screen_h = overlay.height();

            GooseFrame out = goose_tick(goose, &in);
            overlay.render(out);

            bool clipThisFrame = false;
            for (size_t i = 0; i < out.n_evs; ++i) {
                const GooseEvent& e = out.evs[i];
                switch (e.kind) {
                case GOOSE_EV_SOUND:       audio.play(e.id); break;
                case GOOSE_EV_SET_CURSOR:  SetCursorPos((int)e.pos.x, (int)e.pos.y); break;
                case GOOSE_EV_QUIT:        running = false; break;
                case GOOSE_EV_CLIP_CURSOR: {
                    RECT r{(LONG)e.pos.x, (LONG)e.pos.y, (LONG)(e.pos.x + e.size.x), (LONG)(e.pos.y + e.size.y)};
                    ClipCursor(&r);
                    clipThisFrame = clipped = true;
                    break;
                }
                case GOOSE_EV_WINDOW_SHOW: popups.show(e.id); break;
                case GOOSE_EV_WINDOW_MOVE: popups.move((int)e.pos.x, (int)e.pos.y); break;
                case GOOSE_EV_FOCUS:       overlay.focus(); break;
                }
            }
            if (!clipThisFrame && clipped) { ClipCursor(nullptr); clipped = false; }

            overlay.keepOnTop();
            Sleep(8);  // same frame pacing as the original's idle loop
        }

        if (clipped) ClipCursor(nullptr);
        popups.closeAll();
        goose_destroy(goose);
    }
    Gdiplus::GdiplusShutdown(gdipToken);
    timeEndPeriod(1);
    return 0;
}
