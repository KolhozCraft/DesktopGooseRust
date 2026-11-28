#pragma once
#include <windows.h>
#include <mmsystem.h>
#include <random>
#include <string>
#include "goose.h"

// Same sound behaviour as the original Sound.cs:
//  - honk/bite share ONE mp3 player (a new one cuts off the previous), honk vol 0.8, bite vol 0.07
//  - mud squelch has its own player; pat = one of 3 wavs; optional looping music at 0.5
class Audio {
public:
    explicit Audio(std::wstring baseDir) : base_(std::move(baseDir) + L"\\"), rng_(std::random_device{}()) {
        mci(L"open \"" + honk(0) + L"\" type MPEGVideo alias honkPlayer");
        mci(L"open \"" + base_ + L"Assets\\Sound\\NotEmbedded\\MudSquith.mp3\" type MPEGVideo alias assortedEnvironment");
        std::wstring music = base_ + L"Assets\\Sound\\Music\\Music.mp3";
        if (GetFileAttributesW(music.c_str()) != INVALID_FILE_ATTRIBUTES) {
            mci(L"open \"" + music + L"\" type MPEGVideo alias musicPlayer");
            mci(L"setaudio musicPlayer volume to 500");
            mci(L"play musicPlayer REPEAT");
        }
    }

    void play(int snd) {
        switch (snd) {
        case GOOSE_SND_HONK:
            swapFile(honk(rng_() % 4), 800);
            break;
        case GOOSE_SND_BITE:
            swapFile(base_ + L"Assets\\Sound\\NotEmbedded\\BITE.mp3", 70);
            break;
        case GOOSE_SND_MUD:
            mci(L"seek assortedEnvironment to start");
            mci(L"play assortedEnvironment");
            break;
        case GOOSE_SND_PAT: {
            std::wstring f = base_ + L"Assets\\Sound\\Pat" + std::to_wstring(1 + rng_() % 3) + L".wav";
            PlaySoundW(f.c_str(), nullptr, SND_FILENAME | SND_ASYNC | SND_NODEFAULT);
            break;
        }
        }
    }

private:
    std::wstring honk(unsigned i) const {
        return base_ + L"Assets\\Sound\\NotEmbedded\\Honk" + std::to_wstring(1 + i) + L".mp3";
    }
    void swapFile(const std::wstring& file, int volume) {
        mci(L"stop honkPlayer");
        mci(L"close honkPlayer");
        mci(L"open \"" + file + L"\" type MPEGVideo alias honkPlayer");
        mci(L"setaudio honkPlayer volume to " + std::to_wstring(volume));
        mci(L"play honkPlayer");
    }
    static void mci(const std::wstring& cmd) { mciSendStringW(cmd.c_str(), nullptr, 0, nullptr); }

    std::wstring base_;
    std::mt19937 rng_;
};
