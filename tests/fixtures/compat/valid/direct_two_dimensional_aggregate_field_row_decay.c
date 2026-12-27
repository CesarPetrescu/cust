struct Pair { int x; int y; };
struct Box { struct Pair values[2][2]; };

int main(void) {
    struct Box box = {{{{1, 2}, {3, 4}}, {{5, 6}, {7, 8}}}};
    struct Box *pointer = &box;
    struct Pair *row = box.values[0];
    row[1].x = 9;
    box.values[1][0].x = 7;
    pointer->values[1][0].x += 2;
    pointer->values[1][0].y++;
    box.values[0][0] = (struct Pair){4, 5};
    pointer->values[0][1] = (struct Pair){6, 7};
    if (sizeof(box.values) != 4 * sizeof(struct Pair)) return 1;
    if (sizeof(box.values[0]) != 2 * sizeof(struct Pair)) return 2;
    if (sizeof(box.values[0][0]) != sizeof(struct Pair)) return 3;
    if (sizeof(pointer->values) != 4 * sizeof(struct Pair)) return 4;
    if (sizeof(pointer->values[0]) != 2 * sizeof(struct Pair)) return 5;
    if (sizeof(pointer->values[0][0]) != sizeof(struct Pair)) return 6;
    return box.values[0][0].y + row[1].x + pointer->values[0][1].x
        + pointer->values[1][0].x + pointer->values[1][0].y;
}
