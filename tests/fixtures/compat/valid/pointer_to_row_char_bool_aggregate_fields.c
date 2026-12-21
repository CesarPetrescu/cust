struct CharView { char (*rows)[2]; };
struct BoolView { _Bool (*rows)[2]; };
struct ConstCharPointeeView { const char (*rows)[2]; };
struct ConstBoolSlotView { _Bool (* const rows)[2]; };
struct CharOuter { struct CharView items[1]; };
struct BoolOuter { struct BoolView items[1]; };

int read_char(struct CharView view) {
    struct CharView copy = view;
    copy.rows[1][0] += 1;
    return copy.rows[1][0];
}

int read_bool(struct BoolView view) {
    struct BoolView copy = view;
    copy.rows[1][0] = 0;
    return copy.rows[1][0];
}

int main(void) {
    char chars[3][2] = {{1, 2}, {3, 4}, {5, 6}};
    struct CharView char_view = {chars};
    if (read_char(char_view) != 4) return 1;
    if (chars[1][0] != 4) return 2;

    struct CharOuter char_outer = {{{chars + 1}}};
    char_outer.items[0].rows[-1][1] += 1;
    if (chars[0][1] != 3) return 3;
    char_view.rows = chars + 1;
    if (char_view.rows[0][1] != 4) return 4;

    struct ConstCharPointeeView const_char = {chars};
    if (const_char.rows[2][1] != 6) return 5;

    _Bool bits[3][2] = {{0, 1}, {1, 1}, {1, 0}};
    struct BoolView bool_view = {bits};
    if (read_bool(bool_view) != 0) return 6;
    if (bits[1][0] != 0) return 7;

    struct BoolOuter bool_outer = {{{bits + 1}}};
    bool_outer.items[0].rows[-1][1] = 0;
    if (bits[0][1] != 0) return 8;
    bool_view.rows = bits + 1;
    if (bool_view.rows[0][1] != 1) return 9;

    struct ConstBoolSlotView const_bool_slot = {bits};
    const_bool_slot.rows[2][1] = 1;
    if (bits[2][1] != 1) return 10;

    if (sizeof(char_outer.items[0].rows[0][0]) != sizeof(chars[0][0])) return 11;
    if (sizeof(bool_outer.items[0].rows[0][0]) != sizeof(bits[0][0])) return 12;
    return 0;
}
