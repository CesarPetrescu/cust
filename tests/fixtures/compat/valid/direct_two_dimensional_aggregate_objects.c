struct Pair { int x; int y; };
union Num { int value; };

int struct_objects(void) {
    struct Pair values[2][2] = {{{1, 2}, {3, 4}}, {{5, 6}, {7, 8}}};
    struct Pair copy = values[1][0];
    copy.y = 9;
    values[0][1].x = copy.y;
    values[1][1].y += 1;
    return values[0][1].x + values[1][1].y
        + sizeof(values) / sizeof(values[0])
        + sizeof(values[0]) / sizeof(values[0][0])
        - 22;
}

int union_objects(void) {
    union Num values[2][2] = {{{1}, {2}}, {{3}, {4}}};
    union Num copy = values[1][0];
    copy.value = 9;
    values[0][1].value = copy.value;
    values[1][1].value += 1;
    values[0][0] = values[1][1];
    return values[0][0].value + values[0][1].value
        + sizeof(values) / sizeof(values[0])
        + sizeof(values[0]) / sizeof(values[0][0])
        - 18;
}

int main(void) {
    return struct_objects() + union_objects();
}
