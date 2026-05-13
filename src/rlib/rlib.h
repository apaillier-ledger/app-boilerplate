#pragma once

#include <stdbool.h>
#include <stdint.h>
#include <stddef.h>

/**
 * Postcard-encoded transaction summary.
 * Wire format: varint(amount) | varint(fee) | varint(nonce) | to[20]
 */
typedef struct {
    uint64_t amount;
    uint64_t fee;
    uint32_t nonce;
    uint8_t  to[20];
} tx_summary_t;

uint64_t crab_add(uint64_t a, uint64_t b);
uint64_t crab_mult(uint64_t a, uint64_t b);
bool     crab_decode_tx(const uint8_t *buf, size_t len, tx_summary_t *out);
