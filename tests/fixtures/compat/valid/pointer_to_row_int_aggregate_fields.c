struct View { int (*rows)[2]; };
struct ConstPointeeView { const int (*rows)[2]; };
struct ConstSlotView { int (* const rows)[2]; };
struct Outer { struct View items[1]; };

int read(struct View view) {
    struct View copy = view;
    copy.rows[1][0] += 1;
    return copy.rows[1][0];
}

int main(void) {
    int values[3][2] = {{1, 2}, {3, 4}, {5, 6}};
    struct View view = {values};
    if (read(view) != 4) return 1;
    if (values[1][0] != 4) return 2;

    struct Outer views = {{{values + 1}}};
    views.items[0].rows[-1][1] += 1;
    if (values[0][1] != 3) return 3;

    struct ConstPointeeView const_pointee = {values};
    if (const_pointee.rows[2][1] != 6) return 4;
    struct ConstSlotView const_slot = {values};
    const_slot.rows[0][0] = 7;
    if (values[0][0] != 7) return 5;

    if (sizeof(views.items[0].rows[0][0]) != sizeof(values[0][0])) return 6;
    return 0;
}
