// Подключается несколько раз, поэтому без #pragma once.
RGB_MATRIX_EFFECT(per_key)
RGB_MATRIX_EFFECT(per_key_frames)

#ifdef RGB_MATRIX_CUSTOM_EFFECT_IMPLS

#    include "frames.h"
#    include "per_key.h"
#    include "reaction.h"

static bool per_key_draw(effect_params_t *params, bool animated) {
    static uint32_t now;
    static bool     playing;
    RGB_MATRIX_USE_LIMITS(led_min, led_max);
    if (params->iter == 0) { // весь кадр рисуется для одного момента
        now     = timer_read32();
        playing = animated;
    }
    // Кадр выбирается заново на каждом шаге: анимацию могли стереть между ними.
    if (playing) {
        playing = frames_seek(now);
    }
    uint8_t value = rgb_matrix_get_val();
    for (uint8_t i = led_min; i < led_max; i++) {
        RGB_MATRIX_TEST_LED_FLAGS();
        uint8_t c[3] = {per_key_rgb[i][0], per_key_rgb[i][1], per_key_rgb[i][2]};
        if (playing) {
            frames_color(i, c);
        }
        reaction_apply(i, now, c);
        rgb_matrix_set_color(i, scale8(c[0], value), scale8(c[1], value), scale8(c[2], value));
    }
    return rgb_matrix_check_finished_leds(led_max);
}

static bool per_key(effect_params_t *params) {
    return per_key_draw(params, false);
}

static bool per_key_frames(effect_params_t *params) {
    return per_key_draw(params, true);
}

#endif
