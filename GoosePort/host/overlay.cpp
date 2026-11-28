#include "overlay.h"
#include <dxgiformat.h>

static LRESULT CALLBACK WndProc(HWND h, UINT m, WPARAM w, LPARAM l) {
    if (m == WM_DESTROY) { PostQuitMessage(0); return 0; }
    return DefWindowProcW(h, m, w, l);
}

bool Overlay::init(HINSTANCE hi) {
    // original: mainForm.Size = Screen.PrimaryScreen.WorkingArea.Size at (0,0)
    RECT wa{};
    SystemParametersInfoW(SPI_GETWORKAREA, 0, &wa, 0);
    w_ = wa.right - wa.left;
    h_ = wa.bottom - wa.top;

    WNDCLASSEXW wc{};
    wc.cbSize = sizeof wc;
    wc.lpfnWndProc = WndProc;
    wc.hInstance = hi;
    wc.lpszClassName = L"GooseOverlay";
    wc.hCursor = LoadCursorW(nullptr, MAKEINTRESOURCEW(32512));
    RegisterClassExW(&wc);

    // LAYERED + TRANSPARENT = clicks fall through; TOOLWINDOW = no taskbar button.
    // Activatable on purpose: the goose calls SetForegroundWindow so Cursor.Clip sticks.
    hwnd_ = CreateWindowExW(WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOPMOST | WS_EX_TOOLWINDOW,
        wc.lpszClassName, L"Goose", WS_POPUP, 0, 0, w_, h_, nullptr, nullptr, hi, nullptr);
    if (!hwnd_) return false;

    HDC scr = GetDC(nullptr);
    memDC_ = CreateCompatibleDC(scr);
    ReleaseDC(nullptr, scr);

    BITMAPINFO bi{};
    bi.bmiHeader.biSize = sizeof(BITMAPINFOHEADER);
    bi.bmiHeader.biWidth = w_;
    bi.bmiHeader.biHeight = -h_;  // top-down
    bi.bmiHeader.biPlanes = 1;
    bi.bmiHeader.biBitCount = 32;
    bi.bmiHeader.biCompression = BI_RGB;
    void* bits = nullptr;
    dib_ = CreateDIBSection(memDC_, &bi, DIB_RGB_COLORS, &bits, nullptr, 0);
    if (!dib_) return false;
    SelectObject(memDC_, dib_);

    if (FAILED(D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, &factory_))) return false;
    D2D1_RENDER_TARGET_PROPERTIES props = D2D1::RenderTargetProperties(
        D2D1_RENDER_TARGET_TYPE_DEFAULT,
        D2D1::PixelFormat(DXGI_FORMAT_B8G8R8A8_UNORM, D2D1_ALPHA_MODE_PREMULTIPLIED),
        96.f, 96.f, D2D1_RENDER_TARGET_USAGE_GDI_COMPATIBLE);
    if (FAILED(factory_->CreateDCRenderTarget(&props, &rt_))) return false;
    rt_->SetAntialiasMode(D2D1_ANTIALIAS_MODE_ALIASED);
    rt_->SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE);
    rt_->CreateSolidColorBrush(D2D1::ColorF(1, 1, 1, 1), &brush_);
    factory_->CreateStrokeStyle(
        D2D1::StrokeStyleProperties(D2D1_CAP_STYLE_ROUND, D2D1_CAP_STYLE_ROUND, D2D1_CAP_STYLE_ROUND),
        nullptr, 0, &round_);

    // Shadow = the original's 2x2 TextureBrush: only pixel (0,1) is DarkGray, the rest transparent.
    const UINT32 tile[4] = {0x00000000, 0x00000000, 0xFFA9A9A9, 0x00000000};  // (0,0) (1,0) / (0,1) (1,1)
    if (SUCCEEDED(rt_->CreateBitmap(D2D1::SizeU(2, 2), tile, 8,
            D2D1::BitmapProperties(D2D1::PixelFormat(DXGI_FORMAT_B8G8R8A8_UNORM, D2D1_ALPHA_MODE_PREMULTIPLIED)),
            &shadowBmp_))) {
        rt_->CreateBitmapBrush(shadowBmp_,
            D2D1::BitmapBrushProperties(D2D1_EXTEND_MODE_WRAP, D2D1_EXTEND_MODE_WRAP, D2D1_BITMAP_INTERPOLATION_MODE_NEAREST_NEIGHBOR),
            &shadowBrush_);
    }

    // "Continue holding ESC..." bar text: Arial Bold 12pt (= 16 px)
    if (SUCCEEDED(DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED, __uuidof(IDWriteFactory), (IUnknown**)&dwrite_))) {
        dwrite_->CreateTextFormat(L"Arial", nullptr, DWRITE_FONT_WEIGHT_BOLD, DWRITE_FONT_STYLE_NORMAL,
                                  DWRITE_FONT_STRETCH_NORMAL, 16.f, L"en-us", &textFmt_);
        if (textFmt_) {
            textFmt_->SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP);
            const wchar_t* measure = L"Continue Holding ESC to evict goose";   // sic (original measures this string)
            const wchar_t* shown = L"Continue holding ESC to evict goose";
            IDWriteTextLayout* m = nullptr;
            if (SUCCEEDED(dwrite_->CreateTextLayout(measure, (UINT32)wcslen(measure), textFmt_, 4096.f, 256.f, &m))) {
                DWRITE_TEXT_METRICS tm{};
                m->GetMetrics(&tm);
                textW_ = tm.widthIncludingTrailingWhitespace;
                textH_ = tm.height;
                m->Release();
            }
            dwrite_->CreateTextLayout(shown, (UINT32)wcslen(shown), textFmt_, 4096.f, 256.f, &drawLayout_);
        }
    }

    ShowWindow(hwnd_, SW_SHOW);
    return true;
}

Overlay::~Overlay() {
    if (drawLayout_) drawLayout_->Release();
    if (textFmt_) textFmt_->Release();
    if (dwrite_) dwrite_->Release();
    if (shadowBrush_) shadowBrush_->Release();
    if (shadowBmp_) shadowBmp_->Release();
    if (round_) round_->Release();
    if (brush_) brush_->Release();
    if (rt_) rt_->Release();
    if (factory_) factory_->Release();
    if (dib_) DeleteObject(dib_);
    if (memDC_) DeleteDC(memDC_);
    if (hwnd_) DestroyWindow(hwnd_);
}

void Overlay::keepOnTop() {
    SetWindowPos(hwnd_, HWND_TOPMOST, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
}

void Overlay::focus() { SetForegroundWindow(hwnd_); }

static D2D1_COLOR_F color(uint32_t argb) {
    return D2D1::ColorF(((argb >> 16) & 255) / 255.f, ((argb >> 8) & 255) / 255.f,
                        (argb & 255) / 255.f, ((argb >> 24) & 255) / 255.f);
}

void Overlay::drawQuitBar(const GooseDrawCmd& c) {
    const float y = c.a.y, prog = c.b.x, alpha = c.width;
    const float bw = textW_ + 10.f, bh = textH_ + 10.f;
    brush_->SetColor(color(0xFFADD8E6));  // LightBlue
    rt_->FillRectangle(D2D1::RectF(5.f, y - 5.f, 5.f + bw, y - 5.f + bh), brush_);
    brush_->SetColor(color(0xFFFFB6C1));  // LightPink
    rt_->FillRectangle(D2D1::RectF(5.f, y - 5.f, 5.f + bw * prog, y - 5.f + bh), brush_);
    int v = (int)(256.f * alpha);
    if (v > 255) v = 255;
    brush_->SetColor(D2D1::ColorF(v / 255.f, v / 255.f, v / 255.f, 1.f));
    if (drawLayout_) rt_->DrawTextLayout(D2D1::Point2F(10.f, y), drawLayout_, brush_);
}

void Overlay::render(const GooseFrame& f) {
    RECT rc{0, 0, w_, h_};
    rt_->BindDC(memDC_, &rc);
    rt_->BeginDraw();
    rt_->Clear(D2D1::ColorF(0, 0, 0, 0));
    for (size_t i = 0; i < f.n_cmds; ++i) {
        const GooseDrawCmd& c = f.cmds[i];
        switch (c.kind) {
        case GOOSE_DRAW_ELLIPSE:
            brush_->SetColor(color(c.argb));
            rt_->FillEllipse(D2D1::Ellipse(D2D1::Point2F(c.a.x, c.a.y), c.b.x, c.b.y), brush_);
            break;
        case GOOSE_DRAW_LINE:
            brush_->SetColor(color(c.argb));
            rt_->DrawLine(D2D1::Point2F(c.a.x, c.a.y), D2D1::Point2F(c.b.x, c.b.y), brush_, c.width, round_);
            break;
        case GOOSE_DRAW_RECT:
            brush_->SetColor(color(c.argb));
            rt_->FillRectangle(D2D1::RectF(c.a.x, c.a.y, c.a.x + c.b.x, c.a.y + c.b.y), brush_);
            break;
        case GOOSE_DRAW_SHADOW:
            if (shadowBrush_)
                rt_->FillEllipse(D2D1::Ellipse(D2D1::Point2F(c.a.x, c.a.y), c.b.x, c.b.y), shadowBrush_);
            break;
        case GOOSE_DRAW_QUIT_BAR:
            drawQuitBar(c);
            break;
        }
    }
    rt_->EndDraw();

    POINT src{0, 0}, dst{0, 0};
    SIZE sz{w_, h_};
    BLENDFUNCTION bf{AC_SRC_OVER, 0, 255, AC_SRC_ALPHA};
    UpdateLayeredWindow(hwnd_, nullptr, &dst, &sz, memDC_, &src, 0, &bf, ULW_ALPHA);
}
