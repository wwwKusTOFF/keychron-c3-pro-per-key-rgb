// SPDX-License-Identifier: GPL-2.0-or-later
#include "per_key.h"
#include <string.h>

#define STORAGE_MAGIC 0xC3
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
}

static void save(void) {
    const uint8_t magic = STORAGE_MAGIC;
    per_key_storage_write(&per_key_rgb[0][0], 1, sizeof(per_key_rgb));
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

bool per_key_command(uint8_t *data, uint8_t length) {
    if (length < 8) {
        return false;
    }
    switch (data[0]) {
        case CMD_SAVE:
            save();
            return true;
        case CMD_GET:
            if (data[2] == PER_KEY_INFO) {
                data[3] = 'K';
                data[4] = 'C';
                data[5] = PER_KEY_VERSION;
                data[6] = PER_KEY_LED_COUNT;
                data[7] = per_key_effect_id();
                return true;
            }
            return data[2] == PER_KEY_COLORS && colors(data, length, false);
        case CMD_SET:
            if (data[2] == PER_KEY_COLORS) {
                return colors(data, length, true);
            }
            if (data[2] == PER_KEY_BOOTLOADER && memcmp(&data[3], "BOOT", 4) == 0) {
                bootloader_requested = true; // переход после отправки ответа
                return true;
            }
            return false;
        default:
            return false;
    }
}

void per_key_task(void) {
    if (bootloader_requested) {
        bootloader_requested = false;
        per_key_enter_bootloader();
    }
}
