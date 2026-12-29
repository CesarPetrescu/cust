typedef int Row[2];
typedef Row *Rows[2];
struct View { Rows rows; };

Rows *select_rows(struct View *view);
Rows *select_rows(struct View *view) {
    return &view->rows;
}

Rows *forward_rows(struct View *view) {
    return select_rows(view);
}

int main(void) {
    int values[2][2] = {{1, 2}, {3, 4}};
    struct View view = {{values, values + 1}};
    Rows *rows = forward_rows(&view);
    int marker = 0;

    if (sizeof(forward_rows(&view)) != sizeof(rows)) return 1;
    if (sizeof(*rows) != sizeof(view.rows)) return 2;
    if (sizeof((*rows)[marker++][0][marker++]) != sizeof(int)) return 3;
    if (marker != 0) return 4;
    return (*rows)[1][0][1];
}
