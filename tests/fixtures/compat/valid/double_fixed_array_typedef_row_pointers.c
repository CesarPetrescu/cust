typedef double Row[3];
struct View { Row *row; };
struct Views { Row *rows[2]; };

double values[2][3] = {{1.5, 2.5, 3.5}, {4.5, 5.5, 6.5}};

Row *select_row(struct View *view) { return view->row; }
Row *forward_row(struct View *view) { return select_row(view); }
double read_row(Row *row) { return row[0][2]; }

int main(void) {
    struct View view = {values + 1};
    struct View *slot = &view;
    struct View copy = view;
    struct Views views = {{values, values + 1}};
    Row *row = forward_row(&view);

    if (view.row[0][2] != 6.5) return 1;
    if (slot->row[0][2] != 6.5) return 2;
    if (read_row(row) != 6.5) return 3;
    if (sizeof(row[0][0]) != sizeof(double)) return 4;
    if (sizeof(row) != sizeof(double *)) return 5;
    if (views.rows[1][0][2] != 6.5) return 6;
    if (sizeof(views.rows) != 2 * sizeof(views.rows[0])) return 7;

    slot->row[0][0] = 7.5;
    if (values[1][0] != 7.5) return 8;
    copy.row[0][1] = 8.5;
    if (values[1][1] != 8.5) return 9;
    return 0;
}
