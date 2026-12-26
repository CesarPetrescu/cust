struct Pair { int x; int y; };
union Num { int value; };
typedef struct Pair PairRow[2];
typedef union Num NumRow[2];

PairRow global_values[2] = {{{1, 2}, {3, 4}}, {{5, 6}, {7, 8}}};

int struct_objects(void) {
    PairRow values[2] = {{{1, 2}, {3, 4}}, {{5, 6}, {7, 8}}},
        other[2] = {{{9, 10}, {11, 12}}, {{13, 14}, {15, 16}}}, single;
    struct Pair *row = values[1];
    row[0].x = 9;
    if (sizeof(values) != 4 * sizeof(struct Pair)) return -1;
    if (sizeof(values[0]) != 2 * sizeof(struct Pair)) return -2;
    if (sizeof(other) != 4 * sizeof(struct Pair)) return -3;
    if (sizeof(single) != 2 * sizeof(struct Pair)) return -4;
    return global_values[0][1].y + row[1].y + other[0][0].x;
}

int union_objects(void) {
    NumRow values[2] = {{{1}, {2}}, {{3}, {4}}};
    union Num *row = values[0];
    return row[1].value + sizeof(values) / sizeof(values[0]);
}

int main(void) {
    return struct_objects() + union_objects();
}
