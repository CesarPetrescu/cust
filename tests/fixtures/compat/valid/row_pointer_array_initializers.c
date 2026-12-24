typedef int Row[3];

int values[2][3] = {{1, 2, 3}, {4, 5, 6}};
int (*get_rows(void))[3] { return values; }
int (*global_rows[2])[3] = {values, values + 1};
int (*logical_rows[3])[3] = {
    values + (0 && get_rows()),
    values + (1 || get_rows()),
    1 ? values : get_rows()
};

int main(void) {
    int (*rows[2])[3] = {values, values + 1};
    Row *aliases[3] = {[2] = values + 1, [0] = values};
    static int (*static_rows[1])[3] = {values};

    if (rows[0][1][2] + rows[1][0][0] != 10) return 1;
    if (global_rows[1][0][0] != 4) return 2;
    if (aliases[1] != 0 || aliases[2][0][2] != 6) return 3;
    if (aliases[0][1][2] != 6) return 4;
    if (static_rows[0][0][2] != 3) return 5;
    if (sizeof(rows) != 2 * sizeof(rows[0])) return 6;
    if (sizeof(rows[0][0]) != 3 * sizeof(int)) return 7;

    char chars[1][2] = {{3, 4}};
    char (*char_rows[1])[2] = {chars};
    _Bool bools[1][2] = {{0, 1}};
    _Bool (*bool_rows[1])[2] = {bools};
    double doubles[1][2] = {{1.5, 2.5}};
    double (*double_rows[1])[2] = {doubles};
    if (char_rows[0][0][1] != 4) return 8;
    if (bool_rows[0][0][1] != 1) return 9;
    if (double_rows[0][0][1] != 2.5) return 10;
    if (logical_rows[0][0][0] != 1 || logical_rows[1][0][0] != 4
        || logical_rows[2][0][0] != 1) return 11;
    return 0;
}
