// SPDX-License-Identifier: GPL-2.0-or-later
// Реакция подсветки на нажатие. Та же формула повторена в программе для просмотра
// (crates/app/src/reaction.rs), одинаковые примеры проверяются в обоих тестах.
#pragma once

#include <stdbool.h>
#include <stdint.h>
#include "per_key_config.h"

enum reaction_kind {
    REACTION_NONE,
    REACTION_FLASH, // только нажатая клавиша
    REACTION_WAVE,  // кольцо расходится от клавиши
    REACTION_GLOW,  // сразу загорается всё вокруг
    REACTION_ROW,   // разбегается по ряду в обе стороны
    REACTION_HEAT,  // частые нажатия раскаляют клавишу, тепло идёт к соседним
    REACTION_KINDS,
};

typedef union {
    struct {
        uint8_t kind, random, rgb[3], speed, range, fade;
    };
    uint8_t raw[REACTION_SIZE];
} reaction_t;

_Static_assert(sizeof(reaction_t) == REACTION_SIZE, "размер настроек реакции");

extern reaction_t reaction;
extern uint8_t    heat_colors[HEAT_COLORS][3];

void heat_colors_reset(void);

bool reaction_valid(const uint8_t *raw);
// Сила 0–255 через `time` мс после нажатия на расстоянии dx, dy (ширина клавиши равна 10).
uint8_t reaction_amount(const reaction_t *r, int16_t dx, int16_t dy, uint32_t time);
void    reaction_hue(uint8_t hue, uint8_t rgb[3]);
// Нагрев 0–65535: от первого из heat_colors до последнего.
void    reaction_heat_color(uint16_t heat, uint8_t rgb[3]);
void    reaction_press(uint8_t led, uint32_t now);
// Накладывает на цвет светодиода все недавние нажатия.
void reaction_apply(uint8_t led, uint32_t now, uint8_t rgb[3]);

// Связь с прошивкой, в тестах подменяется.
void reaction_point(uint8_t led, int16_t *x, int16_t *y);
