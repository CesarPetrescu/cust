typedef int Row[2];
struct View { Row *row; };

Row *select_row(struct View *view);
Row *select_row(struct View *view) {
    return view->row;
}

Row *forward_row(struct View views[1]) {
    return select_row(views);
}

int main(void) {
    int values[2][2] = {{1, 2}, {3, 4}};
    struct View views[1] = {{values}};
    Row *row = forward_row(views);

    if (sizeof(forward_row(views)) != sizeof(int *)) return 1;
    if (sizeof(forward_row(views)[0][0]) != sizeof(int)) return 2;
    row[1][1] = 8;
    return row[0][0] + values[1][1];
}
