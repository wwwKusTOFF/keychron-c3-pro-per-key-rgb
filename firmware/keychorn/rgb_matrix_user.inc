// Подключается несколько раз, поэтому без #pragma once.
RGB_MATRIX_EFFECT(per_key)

#ifdef RGB_MATRIX_CUSTOM_EFFECT_IMPLS

#    include "per_key.h"

static bool per_key(effect_params_t *params) {
    RGB_MATRIX_USE_LIMITS(led_min, led_max);
    uint8_t value = rgb_matrix_get_val();
    for (uint8_t i = led_min; i < led_max; i++) {
        RGB_MATRIX_TEST_LED_FLAGS();
        const uint8_t *c = per_key_rgb[i];
        rgb_matrix_set_color(i, scale8(c[0], value), scale8(c[1], value), scale8(c[2], value));
    }
    return rgb_matrix_check_finished_leds(led_max);
}

#endif
