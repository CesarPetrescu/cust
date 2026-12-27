struct Pair { int x; int y; };
typedef struct Pair Row[2];

struct Pair (*direct_row(struct Pair values[2][2]))[2];
Row *typedef_row(struct Pair values[2][2]);
const struct Pair (*const_row(const struct Pair values[2][2]))[2];

struct Pair (*direct_row(struct Pair values[2][2]))[2] {
    return values + 1;
}

Row *typedef_row(struct Pair values[2][2]) {
    return values;
}

Row *forward_row(struct Pair values[2][2]) {
    return typedef_row(values);
}

int marker;

const struct Pair (*const_row(const struct Pair values[2][2]))[2] {
    marker = 1;
    return values;
}

int main(void) {
    struct Pair storage[2][2] = {{{1, 2}, {3, 4}}, {{5, 6}, {7, 8}}};
    Row *row = forward_row(storage);
    if (row[0][1].y != 4) return 1;
    if (direct_row(storage)[0][1].y != 8) return 2;
    if (sizeof(*const_row(storage)) != 2 * sizeof(struct Pair)) return 3;
    if (marker != 0) return 4;
    {
        const struct Pair *selected = &const_row(storage)[0][0];
        if (marker != 1) return 5;
        if (selected->y != 2) return 7;
    }
    return row[0][0].x + direct_row(storage)[0][0].x;
}
