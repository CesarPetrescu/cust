struct Pair { int x; int y; };
typedef struct Pair Row[2];
typedef Row *RowPtr;
typedef const struct Pair ConstRow[2];
typedef ConstRow *ConstRowPtr;
typedef Row * const ConstSlotRowPtr;

Row file_values[1] = {{{13, 14}, {15, 16}}};
RowPtr file_row = file_values;

int main(void) {
    Row values[3] = {
        {{1, 2}, {3, 4}},
        {{5, 6}, {7, 8}},
        {{9, 10}, {11, 12}}
    };
    RowPtr row = values;
    RowPtr next = row + 1;
    file_row = file_values;
    row[0][1].y = 9;
    if (row[0][1].y != 9) return 1;
    if (next[0][1].y != 8) return 2;
    if (file_row[0][0].x != 13) return 3;
    if (sizeof(row) != sizeof(struct Pair *)) return 4;
    int marker = 0;
    if (sizeof(row[marker++][marker++].x) != sizeof(int)) return 5;
    if (marker != 0) return 6;
    ConstRowPtr const_row = values;
    if (const_row[0][0].x != 1) return 7;
    ConstSlotRowPtr fixed = values;
    if (fixed[0][1].y != 9) return 8;
    return 0;
}
