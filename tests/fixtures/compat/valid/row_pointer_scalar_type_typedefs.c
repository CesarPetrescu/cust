typedef char (*CharRow)[2];
typedef _Bool (*BoolRow)[2];

CharRow global_rows[1];

struct Views {
    CharRow chars[2];
    BoolRow flags[2];
};

int main(void) {
    char chars[2][2] = {{'a', 'b'}, {'c', 'd'}};
    _Bool flags[2][2] = {{1, 0}, {1, 1}};
    CharRow local_rows[2] = {chars, chars + 1}, other[1] = {chars + 1};
    global_rows[0] = chars + 1;
    struct Views view = {{chars, chars + 1}, {flags, flags + 1}};
    struct Views designated = {.chars[1] = chars + 1, .flags[0] = flags};

    if (local_rows[1][0][1] != 'd' || other[0][0][0] != 'c') return 1;
    if (global_rows[0][0][0] != 'c') return 2;
    if (view.chars[1][0][1] != 'd' || view.flags[1][0][1] != 1) return 3;
    if (designated.chars[1][0][1] != 'd' || designated.flags[0][0][1] != 0) return 4;

    view.chars[0][0][1] = 'Z';
    view.flags[0][0][1] = 1;
    if (chars[0][1] != 'Z' || flags[0][1] != 1) return 5;

    if (sizeof(local_rows) != 2 * sizeof(local_rows[0])) return 6;
    if (sizeof(local_rows[0][0]) != 2 * sizeof(char)) return 7;
    if (sizeof(view.flags) != 2 * sizeof(view.flags[0])) return 8;
    if (sizeof(view.flags[0][0]) != 2 * sizeof(_Bool)) return 9;
    return 0;
}
