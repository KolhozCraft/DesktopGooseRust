#pragma once
#include <windows.h>
#include <string>
#include <vector>

// The windows the goose drags onto the screen: meme image, "Not-epad", donate page.
class Popups {
public:
    Popups(HINSTANCE hi, std::wstring baseDir);
    ~Popups();
    void show(int kind);          // GOOSE_WIN_*
    void move(int x, int y);      // most recently shown window, topmost
    bool takeClosed();            // true once if the user closed a popup since the last call
    void closeAll();

private:
    struct Impl;
    Impl* d_;
};
