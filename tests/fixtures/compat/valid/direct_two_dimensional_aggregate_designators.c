struct Pair { int x; int y; };
union Num { int value; };

int struct_rows(void) {
    struct Pair values[3][2] = {
        [1] = {{5, 6}, {7, 8}},
        {{1, 2}, {3, 4}}
    };
    return values[0][0].x + values[0][1].y
        + values[1][0].x + values[1][1].y
        + values[2][0].x + values[2][1].y - 18;
}

int union_rows(void) {
    union Num values[2][3] = {
        [1] = { [0] = {4}, {5}, {9} }
    };
    return values[0][0].value + values[0][1].value + values[0][2].value
        + values[1][0].value + values[1][1].value + values[1][2].value - 18;
}

int chained_elements(void) {
    struct Pair values[2][3] = {
        [0][1] = { .x = 5, .y = 6 },
        [0][2] = {7, 8},
        [1][0] = {9, 10},
        [1][1] = {11, 12}
    };
    return values[0][1].x + values[0][1].y
        + values[0][2].x + values[0][2].y
        + values[1][0].x + values[1][0].y
        + values[1][1].x + values[1][1].y - 68;
}

int chained_union_elements(void) {
    union Num values[2][2] = {
        [1][0] = { .value = 4 },
        [0][1] = {6},
        [1][1] = {5}
    };
    return values[0][1].value + values[1][0].value + values[1][1].value - 15;
}

int main(void) {
    return struct_rows() + union_rows() + chained_elements() + chained_union_elements();
}
