struct Pair { int x; int y; };
typedef struct Pair Row[2];

struct Pair values[2][2] = {
    {{1, 2}, {3, 4}},
    {{5, 6}, {7, 8}}
};

struct Pair (*get_row(void))[2];

struct Pair (*forward_row(Row *row))[2] {
    return row;
}

struct Pair (*get_row(void))[2] {
    return values + 1;
}

int main(void) {
    Row *row = forward_row(get_row());
    if (sizeof(*get_row()) != 2 * sizeof(struct Pair)) {
        return 1;
    }
    return row[0][1].y;
}
