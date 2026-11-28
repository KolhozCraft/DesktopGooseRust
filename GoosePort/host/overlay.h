#pragma once
#include <windows.h>
#include <d2d1.h>
#include <dwrite.h>
#include "goose.h"

// Work-area sized, click-through, always-on-top overlay. Drawn aliased (no anti-aliasing)
// like the original's GDI+ output, so it keeps the same chunky look.
class Overlay {
public:
    ~Overlay();
    bool init(HINSTANCE hi);
    void render(const GooseFrame& f);
    void keepOnTop();
    void focus();
    int width() const { return w_; }
    int height() const { return h_; }

private:
    void drawQuitBar(const GooseDrawCmd& c);

    HWND hwnd_ = nullptr;
    HDC memDC_ = nullptr;
    HBITMAP dib_ = nullptr;
    int w_ = 0, h_ = 0;
    ID2D1Factory* factory_ = nullptr;
    ID2D1DCRenderTarget* rt_ = nullptr;
    ID2D1SolidColorBrush* brush_ = nullptr;
    ID2D1StrokeStyle* round_ = nullptr;
    ID2D1Bitmap* shadowBmp_ = nullptr;
    ID2D1BitmapBrush* shadowBrush_ = nullptr;
    IDWriteFactory* dwrite_ = nullptr;
    IDWriteTextFormat* textFmt_ = nullptr;
    IDWriteTextLayout* drawLayout_ = nullptr;
    float textW_ = 0, textH_ = 0;
};
