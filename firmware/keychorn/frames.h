// SPDX-License-Identifier: GPL-2.0-or-later
// Своя анимация из кадров. Лежит в последнем секторе флеш-памяти, 128 КБ.
#pragma once

#include <stdbool.h>
#include <stdint.h>
#include "per_key_config.h"

#define FRAMES_AREA 0x20000u
#define FRAMES_HEADER 16u

// Все числа от младшего байта к старшему.
typedef struct {
    uint16_t ms;     // длительность, не ноль
    uint8_t  smooth; // 1: плавно перейти в следующий кадр
    uint8_t  zero;
    uint8_t  rgb[PER_KEY_LED_COUNT][3];
    uint8_t  pad[3];
} frame_t;

_Static_assert(sizeof(frame_t) == 304, "размер кадра");

#define FRAMES_MAX ((FRAMES_AREA - FRAMES_HEADER) / sizeof(frame_t))

typedef enum { FRAMES_EMPTY, FRAMES_READY, FRAMES_BUSY } frames_state_t;

void           frames_load(void);
frames_state_t frames_state(void);
uint16_t       frames_count(void);
// Стирание занимает секунды, поэтому выполняется в frames_task, уже после ответа.
void frames_request_erase(void);
void frames_task(void);
// Пишет только в стёртую область. Последним вызывается frames_commit.
bool frames_write(uint32_t offset, const uint8_t *data, uint8_t length);
bool frames_commit(uint16_t count, uint32_t checksum);
// Выбирает кадр для этого момента. Возвращает false, если анимации нет.
bool frames_seek(uint32_t now);
void frames_color(uint8_t led, uint8_t rgb[3]);

// Связь с прошивкой, в тестах подменяется. Смещения считаются от начала сектора.
const uint8_t *frames_flash(void);
bool           frames_flash_erase(void);
bool           frames_flash_write(uint32_t offset, const uint8_t *data, uint32_t length);
