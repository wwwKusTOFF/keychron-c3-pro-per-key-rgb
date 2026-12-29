// SPDX-License-Identifier: GPL-2.0-or-later
#include "frames.h"
#include <string.h>

typedef struct {
    uint8_t  magic[4];
    uint16_t count, zero;
    uint32_t checksum, pad;
} header_t;

_Static_assert(sizeof(header_t) == FRAMES_HEADER, "размер заголовка");

static const uint8_t MAGIC[4] = {'K', 'C', 'A', '1'};

static bool           erase_requested;
static uint16_t       ready; // сколько кадров можно играть
static uint32_t       total;
static const frame_t *from, *to;
static uint8_t        mix;

static const frame_t *frame(uint16_t i) {
    return (const frame_t *)(frames_flash() + FRAMES_HEADER) + i;
}

static bool check(uint16_t n, uint32_t checksum) {
    if (n == 0 || n > FRAMES_MAX) {
        return false;
    }
    uint32_t       hash  = 2166136261u; // FNV-1a
    const uint8_t *bytes = (const uint8_t *)frame(0);
    for (uint32_t i = 0; i < n * sizeof(frame_t); i++) {
        hash = (hash ^ bytes[i]) * 16777619u;
    }
    if (hash != checksum) {
        return false;
    }
    for (uint16_t i = 0; i < n; i++) {
        if (frame(i)->ms == 0) {
            return false;
        }
    }
    return true;
}

void frames_load(void) {
    const header_t *header = (const header_t *)frames_flash();
    ready                  = 0;
    total                  = 0;
    if (memcmp(header->magic, MAGIC, sizeof(MAGIC)) == 0 && check(header->count, header->checksum)) {
        ready = header->count;
        for (uint16_t i = 0; i < ready; i++) {
            total += frame(i)->ms;
        }
    }
}

frames_state_t frames_state(void) {
    return erase_requested ? FRAMES_BUSY : ready ? FRAMES_READY : FRAMES_EMPTY;
}

uint16_t frames_count(void) {
    return ready;
}

void frames_request_erase(void) {
    erase_requested = true;
    ready           = 0;
}

void frames_task(void) {
    if (erase_requested) {
        frames_flash_erase();
        erase_requested = false;
    }
}

bool frames_write(uint32_t offset, const uint8_t *data, uint8_t length) {
    if (frames_state() != FRAMES_EMPTY || length == 0 || length % 4 || offset % 4) {
        return false;
    }
    if (offset < FRAMES_HEADER || offset > FRAMES_AREA - length) {
        return false;
    }
    return frames_flash_write(offset, data, length) && memcmp(frames_flash() + offset, data, length) == 0;
}

bool frames_commit(uint16_t n, uint32_t checksum) {
    if (frames_state() != FRAMES_EMPTY || !check(n, checksum)) {
        return false;
    }
    header_t header = {.count = n, .checksum = checksum};
    memcpy(header.magic, MAGIC, sizeof(MAGIC));
    if (!frames_flash_write(0, (const uint8_t *)&header, sizeof(header))) {
        return false;
    }
    frames_load();
    return ready == n;
}

bool frames_seek(uint32_t now) {
    if (frames_state() != FRAMES_READY) {
        return false;
    }
    uint32_t left = now % total;
    uint16_t i    = 0;
    while (left >= frame(i)->ms) {
        left -= frame(i++)->ms;
    }
    from = frame(i);
    to   = frame((i + 1) % ready);
    mix  = from->smooth ? (uint8_t)(left * 255 / from->ms) : 0;
    return true;
}

void frames_color(uint8_t led, uint8_t rgb[3]) {
    for (uint8_t i = 0; i < 3; i++) {
        rgb[i] = ((uint32_t)from->rgb[led][i] * (255 - mix) + (uint32_t)to->rgb[led][i] * mix) / 255;
    }
}
