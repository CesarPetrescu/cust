typedef int Row[2];
struct View { Row *row; Row *rows[2]; };

int main(void) {
    int values[2][2] = {{1, 2}, {3, 4}};
    struct View view = {values, {values, values + 1}};
    struct View *slot = &view;
    int marker = 0;

    if (sizeof(view.row[marker++][marker++]) != sizeof(values[0][0])) return 1;
    if (marker != 0) return 2;
    if (sizeof(view.rows) != 2 * sizeof(view.rows[0])) return 3;
    if (sizeof(view.row[0]) != sizeof(Row)) return 4;
    if (view.row[1][0] != 3) return 5;

    slot->row = values + 1;
    if (slot->row[0][1] != 4) return 6;

    view.rows[0] = values;
    view.rows[1] = values + 1;
    if (view.rows[1][0][1] != 4) return 7;
    return 0;
}
