struct Pair { int x; int y; };

int sum_row(struct Pair *row) {
    return row[0].x + row[1].y;
}

int main(void) {
    struct Pair values[2][2] = {{{1, 2}, {3, 4}}, {{5, 6}, {7, 8}}};
    struct Pair *row = values[0];
    row[1].x = 9;
    return sum_row(row) + sum_row(values[1]);
}
