struct Pair { int x; int y; };
union Num { int value; };
typedef struct Pair PairRow[2];
typedef union Num NumRow[2];

PairRow global_values[] = {{{1, 2}, {3, 4}}, {{5, 6}, {7, 8}}};

int main(void) {
    PairRow values[] = {{{9, 10}, {11, 12}}, {{13, 14}, {15, 16}}},
        other[] = {{{17, 18}, {19, 20}}};
    static PairRow local[] = {{{21, 22}, {23, 24}}};
    NumRow numbers[] = {{{25}, {26}}, {{27}, {28}}};
    struct Pair *row = values[1];

    if (sizeof(global_values) != 4 * sizeof(struct Pair)) return 1;
    if (sizeof(values) != 4 * sizeof(struct Pair)) return 2;
    if (sizeof(other) != 2 * sizeof(struct Pair)) return 3;
    if (sizeof(local) != 2 * sizeof(struct Pair)) return 4;
    if (sizeof(numbers) != 4 * sizeof(union Num)) return 5;
    if (row[0].x != 13 || row[1].y != 16) return 6;
    if (global_values[0][1].y + other[0][1].y + local[0][0].x != 45) return 7;
    if (numbers[1][0].value != 27) return 8;

    int once = 0;
    for (PairRow loop[] = {{{29, 30}, {31, 32}}}; once == 0; once = 1) {
        if (sizeof(loop) != 2 * sizeof(struct Pair)) return 9;
        if (loop[0][1].y != 32) return 10;
        return 0;
    }
    return 11;
}
