#ifndef AHM_BYTES_H
#define AHM_BYTES_H
#include <stddef.h>
#include <stdint.h>
/* Bounded utility for diagnostics and tooling; never used for consensus. */
int ahm_hex_encode(const uint8_t *input, size_t input_len, char *output, size_t output_capacity);
int ahm_checked_add_u64(uint64_t left, uint64_t right, uint64_t *result);
#endif
