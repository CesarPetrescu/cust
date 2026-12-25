typedef double (*DoubleRowPtr)[2];
typedef char (*CharRowPtr)[2];
typedef _Bool (*BoolRowPtr)[2];

int read_direct_double(double (*rows[2])[2]) {
    if (sizeof(rows[0][0][0]) != sizeof(double)) return 1;
    return rows[1][0][1] == 4.5 ? 0 : 3;
}

int read_typedef_double(DoubleRowPtr rows[1]) {
    return rows[0][0][1] == 2.5 ? 0 : 1;
}

int write_typedef_char(CharRowPtr rows[1], char values[1][2]) {
    rows[0] = values;
    rows[0][0][1] = 'Z';
    return values[0][1] == 'Z' ? 0 : 1;
}

int write_typedef_bool(BoolRowPtr rows[1], _Bool values[1][2]) {
    rows[0] = values;
    rows[0][0][0] = 7;
    return values[0][0] == 1 ? 0 : 1;
}

int main(void) {
    double doubles[2][2] = {{1.5, 2.5}, {3.5, 4.5}};
    double (*double_rows[2])[2] = {doubles, doubles + 1};
    if (read_direct_double(double_rows) != 0) return 1;

    DoubleRowPtr aliased[1] = {doubles};
    if (read_typedef_double(aliased) != 0) return 2;

    char chars[1][2] = {{'a', 'b'}};
    char other_chars[1][2] = {{'x', 'y'}};
    CharRowPtr char_rows[1] = {other_chars};
    if (write_typedef_char(char_rows, chars) != 0) return 3;
    if (char_rows[0] != chars) return 8;

    _Bool flags[1][2] = {{0, 1}};
    _Bool other_flags[1][2] = {{1, 0}};
    BoolRowPtr bool_rows[1] = {other_flags};
    if (write_typedef_bool(bool_rows, flags) != 0) return 4;
    if (bool_rows[0] != flags) return 9;

    if (sizeof(double_rows[0][0]) != 2 * sizeof(double)) return 5;
    if (sizeof(char_rows[0][0]) != 2 * sizeof(char)) return 6;
    if (sizeof(bool_rows[0][0]) != 2 * sizeof(_Bool)) return 7;
    return 0;
}
