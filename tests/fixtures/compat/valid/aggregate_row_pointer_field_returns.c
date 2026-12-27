typedef int (*Row)[2];
struct View { Row rows; };
struct ViewArray { Row rows[1]; };

Row select_row(struct View *view) {
    return view->rows;
}

Row select_array_row(struct ViewArray *view) {
    return view->rows[0];
}

int main(void) {
    int values[2][2] = {{1, 2}, {3, 4}};
    struct View view;
    struct ViewArray array;
    view.rows = values;
    array.rows[0] = values;
    Row row = select_row(&view);
    if (row[0][1] != 2) return 1;
    row = select_array_row(&array);
    if (row[1][0] != 3) return 2;
    if (sizeof(select_row(&view)) != sizeof(Row)) return 3;
    if (sizeof(select_row(&view)[0][0]) != sizeof(int)) return 4;
    return row[0][0] + values[1][1];
}
