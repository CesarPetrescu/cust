struct Pair { int x; int y; };

const struct Pair *select_row(const struct Pair values[3][2], int row);
const struct Pair *select_row(const struct Pair values[3][2], int row) {
    return values[row];
}

const struct Pair *forward_row(struct Pair values[3][2], int row) {
    values[row][0].x = 9;
    return select_row(values, row);
}

int main(void) {
    struct Pair values[3][2] = {{{1, 2}, {3, 4}}, {{5, 6}, {7, 8}}, {{9, 10}, {11, 12}}};
    const struct Pair *row = forward_row(values, 1);
    return row->x + values[1][0].x;
}
