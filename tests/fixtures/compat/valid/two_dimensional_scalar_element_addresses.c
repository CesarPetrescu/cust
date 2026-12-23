struct Table { int values[2][2]; };
struct TableOuter { struct Table items[1]; };
struct IntView { int (*rows)[2]; };
struct IntOuter { struct IntView items[1]; };

int main(void) {
    int values[2][2] = {{1, 2}, {3, 4}};
    int *integer_pointer = &values[1][0];
    *integer_pointer = 8;
    if (values[1][0] != 8) return 1;

    double doubles[2][2] = {{1.0, 2.0}, {3.0, 4.0}};
    double *double_pointer = &doubles[0][1];
    *double_pointer = 7.5;
    if (doubles[0][1] != 7.5) return 2;

    char chars[2][2] = {{1, 2}, {3, 4}};
    char *char_pointer = &chars[1][1];
    *char_pointer = 9;
    if (chars[1][1] != 9) return 3;

    _Bool bits[2][2] = {{0, 1}, {1, 1}};
    _Bool *bool_pointer = &bits[0][1];
    *bool_pointer = 0;
    if (bits[0][1] != 0) return 4;

    struct Table table = {{{1, 2}, {3, 4}}};
    int *table_pointer = &table.values[1][1];
    *table_pointer = 12;
    if (table.values[1][1] != 12) return 5;

    struct TableOuter tables = {{{{{1, 2}, {3, 4}}}}};
    int *element_pointer = &tables.items[0].values[1][0];
    *element_pointer = 13;
    if (tables.items[0].values[1][0] != 13) return 6;

    int row = 0;
    int column = 0;
    int *indexed_pointer = &values[row++][column++];
    if (row != 1 || column != 1 || indexed_pointer != values[0]) return 7;

    struct IntView view = {values};
    int *field_pointer = &view.rows[0][1];
    *field_pointer = 14;
    if (values[0][1] != 14) return 8;

    struct IntOuter views = {{{values}}};
    int *embedded_pointer = &views.items[0].rows[1][1];
    *embedded_pointer = 15;
    if (values[1][1] != 15) return 9;

    struct IntView *view_pointer = &view;
    int *arrow_pointer = &view_pointer->rows[0][0];
    *arrow_pointer = 16;
    if (values[0][0] != 16) return 10;

    if (sizeof(&values[1][0]) != sizeof(int *)) return 11;
    return 0;
}
