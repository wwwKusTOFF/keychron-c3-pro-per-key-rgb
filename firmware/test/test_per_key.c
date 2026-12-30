// Тест команд прошивки на компьютере: firmware/test/run.sh
#include "../keychorn/per_key.c"
#include "../keychorn/reaction.c"
#include "../keychorn/frames.c"
#include <stdio.h>
#include <stdlib.h>

static uint8_t storage[PER_KEY_STORAGE_SIZE];
static int     bootloader_calls;

uint8_t per_key_effect_id(void) { return 23; }
uint8_t per_key_frames_effect_id(void) { return 24; }
void per_key_enter_bootloader(void) { bootloader_calls++; }

#define CHECK(x) do { if (!(x)) { printf("FAIL %d: %s\n", __LINE__, #x); exit(1); } } while (0)

void per_key_storage_read(uint8_t *b, uint16_t o, uint16_t n) { CHECK(o + n <= (int)sizeof storage); memcpy(b, storage + o, n); }
void per_key_storage_write(const uint8_t *b, uint16_t o, uint16_t n) { CHECK(o + n <= (int)sizeof storage); memcpy(storage + o, b, n); }

// Флеш-память: запись умеет только сбрасывать биты, вернуть их может лишь стирание.
static uint32_t flash_words[FRAMES_AREA / 4];
static uint8_t *flash = (uint8_t *)flash_words;
static int      erases;
const uint8_t *frames_flash(void) { return flash; }
bool frames_flash_erase(void) { memset(flash, 0xFF, FRAMES_AREA); erases++; return true; }
bool frames_flash_write(uint32_t o, const uint8_t *d, uint32_t n) {
    CHECK(o % 4 == 0 && n % 4 == 0 && n <= FRAMES_AREA && o <= FRAMES_AREA - n);
    for (uint32_t i = 0; i < n; i++) flash[o + i] &= d[i];
    return true;
}
// Клавиши в ряд по 16, как на сетке.
void reaction_point(uint8_t led, int16_t *x, int16_t *y) { *x = led % 16 * 10; *y = led / 16 * 12; }

// Пакет окружён метками, чтобы заметить выход за границы.
static uint8_t box[96], *p = box + 32;
static bool send(const uint8_t *head, int n) {
    memset(box, 0xA5, sizeof box);
    memset(p, 0, 32);
    memcpy(p, head, n);
    bool ok = per_key_command(p, 32);
    for (int i = 0; i < 32; i++) CHECK(box[i] == 0xA5 && box[64 + i] == 0xA5);
    return ok;
}
#define SEND(...) send((const uint8_t[]){__VA_ARGS__}, sizeof((const uint8_t[]){__VA_ARGS__}))

static uint32_t fnv(const uint8_t *d, uint32_t n) {
    uint32_t h = 2166136261u;
    while (n--) h = (h ^ *d++) * 16777619u;
    return h;
}

static void test_reaction(void) {
    // Те же числа стоят в crates/app/src/reaction.rs.
    static const struct { uint8_t raw[8]; int16_t dx, dy; uint32_t t; uint8_t want; } cases[] = {
#include "reaction_cases.inc"
    };
    for (size_t i = 0; i < sizeof cases / sizeof *cases; i++) {
        reaction_t r;
        memcpy(r.raw, cases[i].raw, 8);
        uint8_t got = reaction_amount(&r, cases[i].dx, cases[i].dy, cases[i].t);
        if (got != cases[i].want) { printf("FAIL case %d: %d, want %d\n", (int)i, got, cases[i].want); exit(1); }
    }
    uint8_t c[3];
    reaction_hue(0, c);   CHECK(c[0] == 255 && c[1] == 0 && c[2] == 0);
    reaction_hue(85, c);  CHECK(c[0] == 1 && c[1] == 255 && c[2] == 0);
    reaction_hue(159, c); CHECK(c[0] == 0 && c[1] == 69 && c[2] == 255);
    for (uint32_t n = 0; n <= 65536 * 2; n++) { uint32_t q = root(n); if (n < 131072) CHECK(q * q <= n && (q + 1) * (q + 1) > n); }

    // Без реакции цвет не меняется, настройки принимаются и сохраняются.
    uint8_t rgb[3] = {1, 2, 3};
    reaction_press(5, 1000);
    reaction_apply(5, 1000, rgb);
    CHECK(rgb[0] == 1 && rgb[2] == 3);
    CHECK(!SEND(7, 0, 3, REACTION_KINDS, 0) && !SEND(7, 0, 3, 1, 2)); // неизвестный вид, лишний флаг
    CHECK(SEND(7, 0, 3, REACTION_FLASH, 0, 200, 100, 50, 10, 20, 0));
    CHECK(SEND(8, 0, 3) && p[3] == REACTION_FLASH && p[5] == 200 && p[9] == 20);
    reaction_apply(5, 1000, rgb);
    CHECK(rgb[0] == 200 && rgb[1] == 100 && rgb[2] == 50);
    rgb[0] = 0;
    reaction_apply(6, 1000, rgb); // соседняя клавиша
    CHECK(rgb[0] == 0);
    reaction_apply(5, 1050, rgb); // половина затухания
    CHECK(rgb[0] == 99 || rgb[0] == 100);
    CHECK(SEND(9, 0));
    memset(&reaction, 0, sizeof reaction);
    per_key_load();
    CHECK(reaction.kind == REACTION_FLASH && reaction.rgb[1] == 100);
    storage[1 + sizeof per_key_rgb + 1] = 77; // испорченная запись не принимается
    per_key_load();
    CHECK(reaction.kind == REACTION_NONE);

    // Быстрая печать, 12 клавиш в секунду: новые волны не обрывают старые и ничего не дёргается.
    CHECK(SEND(7, 0, 3, REACTION_WAVE, 0, 255, 255, 255, 100, 60, 90));
    static uint8_t before[99];
    int     worst = 0;
    uint8_t last  = 0;
    for (uint32_t t = 0; t < 10000; t += 16) {
        if (t % 80 == 0 && t < 8000) { last = (uint8_t)(t / 80 * 37 % 87); reaction_press(last, 50000 + t); }
        for (uint8_t i = 0; i < 99; i++) {
            uint8_t q[3] = {0, 0, 0};
            reaction_apply(i, 50000 + t, q);
            int step = q[0] - before[i];
            before[i] = q[0];
            if (i == last && step > 0) continue; // сама нажатая клавиша вспыхивает сразу
            if (abs(step) > worst) worst = abs(step);
        }
    }
    printf("largest step while typing: %d of 255\n", worst);
    CHECK(worst < 90);
    for (uint8_t i = 0; i < 99; i++) CHECK(before[i] == 0);

    // Нажатие, пришедшее посреди кадра, не теряется.
    CHECK(SEND(7, 0, 3, REACTION_FLASH, 0, 200, 100, 50, 10, 20, 50));
    memset(hits, 0, sizeof hits);
    reaction_press(5, 70003);
    rgb[0] = 0;
    reaction_apply(5, 70000, rgb); // остаток кадра, начатого раньше
    CHECK(rgb[0] == 0);
    reaction_apply(5, 70003, rgb);
    CHECK(rgb[0] == 200);

    // Много нажатий подряд, чужой номер, переход счётчика времени через ноль.
    CHECK(SEND(7, 0, 3, REACTION_WAVE, 1, 0, 0, 0, 255, 255, 255));
    reaction_press(255, 0);
    for (int i = 0; i < 1000; i++) reaction_press((uint8_t)(i % 99), 0xFFFFFFF0u);
    for (uint32_t t = 0xFFFFFFF0u, n = 0; n < 9000; n += 7) for (uint8_t i = 0; i < 99; i++) {
        uint8_t q[3] = {0, 0, 0};
        reaction_apply(i, t + n, q);
        if (n > 7500) CHECK(!q[0] && !q[1] && !q[2]);
    }
    for (int i = 0; i < HITS; i++) CHECK(!hits[i].used);
}

static void test_heat(void) {
    // Те же числа проверяет crates/app/src/reaction.rs.
    static const struct { uint8_t speed, range, fade; uint32_t at; uint8_t led; int32_t want; } cases[] = {
#include "heat_cases.inc"
    };
    uint32_t start = 0xFFFFF000u; // счётчик времени по дороге переходит через ноль
    uint8_t  c[3];
    for (size_t i = 0; i < sizeof cases / sizeof *cases; i++, start += 1000000) {
        CHECK(SEND(7, 0, 3, REACTION_HEAT, 0, 0, 0, 0, cases[i].speed, cases[i].range, cases[i].fade));
        reaction_apply(0, start, c);
        for (uint32_t t = 0; t <= cases[i].at; t += 10) {
            if (t % 200 == 0 && t <= 2000) reaction_press(40, start + t);
            reaction_apply((uint8_t)(t % 99), start + t, c);
        }
        if (heat[cases[i].led] != cases[i].want) { printf("FAIL heat %d: %d, want %d\n", (int)i, heat[cases[i].led], cases[i].want); exit(1); }
    }
    reaction_heat_color(0, c);     CHECK(c[0] == 0 && c[1] == 0 && c[2] == 40);
    reaction_heat_color(49152, c); CHECK(c[0] == 255 && c[1] == 15 && c[2] == 0);
    reaction_heat_color(65535, c); CHECK(c[0] == 255 && c[1] == 130 && c[2] == 25);

    // Кадр рисуется в несколько шагов с одним временем, нажатия приходят между ними.
    // Нагрев от этого не обнуляется.
    CHECK(SEND(7, 0, 3, REACTION_HEAT, 0, 0, 0, 0, 100, 60, 50));
    uint32_t frame = 0;
    int32_t  hot   = 0;
    start += 1000000;
    for (uint32_t t = 0; t < 60000; t++) {
        if (t % 97 == 0) reaction_press(40, start + t);
        if (t % 16 == 0) frame = start + t;
        if (t % 16 < 5) for (uint8_t i = (uint8_t)(t % 16 * 20); i < t % 16 * 20 + 20 && i < 99; i++) reaction_apply(i, frame, c);
        if (t > 5000) CHECK(heat[40] > hot / 2);
        hot = heat[40];
    }

    // Свои цвета: видны сразу, сохраняются, испорченная запись даёт исходные.
    CHECK(SEND(7, 0, 7, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15));
    CHECK(SEND(8, 0, 7) && p[3] == 1 && p[17] == 15 && p[18] == 0);
    reaction_heat_color(0, c);     CHECK(c[0] == 1 && c[2] == 3);
    reaction_heat_color(65535, c); CHECK(c[0] == 13 && c[2] == 15);
    CHECK(SEND(9, 0));
    heat_colors_reset();
    per_key_load();
    CHECK(heat_colors[4][2] == 15 && reaction.kind == REACTION_HEAT);
    storage[HEAT_AT] = 0;
    per_key_load();
    CHECK(heat_colors[0][2] == 40 && heat_colors[4][1] == 130);

    // Самые сильные настройки: ничего не переполняется, цвет без рывков, потом всё остывает.
    CHECK(SEND(7, 0, 3, REACTION_HEAT, 0, 0, 0, 0, 255, 255, 255));
    static uint8_t before[99][3];
    int worst = 0;
    start = 5;
    for (uint32_t t = 0; t < 120000; t += 16) {
        if (t % 48 == 0 && t < 10000) for (uint8_t k = 0; k < 5; k++) reaction_press(k, start + t);
        for (uint8_t i = 0; i < 99; i++) {
            reaction_apply(i, start + t, c);
            CHECK(heat[i] >= 0 && heat[i] <= HEAT_MAX);
            for (int j = 0; j < 3; j++) { if (t && abs(c[j] - before[i][j]) > worst) worst = abs(c[j] - before[i][j]); before[i][j] = c[j]; }
        }
        if (t == 9600) CHECK(heat[2] > 60000);
    }
    printf("largest heat step: %d of 255\n", worst);
    CHECK(worst < 90);
    for (int i = 0; i < 99; i++) CHECK(heat[i] == 0);
}

static bool put(uint32_t at, const uint8_t *d, uint8_t n) {
    uint8_t m[32] = {7, 0, 5, (uint8_t)at, (uint8_t)(at >> 8), (uint8_t)(at >> 16), (uint8_t)(at >> 24), n};
    memcpy(m + 8, d, n <= 24 ? n : 24);
    return send(m, 32);
}
static bool commit(uint16_t n, uint32_t h) {
    return SEND(7, 0, 6, (uint8_t)n, (uint8_t)(n >> 8), (uint8_t)h, (uint8_t)(h >> 8), (uint8_t)(h >> 16), (uint8_t)(h >> 24));
}

static void test_frames(void) {
    CHECK(FRAMES_MAX == 431);
    CHECK(SEND(8, 0, 4) && p[3] == FRAMES_EMPTY && p[6] + 256 * p[7] == 431);
    CHECK(!frames_seek(0));
    CHECK(!SEND(7, 0, 4, 'E', 'R', 'A', 'X') && erases == 0);
    CHECK(SEND(7, 0, 4, 'E', 'R', 'A', 'S') && erases == 0); // сначала ответ
    CHECK(SEND(8, 0, 4) && p[3] == FRAMES_BUSY);
    uint8_t z[24] = {0};
    CHECK(!put(16, z, 24)); // ещё не стёрто
    per_key_task(); per_key_task();
    CHECK(erases == 1 && SEND(8, 0, 4) && p[3] == FRAMES_EMPTY);

    // Границы: заголовок, конец сектора, переполнение, выравнивание, длина.
    CHECK(!put(0, z, 4) && !put(12, z, 4) && !put(FRAMES_AREA, z, 4) && !put(FRAMES_AREA - 4, z, 8));
    CHECK(!put(0xFFFFFFFCu, z, 8) && !put(17, z, 4) && !put(16, z, 3) && !put(16, z, 0) && !put(16, z, 28));
    CHECK(put(FRAMES_AREA - 4, z, 4));
    CHECK(!put(FRAMES_AREA - 4, (const uint8_t[]){1, 1, 1, 1}, 4)); // поверх записанного нельзя

    static frame_t f[2];
    f[0].ms = 100; f[0].smooth = 1; f[1].ms = 300;
    f[0].rgb[7][0] = 0; f[1].rgb[7][0] = 200; f[1].rgb[98][2] = 9;
    const uint8_t *b = (const uint8_t *)f;
    for (uint32_t i = 0; i < sizeof f; i += 24) CHECK(put(16 + i, b + i, (uint8_t)(sizeof f - i < 24 ? sizeof f - i : 24)));
    uint32_t h = fnv(b, sizeof f);
    CHECK(!commit(2, h + 1) && !commit(1, h) && !commit(0, 2166136261u) && !commit(432, h) && !commit(65535, h));
    CHECK(commit(2, h) && SEND(8, 0, 4) && p[3] == FRAMES_READY && p[4] == 2);
    CHECK(!put(5000, z, 4) && !commit(2, h)); // готовую анимацию без стирания не менять

    uint8_t c[3];
    CHECK(frames_seek(0));   frames_color(7, c); CHECK(c[0] == 0);
    CHECK(frames_seek(50));  frames_color(7, c); CHECK(c[0] >= 98 && c[0] <= 100);
    CHECK(frames_seek(100)); frames_color(7, c); CHECK(c[0] == 200);
    CHECK(frames_seek(399)); frames_color(98, c); CHECK(c[0] == 0 && c[2] == 9);
    CHECK(frames_seek(400)); frames_color(7, c); CHECK(c[0] == 0);
    CHECK(frames_seek(0xFFFFFFFFu));

    frames_load(); CHECK(frames_count() == 2); // после включения
    flash[16 + 10] ^= 1;
    frames_load(); CHECK(frames_count() == 0 && !frames_seek(0)); // испорченная не играет
    frames_flash_erase();
    f[1].ms = 0;
    for (uint32_t i = 0; i < sizeof f; i += 24) CHECK(put(16 + i, b + i, (uint8_t)(sizeof f - i < 24 ? sizeof f - i : 24)));
    CHECK(!commit(2, fnv(b, sizeof f))); // нулевая длительность
}

int main(void) {
    per_key_load();
    CHECK(per_key_rgb[0][0] == 255 && per_key_rgb[98][2] == 255); // пустая память: белый

    CHECK(SEND(8, 0, 1));
    CHECK(p[3] == 'K' && p[4] == 'C' && p[5] == 1 && p[6] == 99 && p[7] == 23 && p[8] == 3 && p[9] == 24);

    CHECK(SEND(7, 0, 2, 97, 2, 1, 2, 3, 4, 5, 6));
    CHECK(SEND(8, 0, 2, 97, 2));
    CHECK(p[5] == 1 && p[10] == 6 && per_key_rgb[96][2] == 255);

    // Каждое сочетание начала и количества: принимаются только допустимые.
    for (int cmd = 7; cmd <= 8; cmd++)
        for (int first = 0; first < 256; first++)
            for (int count = 0; count < 256; count++)
                CHECK(SEND((uint8_t)cmd, 0, 2, (uint8_t)first, (uint8_t)count) == (count >= 1 && count <= 9 && first + count <= 99));

    CHECK(SEND(7, 0, 2, 0, 1, 10, 20, 30) && storage[0] == 0); // без сохранения память не меняется
    CHECK(SEND(9, 0));
    memset(per_key_rgb, 0, sizeof per_key_rgb);
    per_key_load();
    CHECK(per_key_rgb[0][0] == 10 && per_key_rgb[0][2] == 30);

    CHECK(!SEND(7, 0, 0x10, 'B', 'O', 'O', 'X'));
    CHECK(!SEND(7, 0, 0x55) && !SEND(8, 0, 0x55) && !SEND(6, 0, 2, 0, 1));
    per_key_task();
    CHECK(bootloader_calls == 0);
    CHECK(SEND(7, 0, 0x10, 'B', 'O', 'O', 'T') && bootloader_calls == 0); // сначала ответ
    per_key_task();
    per_key_task();
    CHECK(bootloader_calls == 1);
    test_reaction();
    test_heat();
    test_frames();
    puts("OK");
    return 0;
}
