typedef int Row[2];
typedef const int ConstRow[2];

Row *selected;
int values[2][2] = {{1, 2}, {3, 4}};

int read_row(Row *row) {
    return row[0][1];
}

int read_const_row(ConstRow *row) {
    return row[0][1];
}

int main(void) {
    Row *first = values, *second = values + 1;
    ConstRow *view = values + 1;
    int marker = 0;

    selected = second;
    if (sizeof(*first) != 2 * sizeof(int)) return 1;
    if (sizeof(first[marker++][marker++]) != sizeof(int)) return 2;
    if (marker != 0) return 3;
    if (read_row(values + 1) != 4) return 4;
    if (read_const_row(values + 1) != 4) return 5;
    return first[0][1] + second[0][0] + view[0][1] + selected[0][0];
}
