#include "ahm_bytes.h"
#include <limits.h>
static const char HEX[] = "0123456789abcdef";
int ahm_hex_encode(const uint8_t *input, size_t input_len, char *output, size_t output_capacity) {
    size_t i;
    if ((input == NULL && input_len != 0U) || output == NULL) return 0;
    if (input_len > (SIZE_MAX - 1U) / 2U || output_capacity < input_len * 2U + 1U) return 0;
    for (i = 0; i < input_len; ++i) {
        output[i * 2U] = HEX[(input[i] >> 4U) & 0x0fU];
        output[i * 2U + 1U] = HEX[input[i] & 0x0fU];
    }
    output[input_len * 2U] = '\0';
    return 1;
}
int ahm_checked_add_u64(uint64_t left, uint64_t right, uint64_t *result) {
    if (result == NULL || UINT64_MAX - left < right) return 0;
    *result = left + right;
    return 1;
}
