// SPDX-License-Identifier: GPL-2.0-or-later
#pragma once

#define PER_KEY_LED_COUNT 99
// Настройки реакции на нажатие: вид, случайный цвет, R, G, B, скорость, дальность, затухание.
#define REACTION_SIZE 8
// Байт-метка и по 3 байта (R, G, B) на светодиод, затем метка и настройки реакции.
#define PER_KEY_STORAGE_SIZE (1 + PER_KEY_LED_COUNT * 3 + 1 + REACTION_SIZE)
