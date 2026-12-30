void *memcpy(void *destination, const void *source, unsigned long int count);
void *memmove(void *destination, const void *source, unsigned long int count);
int memcmp(const void *left, const void *right, unsigned long int count);
void *memset(void *destination, int value, unsigned long int count);
void *memchr(const void *source, int value, unsigned long int count);

typedef char CharRow[2];
typedef _Bool BoolRow[2];

struct Flags {
    _Bool values[2][2];
};

struct CharView {
    CharRow *row;
};

struct BoolViews {
    BoolRow *rows[2];
};

int main(void) {
    struct Flags source = {{{0, 1}, {1, 0}}};
    struct Flags destination = {{{1, 1}, {1, 1}}};
    struct Flags *slot = &destination;

    if (memcpy(slot->values + 1, source.values + 0, 2) != slot->values + 1) return 1;
    if (memcmp(slot->values[1], source.values[0], 2) != 0) return 2;
    if (memmove(destination.values + 1, source.values + 1, 2) != destination.values + 1) return 3;
    if (memcmp(destination.values[1], source.values[1], 2) != 0) return 4;
    if (memset(1 + destination.values, 0, 2) != destination.values + 1) return 5;
    if (destination.values[1][0] || destination.values[1][1]) return 6;
    if (memchr(source.values[0], 1, 2) != source.values[0] + 1) return 7;

    char chars[2][2] = {{'A', 'B'}, {'C', 'D'}};
    struct CharView char_view = {chars + 1};
    struct CharView *char_slot = &char_view;
    if (memcpy(char_slot->row, chars + 0, 2) != char_slot->row) return 8;
    if (chars[1][0] != 'A' || chars[1][1] != 'B') return 9;
    if (memset(char_slot->row, 'x', 2) != char_slot->row) return 10;
    if (chars[1][0] != 'x' || chars[1][1] != 'x') return 11;
    if (memchr(char_slot->row, 'x', 2) != char_slot->row) return 12;

    _Bool bools[2][2] = {{0, 1}, {1, 0}};
    struct BoolViews bool_views;
    bool_views.rows[0] = bools + 0;
    bool_views.rows[1] = bools + 1;
    struct BoolViews *bool_slot = &bool_views;
    if (memcpy(bool_slot->rows[0], bool_slot->rows[1], 2) != bool_slot->rows[0]) return 13;
    if (bools[0][0] != 1 || bools[0][1] != 0) return 14;
    if (memcmp(bool_views.rows[0], bool_views.rows[1], 2) != 0) return 15;
    if (memmove(bool_views.rows[1], bool_views.rows[0], 2) != bool_views.rows[1]) return 16;
    if (memset(bool_views.rows[0], 1, 2) != bool_views.rows[0]) return 17;
    if (memchr(bool_views.rows[0], 1, 2) != bool_views.rows[0]) return 18;

    return 0;
}
