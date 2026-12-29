/* Copyright 2024 @ Keychron (https://www.keychron.com)
 *
 * This program is free software: you can redistribute it and/or modify
 * it under the terms of the GNU General Public License as published by
 * the Free Software Foundation, either version 2 of the License, or
 * (at your option) any later version.
 *
 * This program is distributed in the hope that it will be useful,
 * but WITHOUT ANY WARRANTY; without even the implied warranty of
 * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
 * GNU General Public License for more details.
 *
 * You should have received a copy of the GNU General Public License
 * along with this program.  If not, see <http://www.gnu.org/licenses/>.
 */

#include QMK_KEYBOARD_H
#include "via.h"
#include "per_key.h"
#include "frames.h"
#include "reaction.h"
#include <hal.h>

// Из wear_leveling_internal.h: тот требует настроек драйвера, а нужны только эти двое.
bool backing_store_unlock(void);
bool backing_store_lock(void);

_Static_assert(PER_KEY_LED_COUNT == RGB_MATRIX_LED_COUNT, "число светодиодов");

// clang-format off

enum layers{
    MAC_BASE,
    MAC_FN,
    WIN_BASE,
    WIN_FN,
};

#define KC_TASK LGUI(KC_TAB)
#define KC_FLXP LGUI(KC_E)

// clang-format off
const uint16_t PROGMEM keymaps[][MATRIX_ROWS][MATRIX_COLS] = {
    [MAC_BASE] = LAYOUT_tkl_ansi(
        KC_ESC,             KC_BRID,  KC_BRIU,  KC_MCTL,  KC_LPAD,  RM_VALD,  RM_VALU,  KC_MPRV,  KC_MPLY,  KC_MNXT,  KC_MUTE,   KC_VOLD,   KC_VOLU,  LSG(KC_4), MC_0,     RM_NEXT,
        KC_GRV,   KC_1,     KC_2,     KC_3,     KC_4,     KC_5,     KC_6,     KC_7,     KC_8,     KC_9,     KC_0,     KC_MINS,   KC_EQL,    KC_BSPC,  KC_INS,   KC_HOME,  KC_PGUP,
        KC_TAB,   KC_Q,     KC_W,     KC_E,     KC_R,     KC_T,     KC_Y,     KC_U,     KC_I,     KC_O,     KC_P,     KC_LBRC,   KC_RBRC,   KC_BSLS,  KC_DEL,   KC_END,   KC_PGDN,
        KC_CAPS,  KC_A,     KC_S,     KC_D,     KC_F,     KC_G,     KC_H,     KC_J,     KC_K,     KC_L,     KC_SCLN,  KC_QUOT,              KC_ENT,
        KC_LSFT,            KC_Z,     KC_X,     KC_C,     KC_V,     KC_B,     KC_N,     KC_M,     KC_COMM,  KC_DOT,   KC_SLSH,              KC_RSFT,            KC_UP,
        KC_LCTL,  KC_LOPT,  KC_LCMD,                                KC_SPC,                                 KC_RCMD, MO(MAC_FN), KC_APP,    KC_RCTL,KC_LEFT,  KC_DOWN,  KC_RGHT ),

    [MAC_FN] = LAYOUT_tkl_ansi(
        _______,            KC_F1,    KC_F2,    KC_F3,    KC_F4,    KC_F5,    KC_F6,    KC_F7,    KC_F8,    KC_F9,    KC_F10,   KC_F11,     KC_F12,   _______,  _______,  _______,
        _______,  _______,  _______,  _______,  _______,  _______,  _______,  _______,  _______,  _______,  _______,  _______,  _______,    _______,  _______,  _______,  _______,
        RM_TOGG,  RM_NEXT,  RM_VALU,  RM_HUEU,  RM_SATU,  RM_SPDU,  _______,  _______,  _______,  _______,  _______,  _______,  _______,    _______,  _______,  _______,  _______,
        KC_OSSW,  RM_PREV, RM_VALD,  RM_HUED,  RM_SATD,  RM_SPDD,  _______,  _______,  _______,  _______,  _______,  _______,              _______,
        _______,            _______,  _______,  _______,  _______,  _______,  NK_TOGG,  _______,  _______,  _______,  _______,              _______,            _______,
        _______,  _______,  _______,                                _______,                                _______,  _______,  _______,    _______,  _______,  _______,  _______ ),

    [WIN_BASE] = LAYOUT_tkl_ansi(
        KC_ESC,             KC_F1,    KC_F2,    KC_F3,    KC_F4,    KC_F5,    KC_F6,    KC_F7,    KC_F8,    KC_F9,    KC_F10,    KC_F11,    KC_F12,   KC_PSCR,KC_SCROLL_LOCK,KC_PAUSE,
        KC_GRV,   KC_1,     KC_2,     KC_3,     KC_4,     KC_5,     KC_6,     KC_7,     KC_8,     KC_9,     KC_0,     KC_MINS,   KC_EQL,    KC_BSPC,  KC_INS,   KC_HOME,  KC_PGUP,
        KC_TAB,   KC_Q,     KC_W,     KC_E,     KC_R,     KC_T,     KC_Y,     KC_U,     KC_I,     KC_O,     KC_P,     KC_LBRC,   KC_RBRC,   KC_BSLS,  KC_DEL,   KC_END,   KC_PGDN,
        KC_CAPS,  KC_A,     KC_S,     KC_D,     KC_F,     KC_G,     KC_H,     KC_J,     KC_K,     KC_L,     KC_SCLN,  KC_QUOT,              KC_ENT,
        KC_LSFT,            KC_Z,     KC_X,     KC_C,     KC_V,     KC_B,     KC_N,     KC_M,     KC_COMM,  KC_DOT,   KC_SLSH,              KC_RSFT,            KC_UP,
        KC_LCTL,  KC_LWIN,  KC_LALT,                                KC_SPC,                                 KC_RALT,  MO(WIN_FN),KC_APP,    KC_RCTL,KC_LEFT,  KC_DOWN,  KC_RGHT ),

    [WIN_FN] = LAYOUT_tkl_ansi(
        _______,            KC_BRID,  KC_BRIU,  KC_TASK,  KC_FLXP,  RM_VALD,  RM_VALU,  KC_MPRV,  KC_MPLY,  KC_MNXT,  KC_MUTE,  KC_VOLD,    KC_VOLU,  _______,  LGUI(KC_C), RM_NEXT,
        _______,  _______,  _______,  _______,  _______,  _______,  _______,  _______,  _______,  _______,  _______,  _______,  _______,    _______,  _______,  _______,  _______,
        RM_TOGG,  RM_NEXT,  RM_VALU,  RM_HUEU,  RM_SATU,  RM_SPDU,  _______,  _______,  _______,  _______,  _______,  _______,  _______,    _______,  _______,  _______,  _______,
        KC_OSSW,  RM_PREV, RM_VALD,  RM_HUED,  RM_SATD,  RM_SPDD,  _______,  _______,  _______,  _______,  _______,  _______,              _______,
        _______,            _______,  _______,  _______,  _______,  _______,  NK_TOGG,  _______,  _______,  _______,  _______,              _______,            _______,
        _______,  GU_TOGG,  _______,                                _______,                                _______,  _______,  _______,    _______,  _______,  _______,  _______ ),
};

// clang-format on

uint8_t per_key_effect_id(void) {
    return RGB_MATRIX_CUSTOM_per_key;
}

uint8_t per_key_frames_effect_id(void) {
    return RGB_MATRIX_CUSTOM_per_key_frames;
}

// Сектор 5: 0x08020000–0x0803FFFF. Прошивка заканчивается раньше, это проверяет build.sh.
#define FRAMES_SECTOR 5
#define FRAMES_OFFSET 0x20000u

const uint8_t *frames_flash(void) {
    return (const uint8_t *)FLASH_BASE + FRAMES_OFFSET;
}

// Кэш данных может помнить байты, которые были до стирания или записи.
static void drop_flash_cache(void) {
    FLASH->ACR &= ~FLASH_ACR_DCEN;
    FLASH->ACR |= FLASH_ACR_DCRST;
    FLASH->ACR &= ~FLASH_ACR_DCRST;
    FLASH->ACR |= FLASH_ACR_DCEN;
}

bool frames_flash_erase(void) {
    backing_store_unlock();
    bool ok = flashStartEraseSector(&EFLD1, FRAMES_SECTOR) == FLASH_NO_ERROR && flashWaitErase((BaseFlash *)&EFLD1) == FLASH_NO_ERROR;
    backing_store_lock();
    drop_flash_cache();
    return ok;
}

bool frames_flash_write(uint32_t offset, const uint8_t *data, uint32_t length) {
    if (offset > FRAMES_AREA || length > FRAMES_AREA - offset) {
        return false;
    }
    backing_store_unlock();
    bool ok = flashProgram(&EFLD1, FRAMES_OFFSET + offset, length, data) == FLASH_NO_ERROR;
    backing_store_lock();
    drop_flash_cache();
    return ok;
}

// Клавиши стоят на x от 0 до 175. Боковым полосам даём место сразу за ними, а не 224,
// и правую считаем снизу вверх, как она подключена на самом деле.
void reaction_point(uint8_t led, int16_t *x, int16_t *y) {
    const uint8_t left = 87, right = 93;
    if (led >= right) {
        *x = 187;
        *y = g_led_config.point[left + (PER_KEY_LED_COUNT - 1 - led)].y;
    } else {
        *x = led >= left ? -12 : g_led_config.point[led].x;
        *y = g_led_config.point[led].y;
    }
}

bool process_record_user(uint16_t keycode, keyrecord_t *record) {
    if (record->event.pressed && IS_KEYEVENT(record->event)) {
        reaction_press(g_led_config.matrix_co[record->event.key.row][record->event.key.col], timer_read32());
    }
    return true;
}

void per_key_storage_read(uint8_t *buf, uint16_t offset, uint16_t length) {
    via_read_custom_config(buf, offset, length);
}

void per_key_storage_write(const uint8_t *buf, uint16_t offset, uint16_t length) {
    via_update_custom_config(buf, offset, length);
}

void per_key_enter_bootloader(void) {
    wait_ms(50); // дать ответу уйти по USB
    reset_keyboard();
}

void via_custom_value_command_kb(uint8_t *data, uint8_t length) {
    if (data[1] != id_custom_channel || !per_key_command(data, length)) {
        data[0] = id_unhandled;
    }
}

// Память пуста (первый запуск после прошивки): сразу слои Windows, а не Mac.
void eeconfig_init_user(void) {
    eeconfig_update_default_layer((layer_state_t)1 << WIN_BASE);
}

void keyboard_post_init_user(void) {
    per_key_load();
}

void housekeeping_task_user(void) {
    per_key_task();
}
