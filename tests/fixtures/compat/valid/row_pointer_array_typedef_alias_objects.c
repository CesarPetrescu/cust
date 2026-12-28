typedef int Row[2];
typedef Row *Rows[2];
typedef const int ConstRow[2];
typedef ConstRow *ConstRows[1];
typedef Row * const ConstSlots[1];
typedef char CharRow[2];
typedef CharRow *CharRows[1];

struct Holder {
    Rows rows;
};

Rows file_rows;

int main(void) {
    int values[2][2] = {{1, 2}, {3, 4}};
    char chars[1][2] = {{5, 6}};
    Rows rows, other;
    rows[0] = values;
    other[1] = values + 1;
    file_rows[0] = values + 1;
    CharRows char_rows = {chars};
    ConstRows const_rows = {values};
    ConstSlots fixed = {values};
    struct Holder holder = {.rows = {values, values + 1}};
    struct Holder *slot = &holder;
    int marker = 0;

    if (rows[0][0][1] != 2) return 1;
    if (other[1][0][1] != 4) return 2;
    if (file_rows[0][0][1] != 4) return 3;
    if (char_rows[0][0][1] != 6) return 4;
    if (const_rows[0][0][1] != 2) return 5;
    if (fixed[0][0][1] != 2) return 6;
    if (holder.rows[1][0][1] != 4) return 7;
    slot->rows[0] = values + 1;
    if (slot->rows[0][0][1] != 4) return 8;
    if (sizeof(rows) != 2 * sizeof(rows[0])) return 9;
    if (sizeof(rows[marker++][0][marker++]) != sizeof(int)) return 10;
    if (marker != 0) return 11;
    return 0;
}
