// SPDX-License-Identifier: GPL-2.0-or-later
#pragma once

#include "per_key_config.h"

// Постоянная память: 4 КБ данных и журнал на 12 КБ. Чем длиннее журнал, тем реже
// стирается сектор флеш-памяти. Размер отличается от заводского намеренно:
// старые данные не будут приняты за свои ни здесь, ни при откате.
#undef WEAR_LEVELING_BACKING_SIZE
#define WEAR_LEVELING_BACKING_SIZE 16384
#undef WEAR_LEVELING_LOGICAL_SIZE
#define WEAR_LEVELING_LOGICAL_SIZE 4096

#define VIA_EEPROM_CUSTOM_CONFIG_SIZE PER_KEY_STORAGE_SIZE
