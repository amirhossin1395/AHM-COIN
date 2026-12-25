#include "ahm_bytes.h"
#include <assert.h>
#include <stdint.h>
#include <string.h>
int main(void) {
    const uint8_t bytes[] = {0x00, 0x0f, 0xa5, 0xff};
    char out[9];
    uint64_t value = 0;
    assert(ahm_hex_encode(bytes, sizeof bytes, out, sizeof out) == 1);
    assert(strcmp(out, "000fa5ff") == 0);
    assert(ahm_hex_encode(bytes, sizeof bytes, out, 8) == 0);
    assert(ahm_checked_add_u64(40, 2, &value) == 1 && value == 42);
    assert(ahm_checked_add_u64(UINT64_MAX, 1, &value) == 0);
    assert(ahm_checked_add_u64(1, 1, NULL) == 0);
    return 0;
}
