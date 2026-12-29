// Тест команд прошивки на компьютере: firmware/test/run.sh
#include "../keychorn/per_key.c"
#include <stdio.h>
#include <stdlib.h>

static uint8_t storage[PER_KEY_STORAGE_SIZE];
static int     bootloader_calls;

uint8_t per_key_effect_id(void) { return 23; }
void per_key_enter_bootloader(void) { bootloader_calls++; }

#define CHECK(x) do { if (!(x)) { printf("FAIL %d: %s\n", __LINE__, #x); exit(1); } } while (0)

void per_key_storage_read(uint8_t *b, uint16_t o, uint16_t n) { CHECK(o + n <= (int)sizeof storage); memcpy(b, storage + o, n); }
void per_key_storage_write(const uint8_t *b, uint16_t o, uint16_t n) { CHECK(o + n <= (int)sizeof storage); memcpy(storage + o, b, n); }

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

int main(void) {
    per_key_load();
    CHECK(per_key_rgb[0][0] == 255 && per_key_rgb[98][2] == 255); // пустая память: белый

    CHECK(SEND(8, 0, 1));
    CHECK(p[3] == 'K' && p[4] == 'C' && p[5] == 1 && p[6] == 99 && p[7] == 23);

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
    puts("OK");
    return 0;
}
