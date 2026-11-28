#include <algorithm>
#include <random>
#include <windows.h>
#include <shellapi.h>
using std::min;
using std::max;
#include <gdiplus.h>
#include "popups.h"
#include "goose.h"

namespace {
const wchar_t* kClass = L"GoosePopup";

struct PopupData {
    void* owner = nullptr;
    int kind = 0;
    Gdiplus::Image* img = nullptr;
    HWND edit = nullptr;
    HFONT font = nullptr;
};

struct Button { int x1, y1, x2, y2; const wchar_t* url; };
const float kDonateScale = 1.25f;
const Button kButtons[] = {
    {111, 407, 390, 475, L"https://www.patreon.com/bePatron?u=3541875"},
    {174, 500, 325, 545, L"https://www.paypal.com/cgi-bin/webscr?cmd=_donations&business=WUKYHY7SZ275Q&currency_code=USD&source=url"},
    {381, 302, 433, 360, L"https://discord.gg/PCJS6DH"},
    {403, 247, 472, 312, L"https://www.twitter.com/samnchiet"},
};
RECT buttonRect(const Button& b) {
    int x = (int)((float)b.x1 * kDonateScale) / 2, y = (int)((float)b.y1 * kDonateScale) / 2;
    int w = (int)((float)(b.x2 - b.x1) * kDonateScale) / 2, h = (int)((float)(b.y2 - b.y1) * kDonateScale) / 2;
    return RECT{x, y, x + w, y + h};
}

const wchar_t* kPhrases[] = {
    L"am goose hjonk",
    L"good work",
    L"nsfdafdsaafsdjl\r\nasdas       sorry\r\nhard to type withh feet",
    L"i cause problems on purpose",
    L"\"peace was never an option\"\r\n   -the goose (me)",
    L"\r\n\r\n  >o) \r\n    (_>",
};
}  // namespace

struct Popups::Impl {
    HINSTANCE hi;
    std::wstring base;
    std::vector<HWND> windows;
    HWND current = nullptr;
    bool closedFlag = false;
    bool quitting = false;
    std::mt19937 rng{std::random_device{}()};
    std::vector<int> deckImg, deckText;
    size_t deckImgPos = 0, deckTextPos = 0;
    size_t deckImgLen = 0;

    // Deck-style shuffled cycle, like SamEngine.Deck
    static int nextFrom(std::vector<int>& deck, size_t& pos, size_t len, std::mt19937& rng) {
        if (len == 0) return -1;
        if (deck.size() != len) {
            deck.resize(len);
            for (size_t i = 0; i < len; ++i) {
                deck[i] = (int)i;
                size_t n = i ? rng() % i : 0;
                std::swap(deck[i], deck[n]);
            }
            pos = 0;
        }
        int r = deck[pos++];
        if (pos >= len) { deck.clear(); pos = 0; }
        return r;
    }

    static LRESULT CALLBACK Proc(HWND h, UINT m, WPARAM w, LPARAM l);
    static Impl*& self() { static Impl* s = nullptr; return s; }
};

static void fillRect(HDC dc, const RECT& r, COLORREF c) {
    HBRUSH b = CreateSolidBrush(c);
    FillRect(dc, &r, b);
    DeleteObject(b);
}

LRESULT CALLBACK Popups::Impl::Proc(HWND h, UINT m, WPARAM w, LPARAM l) {
    PopupData* pd = (PopupData*)GetWindowLongPtrW(h, GWLP_USERDATA);
    Impl* d = self();
    switch (m) {
    case WM_ERASEBKGND:
        return 1;
    case WM_PAINT: {
        PAINTSTRUCT ps;
        HDC dc = BeginPaint(h, &ps);
        RECT rc;
        GetClientRect(h, &rc);
        if (pd && pd->kind == GOOSE_WIN_IMAGE) {
            fillRect(dc, rc, RGB(105, 105, 105));  // DimGray
            if (pd->img && pd->img->GetWidth() && pd->img->GetHeight()) {
                // PictureBoxSizeMode.Zoom
                float iw = (float)pd->img->GetWidth(), ih = (float)pd->img->GetHeight();
                float cw = (float)(rc.right - rc.left), ch = (float)(rc.bottom - rc.top);
                float s = cw / iw < ch / ih ? cw / iw : ch / ih;
                float dw = iw * s, dh = ih * s;
                Gdiplus::Graphics g(dc);
                g.SetInterpolationMode(Gdiplus::InterpolationModeHighQualityBicubic);
                g.DrawImage(pd->img, (cw - dw) / 2, (ch - dh) / 2, dw, dh);
            }
        } else if (pd && pd->kind == GOOSE_WIN_DONATE) {
            if (pd->img) {
                Gdiplus::Graphics g(dc);
                g.DrawImage(pd->img, 0, 0, rc.right, rc.bottom);  // ImageLayout.Stretch
            } else {
                fillRect(dc, rc, RGB(255, 255, 255));
                SetBkMode(dc, TRANSPARENT);
                DrawTextW(dc,
                    L"Can't find the donation image... are you messing with the game files?\n"
                    L"Check out my Twitter at twitter.com/samnchiet I guess?",
                    -1, &rc, DT_CENTER | DT_VCENTER | DT_WORDBREAK);
            }
        } else {
            fillRect(dc, rc, RGB(240, 240, 240));
        }
        EndPaint(h, &ps);
        return 0;
    }
    case WM_SETCURSOR:
        if (pd && pd->kind == GOOSE_WIN_DONATE && LOWORD(l) == HTCLIENT) {
            POINT p; GetCursorPos(&p); ScreenToClient(h, &p);
            for (const Button& b : kButtons) {
                RECT r = buttonRect(b);
                if (PtInRect(&r, p)) { SetCursor(LoadCursorW(nullptr, MAKEINTRESOURCEW(32649))); return TRUE; }
            }
        }
        break;
    case WM_LBUTTONUP:
        if (pd && pd->kind == GOOSE_WIN_DONATE) {
            POINT p{(short)LOWORD(l), (short)HIWORD(l)};
            for (const Button& b : kButtons) {
                RECT r = buttonRect(b);
                if (PtInRect(&r, p)) { ShellExecuteW(nullptr, L"open", b.url, nullptr, nullptr, SW_SHOWNORMAL); break; }
            }
        }
        return 0;
    case WM_CLOSE:
        DestroyWindow(h);
        return 0;
    case WM_DESTROY:
        if (d) {
            if (!d->quitting) d->closedFlag = true;  // goose gets angry (CancelEarly)
            d->windows.erase(std::remove(d->windows.begin(), d->windows.end(), h), d->windows.end());
            if (d->current == h) d->current = nullptr;
        }
        if (pd) {
            delete pd->img;
            if (pd->font) DeleteObject(pd->font);
            delete pd;
            SetWindowLongPtrW(h, GWLP_USERDATA, 0);
        }
        return 0;
    }
    return DefWindowProcW(h, m, w, l);
}

Popups::Popups(HINSTANCE hi, std::wstring baseDir) : d_(new Impl) {
    d_->hi = hi;
    d_->base = std::move(baseDir) + L"\\";
    Impl::self() = d_;
    WNDCLASSEXW wc{};
    wc.cbSize = sizeof wc;
    wc.lpfnWndProc = Impl::Proc;
    wc.hInstance = hi;
    wc.lpszClassName = kClass;
    wc.hCursor = LoadCursorW(nullptr, MAKEINTRESOURCEW(32512));
    wc.hbrBackground = nullptr;
    RegisterClassExW(&wc);
}

Popups::~Popups() {
    closeAll();
    Impl::self() = nullptr;
    delete d_;
}

void Popups::closeAll() {
    d_->quitting = true;
    std::vector<HWND> ws = d_->windows;
    for (HWND h : ws) DestroyWindow(h);
    d_->quitting = false;
}

bool Popups::takeClosed() {
    bool c = d_->closedFlag;
    d_->closedFlag = false;
    return c;
}

void Popups::move(int x, int y) {
    if (d_->current) SetWindowPos(d_->current, HWND_TOPMOST, x, y, 0, 0, SWP_NOSIZE | SWP_NOACTIVATE);
}

void Popups::show(int kind) {
    const DWORD style = WS_CAPTION | WS_SYSMENU;  // FixedSingle, no min/max
    int w = 400, h = 400;
    const wchar_t* title = L"";
    if (kind == GOOSE_WIN_NOTEPAD) { w = 200; h = 150; title = L"Goose \"Not-epad\""; }
    if (kind == GOOSE_WIN_DONATE) {
        RECT r{0, 0, (int)(250.f * kDonateScale), (int)(300.f * kDonateScale)};
        AdjustWindowRectEx(&r, style, FALSE, WS_EX_TOPMOST);
        w = r.right - r.left; h = r.bottom - r.top;
    }

    auto* pd = new PopupData;
    pd->owner = d_;
    pd->kind = kind;

    if (kind == GOOSE_WIN_IMAGE) {
        std::wstring dir = d_->base + L"Assets\\Images\\Memes\\";
        std::vector<std::wstring> files;
        WIN32_FIND_DATAW fd;
        HANDLE f = FindFirstFileW((dir + L"*").c_str(), &fd);
        if (f != INVALID_HANDLE_VALUE) {
            do { if (!(fd.dwFileAttributes & FILE_ATTRIBUTE_DIRECTORY)) files.push_back(dir + fd.cFileName); }
            while (FindNextFileW(f, &fd));
            FindClose(f);
        }
        d_->deckImg.clear();  // directory may have changed
        int i = Impl::nextFrom(d_->deckImg, d_->deckImgPos, files.size(), d_->rng);
        if (i >= 0) {
            Gdiplus::Image* img = Gdiplus::Image::FromFile(files[i].c_str());
            if (img && img->GetLastStatus() == Gdiplus::Ok) pd->img = img; else delete img;
        }
    } else if (kind == GOOSE_WIN_DONATE) {
        Gdiplus::Image* img = Gdiplus::Image::FromFile((d_->base + L"Assets\\Images\\OtherGfx\\DonatePage.png").c_str());
        if (img && img->GetLastStatus() == Gdiplus::Ok) pd->img = img; else delete img;
    }

    // created far off-screen; the goose moves it into place on the next tick
    HWND hwnd = CreateWindowExW(WS_EX_TOPMOST, kClass, title, style, -10000, -10000, w, h,
                                nullptr, nullptr, d_->hi, nullptr);
    if (!hwnd) { delete pd->img; delete pd; return; }
    SetWindowLongPtrW(hwnd, GWLP_USERDATA, (LONG_PTR)pd);

    if (kind == GOOSE_WIN_NOTEPAD) {
        RECT rc; GetClientRect(hwnd, &rc);
        pd->edit = CreateWindowExW(WS_EX_CLIENTEDGE, L"EDIT", L"",
            WS_CHILD | WS_VISIBLE | ES_MULTILINE | ES_AUTOVSCROLL | ES_WANTRETURN,
            0, 0, rc.right, rc.bottom - 5, hwnd, nullptr, d_->hi, nullptr);
        pd->font = CreateFontW(-MulDiv(10, 96, 72), 0, 0, 0, FW_NORMAL, 0, 0, 0, DEFAULT_CHARSET,
                               OUT_DEFAULT_PRECIS, CLIP_DEFAULT_PRECIS, DEFAULT_QUALITY, DEFAULT_PITCH, L"Microsoft Sans Serif");
        SendMessageW(pd->edit, WM_SETFONT, (WPARAM)pd->font, TRUE);
        int pi = Impl::nextFrom(d_->deckText, d_->deckTextPos, sizeof kPhrases / sizeof *kPhrases, d_->rng);
        const wchar_t* txt = kPhrases[pi < 0 ? 0 : pi];
        SetWindowTextW(pd->edit, txt);
        int len = GetWindowTextLengthW(pd->edit);
        SendMessageW(pd->edit, EM_SETSEL, len, len);
        wchar_t sys[MAX_PATH];
        if (GetSystemDirectoryW(sys, MAX_PATH)) {
            HICON ic = ExtractIconW(d_->hi, (std::wstring(sys) + L"\\notepad.exe").c_str(), 0);
            if (ic > (HICON)1) {
                SendMessageW(hwnd, WM_SETICON, ICON_BIG, (LPARAM)ic);
                SendMessageW(hwnd, WM_SETICON, ICON_SMALL, (LPARAM)ic);
            }
        }
    }

    d_->windows.push_back(hwnd);
    d_->current = hwnd;
    ShowWindow(hwnd, SW_SHOWNOACTIVATE);
    UpdateWindow(hwnd);
}
