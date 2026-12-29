// SPDX-License-Identifier: GPL-2.0-or-later
// Свой цвет для каждого светодиода. Команды идут по каналу VIA №0.
#pragma once

#include <stdbool.h>
#include <stdint.h>
#include "per_key_config.h"

#define PER_KEY_VERSION 1

enum per_key_value_id {
    // Чтение: 'K', 'C', версия, число светодиодов, номер эффекта «свои цвета».
    PER_KEY_INFO = 0x01,
    // Чтение и запись: первый светодиод, количество (до 9), затем R, G, B на каждый.
    PER_KEY_COLORS = 0x02,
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
void    per_key_storage_read(uint8_t *buf, uint16_t offset, uint16_t length);
void    per_key_storage_write(const uint8_t *buf, uint16_t offset, uint16_t length);
void    per_key_enter_bootloader(void);
