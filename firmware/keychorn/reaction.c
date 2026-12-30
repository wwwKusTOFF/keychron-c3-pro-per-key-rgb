// SPDX-License-Identifier: GPL-2.0-or-later
#include "reaction.h"
#include <string.h>

// С запасом на быструю печать: вытесненное нажатие погасло бы рывком.
#define HITS 48
// За столько мс клавиша разгорается, когда до неё доходит волна.
#define RISE 60
#define SAME_ROW 6 // ряды отстоят друг от друга не меньше чем на 12

typedef struct {
    uint32_t time;
    uint8_t  led, hue;
    bool     used;
} hit_t;

reaction_t reaction;
uint8_t    heat_colors[HEAT_COLORS][3];

static hit_t   hits[HITS];
static uint8_t next, presses;

// Те же цвета стоят в crates/kb-proto/src/lib.rs.
void heat_colors_reset(void) {
    static const uint8_t start[HEAT_COLORS][3] = {{0, 0, 40}, {70, 0, 130}, {170, 0, 50}, {255, 15, 0}, {255, 130, 25}};
    memcpy(heat_colors, start, sizeof(heat_colors));
}

bool reaction_valid(const uint8_t *raw) {
    return raw[0] < REACTION_KINDS && raw[1] <= 1;
}

static uint32_t root(uint32_t n) {
    uint32_t result = 0;
    for (uint32_t bit = 1u << 16; bit; bit >>= 2) {
        if (n >= result + bit) {
            n -= result + bit;
            result = (result >> 1) + bit;
        } else {
            result >>= 1;
        }
    }
    return result;
}

static uint32_t fade_time(const reaction_t *r) {
    return 100 + 11 * (uint32_t)r->fade;
}

static uint32_t arrival(const reaction_t *r, uint32_t distance) {
    return distance * 1000 / (60 + 4 * (uint32_t)r->speed);
}

uint8_t reaction_amount(const reaction_t *r, int16_t dx, int16_t dy, uint32_t time) {
    uint32_t ax = dx < 0 ? -dx : dx, ay = dy < 0 ? -dy : dy;
    uint32_t reach = 10 + (uint32_t)r->range, distance, start = 0;
    if (ax >= reach || ay >= reach) {
        return 0;
    }
    switch (r->kind) {
        case REACTION_FLASH:
            if (ax || ay) return 0;
            distance = 0;
            break;
        case REACTION_WAVE:
            distance = root(ax * ax + ay * ay);
            start    = arrival(r, distance);
            break;
        case REACTION_GLOW:
            distance = root(ax * ax + ay * ay);
            break;
        case REACTION_ROW:
            if (ay > SAME_ROW) return 0;
            distance = ax;
            start    = arrival(r, distance);
            break;
        default:
            return 0;
    }
    uint32_t fade = fade_time(r);
    if (distance >= reach || time < start || time - start >= fade) {
        return 0;
    }
    uint32_t bright = 255 * (fade - (time - start)) / fade;
    if (start && time - start < RISE) {
        bright = bright * (time - start) / RISE;
    }
    return (uint8_t)(bright * (reach - distance) / reach);
}

void reaction_hue(uint8_t hue, uint8_t rgb[3]) {
    uint16_t at = (uint16_t)hue * 6;
    uint8_t  up = at & 0xFF, down = 255 - up;
    // Для каждой шестой части круга: что стоит в R, G и B.
    const uint8_t table[6][3] = {{255, up, 0}, {down, 255, 0}, {0, 255, up}, {0, down, 255}, {up, 0, 255}, {255, 0, down}};
    for (uint8_t i = 0; i < 3; i++) {
        rgb[i] = table[at >> 8][i];
    }
}

#define HEAT_MAX 65535
#define HEAT_TICK 20
// Дальше этого тепло напрямую не переходит, только через соседей.
#define HEAT_NEAR 20
#define HEAT_LINKS (PER_KEY_LED_COUNT * 8)

static struct {
    uint8_t a, b, weight;
} links[HEAT_LINKS];
static uint16_t link_count;
static int32_t  heat[PER_KEY_LED_COUNT];
static int32_t  fuel[PER_KEY_LED_COUNT]; // ещё не перешло в нагрев: клавиша разгорается, а не вспыхивает
static uint32_t heat_time;

static void heat_link(void) {
    for (uint8_t a = 0; a < PER_KEY_LED_COUNT; a++) {
        int16_t ax, ay;
        reaction_point(a, &ax, &ay);
        for (uint8_t b = a + 1; b < PER_KEY_LED_COUNT; b++) {
            int16_t bx, by;
            reaction_point(b, &bx, &by);
            int32_t  dx = ax - bx, dy = ay - by;
            uint32_t distance = root(dx * dx + dy * dy);
            if (distance < HEAT_NEAR && link_count < HEAT_LINKS) {
                links[link_count].a        = a;
                links[link_count].b        = b;
                links[link_count++].weight = (uint8_t)(HEAT_NEAR - distance);
            }
        }
    }
}

static void heat_tick(void) {
    int32_t change[PER_KEY_LED_COUNT] = {0};
    int32_t spread = 8 + reaction.range;
    int32_t cool   = 1310720 / (1000 + 40 * (int32_t)reaction.fade);
    for (uint16_t i = 0; i < link_count; i++) {
        int32_t flow = (heat[links[i].a] - heat[links[i].b]) * links[i].weight * spread / 131072;
        change[links[i].a] -= flow;
        change[links[i].b] += flow;
    }
    for (uint8_t i = 0; i < PER_KEY_LED_COUNT; i++) {
        int32_t in = (fuel[i] + 7) / 8;
        fuel[i] -= in;
        int32_t h = heat[i] + change[i] + in;
        h -= h * cool / 65536 + 1;
        heat[i] = h < 0 ? 0 : h > HEAT_MAX ? HEAT_MAX : h;
    }
}

static void heat_update(uint32_t now) {
    if (link_count == 0) {
        heat_link();
    }
    // Нажатие посреди кадра приходит позже времени, с которым кадр рисуется, поэтому
    // небольшая разница назад обычна и не повод забывать нагрев.
    int32_t passed = (int32_t)(now - heat_time);
    if (passed > 1000 || passed < -1000) { // включили только что или подсветка не работала
        memset(heat, 0, sizeof(heat));
        memset(fuel, 0, sizeof(fuel));
        heat_time = now;
    }
    for (; (int32_t)(now - heat_time) >= HEAT_TICK; heat_time += HEAT_TICK) {
        heat_tick();
    }
}

void reaction_heat_color(uint16_t value, uint8_t rgb[3]) {
    uint8_t part = value >> 14, mix = (value >> 6) & 0xFF;
    for (uint8_t i = 0; i < 3; i++) {
        rgb[i] = (heat_colors[part][i] * (255 - mix) + heat_colors[part + 1][i] * mix) / 255;
    }
}

void reaction_press(uint8_t led, uint32_t now) {
    if (led >= PER_KEY_LED_COUNT) {
        return;
    }
    if (reaction.kind == REACTION_HEAT) {
        heat_update(now);
        fuel[led] += 3000 + 100 * (int32_t)reaction.speed;
        if (fuel[led] > HEAT_MAX) {
            fuel[led] = HEAT_MAX;
        }
        return;
    }
    // Шаг 159 разносит соседние оттенки как можно дальше.
    hits[next] = (hit_t){.time = now, .led = led, .hue = (uint8_t)(presses++ * 159), .used = true};
    next       = (next + 1) % HITS;
}

void reaction_apply(uint8_t led, uint32_t now, uint8_t rgb[3]) {
    if (reaction.kind == REACTION_NONE) {
        return;
    }
    if (reaction.kind == REACTION_HEAT) {
        heat_update(now);
        reaction_heat_color((uint16_t)heat[led], rgb);
        return;
    }
    uint32_t life = fade_time(&reaction) + arrival(&reaction, 10 + (uint32_t)reaction.range);
    int16_t  x, y;
    reaction_point(led, &x, &y);
    for (uint8_t n = 0; n < HITS; n++) { // от старых к новым
        hit_t *hit = &hits[(next + n) % HITS];
        if (!hit->used) {
            continue;
        }
        if (hit->time - now - 1 < 1000) {
            continue; // нажали, пока рисовался этот кадр: покажется в следующем
        }
        if (now - hit->time > life) {
            hit->used = false; // иначе через 49 дней счётчик вернётся и нажатие оживёт
            continue;
        }
        int16_t hx, hy;
        reaction_point(hit->led, &hx, &hy);
        uint8_t amount = reaction_amount(&reaction, x - hx, y - hy, now - hit->time);
        if (amount == 0) {
            continue;
        }
        uint8_t color[3] = {reaction.rgb[0], reaction.rgb[1], reaction.rgb[2]};
        if (reaction.random) {
            reaction_hue(hit->hue, color);
        }
        for (uint8_t i = 0; i < 3; i++) {
            rgb[i] = ((uint32_t)rgb[i] * (255 - amount) + (uint32_t)color[i] * amount) / 255;
        }
    }
}
