// SPDX-License-Identifier: GPL-2.0-or-later
// Свой цвет для каждого светодиода. Команды идут по каналу VIA №0.
#pragma once

#include <stdbool.h>
#include <stdint.h>
#include "per_key_config.h"

#define PER_KEY_VERSION 1

enum per_key_value_id {
    // Чтение: 'K', 'C', версия, число светодиодов, номер эффекта «свои цвета»,
    // возможности (бит 0: реакция и кадры, бит 1: цвета жара), номер эффекта «своя анимация».
    // Версия остаётся 1: старые программы продолжают работать, у старых прошивок здесь нули.
    PER_KEY_INFO = 0x01,
    // Чтение и запись: первый светодиод, количество (до 9), затем R, G, B на каждый.
    PER_KEY_COLORS = 0x02,
    // Чтение и запись: 8 байт настроек, см. reaction.h.
    PER_KEY_REACTION = 0x03,
    // Чтение: состояние (0 пусто, 1 готово, 2 стирается), кадров сейчас и всего (по 2 байта).
    // Запись с паролем "ERAS": стереть. Клавиатура замирает на секунду-другую.
    PER_KEY_FRAMES = 0x04,
    // Запись: смещение (4 байта), длина (до 24, кратна 4), данные.
    PER_KEY_FRAMES_DATA = 0x05,
    // Запись: число кадров (2 байта), сумма FNV-1a всех кадров (4 байта).
    PER_KEY_FRAMES_COMMIT = 0x06,
    // Чтение и запись: 5 цветов жара (R, G, B) от холодного до раскалённого.
    PER_KEY_HEAT = 0x07,
    // Запись с паролем "BOOT": перейти в загрузчик.
    PER_KEY_BOOTLOADER = 0x10,
};

extern uint8_t per_key_rgb[PER_KEY_LED_COUNT][3];

void per_key_load(void);
void per_key_task(void);
// Изменяет data на ответ. Возвращает false, если команда не распознана.
bool per_key_command(uint8_t *data, uint8_t length);

// Связь с прошивкой, в тестах подменяется.
uint8_t per_key_effect_id(void);
uint8_t per_key_frames_effect_id(void);
void    per_key_storage_read(uint8_t *buf, uint16_t offset, uint16_t length);
void    per_key_storage_write(const uint8_t *buf, uint16_t offset, uint16_t length);
void    per_key_enter_bootloader(void);
