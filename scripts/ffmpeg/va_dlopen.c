/* libva loaded when it is first asked for, so a Linux build that can use VA-API still starts where
 * no libva is installed. build-ffmpeg.sh puts this in libavutil.a; FFmpeg calls these as libva's
 * own. Everything it calls is here: one that is missing fails Vector's link. */
#include <dlfcn.h>
#include <pthread.h>
#include <va/va.h>
#include <va/va_drm.h>

static void *va, *va_drm;

static void load(void) {
    va = dlopen("libva.so.2", RTLD_NOW | RTLD_LOCAL);
    if (va) va_drm = dlopen("libva-drm.so.2", RTLD_NOW | RTLD_LOCAL);
}

static void *find(int drm, const char *name) {
    static pthread_once_t once = PTHREAD_ONCE_INIT;
    pthread_once(&once, load);
    void *lib = drm ? va_drm : va;
    return lib ? dlsym(lib, name) : 0;
}

/* Threads may race to fill `fn_`, all with the same address. */
#define FORWARD(lib, ret, name, params, args, missing)                                      \
    __attribute__((visibility("hidden"))) ret name params {                                 \
        static void *fn_;                                                                   \
        void *at_ = __atomic_load_n(&fn_, __ATOMIC_RELAXED);                                \
        if (!at_ && (at_ = find(lib, #name))) __atomic_store_n(&fn_, at_, __ATOMIC_RELAXED); \
        if (!at_) return missing;                                                           \
        return ((ret(*) params)at_)args;                                                    \
    }
#define VA(name, params, args) FORWARD(0, VAStatus, name, params, args, VA_STATUS_ERROR_UNIMPLEMENTED)

FORWARD(1, VADisplay, vaGetDisplayDRM, (int fd), (fd), 0)
FORWARD(0, const char *, vaErrorStr, (VAStatus s), (s), "libva is not installed")
FORWARD(0, const char *, vaProfileStr, (VAProfile p), (p), "?")
FORWARD(0, const char *, vaEntrypointStr, (VAEntrypoint e), (e), "?")
FORWARD(0, const char *, vaQueryVendorString, (VADisplay d), (d), 0)
FORWARD(0, int, vaMaxNumProfiles, (VADisplay d), (d), 0)
FORWARD(0, int, vaMaxNumEntrypoints, (VADisplay d), (d), 0)
FORWARD(0, int, vaMaxNumImageFormats, (VADisplay d), (d), 0)
FORWARD(0, VAMessageCallback, vaSetErrorCallback, (VADisplay d, VAMessageCallback c, void *u), (d, c, u), 0)
FORWARD(0, VAMessageCallback, vaSetInfoCallback, (VADisplay d, VAMessageCallback c, void *u), (d, c, u), 0)

VA(vaInitialize, (VADisplay d, int *major, int *minor), (d, major, minor))
VA(vaTerminate, (VADisplay d), (d))
VA(vaSetDriverName, (VADisplay d, char *name), (d, name))
VA(vaQueryConfigProfiles, (VADisplay d, VAProfile *list, int *n), (d, list, n))
VA(vaQueryConfigEntrypoints, (VADisplay d, VAProfile p, VAEntrypoint *list, int *n), (d, p, list, n))
VA(vaGetConfigAttributes, (VADisplay d, VAProfile p, VAEntrypoint e, VAConfigAttrib *list, int n), (d, p, e, list, n))
VA(vaCreateConfig, (VADisplay d, VAProfile p, VAEntrypoint e, VAConfigAttrib *list, int n, VAConfigID *id), (d, p, e, list, n, id))
VA(vaDestroyConfig, (VADisplay d, VAConfigID id), (d, id))
VA(vaCreateSurfaces, (VADisplay d, unsigned f, unsigned w, unsigned h, VASurfaceID *s, unsigned n, VASurfaceAttrib *a, unsigned na), (d, f, w, h, s, n, a, na))
VA(vaDestroySurfaces, (VADisplay d, VASurfaceID *s, int n), (d, s, n))
VA(vaQuerySurfaceAttributes, (VADisplay d, VAConfigID c, VASurfaceAttrib *a, unsigned *n), (d, c, a, n))
VA(vaCreateContext, (VADisplay d, VAConfigID c, int w, int h, int flag, VASurfaceID *t, int n, VAContextID *id), (d, c, w, h, flag, t, n, id))
VA(vaDestroyContext, (VADisplay d, VAContextID id), (d, id))
VA(vaCreateBuffer, (VADisplay d, VAContextID c, VABufferType t, unsigned size, unsigned n, void *data, VABufferID *id), (d, c, t, size, n, data, id))
VA(vaDestroyBuffer, (VADisplay d, VABufferID id), (d, id))
VA(vaMapBuffer, (VADisplay d, VABufferID id, void **p), (d, id, p))
VA(vaUnmapBuffer, (VADisplay d, VABufferID id), (d, id))
VA(vaBeginPicture, (VADisplay d, VAContextID c, VASurfaceID t), (d, c, t))
VA(vaRenderPicture, (VADisplay d, VAContextID c, VABufferID *b, int n), (d, c, b, n))
VA(vaEndPicture, (VADisplay d, VAContextID c), (d, c))
VA(vaSyncSurface, (VADisplay d, VASurfaceID s), (d, s))
VA(vaSyncBuffer, (VADisplay d, VABufferID b, uint64_t ns), (d, b, ns))
VA(vaQueryImageFormats, (VADisplay d, VAImageFormat *list, int *n), (d, list, n))
VA(vaCreateImage, (VADisplay d, VAImageFormat *f, int w, int h, VAImage *i), (d, f, w, h, i))
VA(vaDeriveImage, (VADisplay d, VASurfaceID s, VAImage *i), (d, s, i))
VA(vaDestroyImage, (VADisplay d, VAImageID i), (d, i))
VA(vaGetImage, (VADisplay d, VASurfaceID s, int x, int y, unsigned w, unsigned h, VAImageID i), (d, s, x, y, w, h, i))
VA(vaPutImage, (VADisplay d, VASurfaceID s, VAImageID i, int sx, int sy, unsigned sw, unsigned sh, int dx, int dy, unsigned dw, unsigned dh), (d, s, i, sx, sy, sw, sh, dx, dy, dw, dh))
