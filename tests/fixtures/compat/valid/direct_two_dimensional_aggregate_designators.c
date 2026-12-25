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

int main(void) {
    return struct_rows() + union_rows();
}
