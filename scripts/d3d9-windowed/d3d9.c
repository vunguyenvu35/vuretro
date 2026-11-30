// A stand-in d3d9.dll for old Direct3D 9 games that ask for a full-screen mode (640x480 ...) that
// macOS does not have. It loads the real d3d9.dll of Wine and makes every device it creates a
// windowed one, so that Wine never changes the display mode (it would fail with "No matching mode
// found" and the game would then use a null device).
//
// Build: i686-w64-mingw32-gcc -shared -O2 -s -static-libgcc -Wl,--kill-at -o d3d9.dll d3d9.c

#include <windows.h>

// the start of D3DPRESENT_PARAMETERS, which is all that is touched
typedef struct {
    UINT BackBufferWidth, BackBufferHeight;
    DWORD BackBufferFormat;
    UINT BackBufferCount;
    DWORD MultiSampleType;
    DWORD MultiSampleQuality;
    DWORD SwapEffect;
    HWND hDeviceWindow;
    BOOL Windowed;
    BOOL EnableAutoDepthStencil;
    DWORD AutoDepthStencilFormat;
    DWORD Flags;
    UINT FullScreen_RefreshRateInHz;
    UINT PresentationInterval;
} PP;

#define D3DSWAPEFFECT_DISCARD 1
#define D3DSWAPEFFECT_FLIP 2
#define VT_CREATEDEVICE 16
#define VT_RESET 16

typedef HRESULT(WINAPI *CreateDevice_t)(void *, UINT, DWORD, HWND, DWORD, PP *, void **);
typedef HRESULT(WINAPI *Reset_t)(void *, PP *);

static CreateDevice_t real_create;
static Reset_t real_reset;
static int device_hooked;

static void windowed(PP *pp) {
    if (!pp)
        return;
    pp->Windowed = TRUE;
    pp->FullScreen_RefreshRateInHz = 0;
    if (pp->SwapEffect == D3DSWAPEFFECT_FLIP)
        pp->SwapEffect = D3DSWAPEFFECT_DISCARD;
}

static void patch(void **slot, void *fn) {
    DWORD old;
    if (VirtualProtect(slot, sizeof(void *), PAGE_READWRITE, &old)) {
        *slot = fn;
        VirtualProtect(slot, sizeof(void *), old, &old);
    }
}

static HRESULT WINAPI my_reset(void *dev, PP *pp) {
    windowed(pp);
    return real_reset(dev, pp);
}

static HRESULT WINAPI my_create(void *d3d, UINT adapter, DWORD type, HWND focus, DWORD flags,
                                PP *pp, void **dev) {
    windowed(pp);
    HRESULT hr = real_create(d3d, adapter, type, focus, flags, pp, dev);
    if (SUCCEEDED(hr) && dev && *dev && !device_hooked) {
        void **vt = *(void ***)*dev;
        real_reset = (Reset_t)vt[VT_RESET];
        patch(&vt[VT_RESET], (void *)my_reset);
        device_hooked = 1;
    }
    return hr;
}

typedef void *(WINAPI *Create9_t)(UINT);

void *WINAPI Direct3DCreate9(UINT version) {
    static Create9_t real;
    if (!real) {
        char path[MAX_PATH + 16];
        UINT n = GetSystemDirectoryA(path, MAX_PATH);
        lstrcpyA(path + n, "\\d3d9.dll");
        HMODULE m = LoadLibraryA(path);
        if (!m)
            return NULL;
        real = (Create9_t)GetProcAddress(m, "Direct3DCreate9");
        if (!real)
            return NULL;
    }
    void *d3d = real(version);
    if (d3d && !real_create) {
        void **vt = *(void ***)d3d;
        real_create = (CreateDevice_t)vt[VT_CREATEDEVICE];
        patch(&vt[VT_CREATEDEVICE], (void *)my_create);
    }
    return d3d;
}

BOOL WINAPI DllMain(HINSTANCE h, DWORD reason, LPVOID r) {
    (void)r;
    if (reason == DLL_PROCESS_ATTACH)
        DisableThreadLibraryCalls(h);
    return TRUE;
}
