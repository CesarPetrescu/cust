typedef double Row[2];
typedef Row *Rows[2];
struct View { Rows rows; };

Rows *select_rows(struct View *view);
Rows *select_rows(struct View *view) {
    return &view->rows;
}

Rows *forward_rows(struct View *view) {
    return select_rows(view);
}

int read_rows(Rows rows) {
    return (int)rows[1][0][1];
}

int main(void) {
    double values[2][2] = {{1.0, 2.0}, {3.0, 4.0}};
    struct View view = {{values, values + 1}};
    Rows *rows = forward_rows(&view);
    int marker = 0;

    if (sizeof(forward_rows(&view)) != sizeof(rows)) return 1;
    if (sizeof(*rows) != sizeof(view.rows)) return 2;
    if (sizeof((*rows)[marker++][0][marker++]) != sizeof(double)) return 3;
    if (marker != 0) return 4;
    if (read_rows(view.rows) != 4) return 5;
    return (int)(*rows)[1][0][1];
}
