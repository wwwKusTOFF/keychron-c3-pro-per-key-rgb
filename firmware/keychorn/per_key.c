// SPDX-License-Identifier: GPL-2.0-or-later
#include "per_key.h"
#include <string.h>
#include "frames.h"
#include "reaction.h"

#define STORAGE_MAGIC 0xC3
#define REACTION_AT (1 + sizeof(per_key_rgb))
#define REACTION_MAGIC 0x52
#define HEAT_AT (REACTION_AT + 1 + REACTION_SIZE)
#define HEAT_MAGIC 0x48
#define FEATURES 3
#define HEADER 5 // команда, канал, номер значения, первый светодиод, количество

enum { CMD_SET = 0x07, CMD_GET = 0x08, CMD_SAVE = 0x09 };

uint8_t per_key_rgb[PER_KEY_LED_COUNT][3];

static bool bootloader_requested;

void per_key_load(void) {
    uint8_t magic = 0;
    per_key_storage_read(&magic, 0, 1);
    if (magic == STORAGE_MAGIC) {
        per_key_storage_read(&per_key_rgb[0][0], 1, sizeof(per_key_rgb));
    } else {
        memset(per_key_rgb, 0xFF, sizeof(per_key_rgb)); // первый запуск: всё белое
    }
    uint8_t raw[1 + REACTION_SIZE];
    per_key_storage_read(raw, REACTION_AT, sizeof(raw));
    if (magic == STORAGE_MAGIC && raw[0] == REACTION_MAGIC && reaction_valid(&raw[1])) {
        memcpy(reaction.raw, &raw[1], REACTION_SIZE);
    } else {
        memset(reaction.raw, 0, REACTION_SIZE);
    }
    uint8_t heat[1 + sizeof(heat_colors)];
    per_key_storage_read(heat, HEAT_AT, sizeof(heat));
    if (magic == STORAGE_MAGIC && heat[0] == HEAT_MAGIC) {
        memcpy(heat_colors, &heat[1], sizeof(heat_colors));
    } else {
        heat_colors_reset();
    }
    frames_load();
}

static void save(void) {
    const uint8_t magic = STORAGE_MAGIC;
    per_key_storage_write(&per_key_rgb[0][0], 1, sizeof(per_key_rgb));
    uint8_t raw[1 + REACTION_SIZE] = {REACTION_MAGIC};
    memcpy(&raw[1], reaction.raw, REACTION_SIZE);
    per_key_storage_write(raw, REACTION_AT, sizeof(raw));
    uint8_t heat[1 + sizeof(heat_colors)] = {HEAT_MAGIC};
    memcpy(&heat[1], heat_colors, sizeof(heat_colors));
    per_key_storage_write(heat, HEAT_AT, sizeof(heat));
    per_key_storage_write(&magic, 0, 1);
}

static bool colors(uint8_t *data, uint8_t length, bool set) {
    uint8_t  first = data[3], count = data[4];
    uint16_t bytes = (uint16_t)count * 3;
    if (count == 0 || (uint16_t)first + count > PER_KEY_LED_COUNT || HEADER + bytes > length) {
        return false;
    }
    if (set) {
        memcpy(per_key_rgb[first], &data[HEADER], bytes);
    } else {
        memcpy(&data[HEADER], per_key_rgb[first], bytes);
    }
    return true;
}

static uint32_t number(const uint8_t *data, uint8_t bytes) {
    uint32_t value = 0;
    while (bytes--) {
        value = value << 8 | data[bytes];
    }
    return value;
}

static bool get(uint8_t *data, uint8_t length) {
    switch (data[2]) {
        case PER_KEY_INFO:
            data[3] = 'K';
            data[4] = 'C';
            data[5] = PER_KEY_VERSION;
            data[6] = PER_KEY_LED_COUNT;
            data[7] = per_key_effect_id();
            data[8] = FEATURES;
            data[9] = per_key_frames_effect_id();
            return true;
        case PER_KEY_COLORS:
            return colors(data, length, false);
        case PER_KEY_REACTION:
            memcpy(&data[3], reaction.raw, REACTION_SIZE);
            return true;
        case PER_KEY_HEAT:
            memcpy(&data[3], heat_colors, sizeof(heat_colors));
            return true;
        case PER_KEY_FRAMES:
            data[3] = frames_state();
            data[4] = frames_count() & 0xFF;
            data[5] = frames_count() >> 8;
            data[6] = FRAMES_MAX & 0xFF;
            data[7] = FRAMES_MAX >> 8;
            return true;
        default:
            return false;
    }
}

static bool set(uint8_t *data, uint8_t length) {
    switch (data[2]) {
        case PER_KEY_COLORS:
            return colors(data, length, true);
        case PER_KEY_REACTION:
            if (!reaction_valid(&data[3])) {
                return false;
            }
            memcpy(reaction.raw, &data[3], REACTION_SIZE);
            return true;
        case PER_KEY_HEAT:
            memcpy(heat_colors, &data[3], sizeof(heat_colors));
            return true;
        case PER_KEY_FRAMES:
            if (memcmp(&data[3], "ERAS", 4) != 0) {
                return false;
            }
            frames_request_erase();
            return true;
        case PER_KEY_FRAMES_DATA:
            return data[7] <= length - 8 && frames_write(number(&data[3], 4), &data[8], data[7]);
        case PER_KEY_FRAMES_COMMIT:
            return frames_commit((uint16_t)number(&data[3], 2), number(&data[5], 4));
        case PER_KEY_BOOTLOADER:
            if (memcmp(&data[3], "BOOT", 4) != 0) {
                return false;
            }
            bootloader_requested = true; // переход после отправки ответа
            return true;
        default:
            return false;
    }
}

bool per_key_command(uint8_t *data, uint8_t length) {
    if (length < 3 + sizeof(heat_colors)) {
        return false;
    }
    switch (data[0]) {
        case CMD_SAVE:
            save();
            return true;
        case CMD_GET:
            return get(data, length);
        case CMD_SET:
            return set(data, length);
        default:
            return false;
    }
}

void per_key_task(void) {
    frames_task();
    if (bootloader_requested) {
        bootloader_requested = false;
        per_key_enter_bootloader();
    }
}
