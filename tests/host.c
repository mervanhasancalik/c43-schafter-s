/* A stand-in host: loads the built .so, records what it overrides, and checks each override
 * against c43-mod.dat. Usage: host MOD.so TITLE_DIR DATA_DIR MOD_DIR TIMESTAMP [refuse-after] */
#include "../vendor/pengvin-mod/include/pengvin_mod.h"
#include <dlfcn.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
static int live, total, refuse = -1; static unsigned long long bytes;
static void on_log(uintptr_t c, uint8_t l, pengvin_utf8_t m) { (void)c; printf("log%u: %.*s\n", l, (int)m.len, (const char *)m.data); }
static void on_toast(uintptr_t c, pengvin_utf8_t m, uint32_t ms) { (void)c; printf("toast %ums: %.*s\n", ms, (int)m.len, (const char *)m.data); }
static uint64_t reg(uintptr_t c, pengvin_utf8_t p, uint64_t off, const uint8_t *d, size_t n) {
    (void)c; (void)off; (void)d;
    if (p.len != 10 || memcmp(p.data, "levels.rpf", 10)) abort();
    if (total == refuse) return 0;
    live++; bytes += n; return (uint64_t)++total;
}
static bool unreg(uintptr_t c, uint64_t h) { (void)c; (void)h; live--; return true; }
static pengvin_utf8_t s(const char *t) { pengvin_utf8_t u; memset(&u, 0, sizeof u); u.data = (const void *)t; u.len = strlen(t); return u; }
int main(int n, char **a) {
    if (n < 6) return 2;
    if (n > 6) refuse = atoi(a[6]);
    void *lib = dlopen(a[1], RTLD_NOW | RTLD_LOCAL);
    if (!lib) { puts(dlerror()); return 1; }
    bool (*entry)(const pengvin_host_api_t *, pengvin_mod_callbacks_t *);
    *(void **)&entry = dlsym(lib, "pengvin_mod_entry");
    static pengvin_host_api_t h; static pengvin_mod_callbacks_t cb;
    h.abi_version = PENGVIN_MOD_ABI_VERSION; h.size = sizeof h; h.title_timestamp = (uint32_t)strtoul(a[5], 0, 0);
    h.mod_id = s("c43-schafter-s"); h.title_dir = s(a[2]); h.data_dir = s(a[3]); h.mod_dir = s(a[4]);
    h.log = on_log; h.toast = on_toast; h.world.register_vfs_override = reg; h.world.unregister_vfs_override = unreg;
    cb.size = sizeof cb;
    bool ok = entry(&h, &cb);
    if (ok && cb.tick) { cb.tick(cb.user, 1, 0.016, false); cb.tick(cb.user, 2, 0.016, true); cb.tick(cb.user, 3, 0.016, true); }
    printf("entry=%d live=%d bytes=%llu\n", ok, live, bytes);
    if (ok && cb.shutdown) cb.shutdown(cb.user);
    return 0;
}
