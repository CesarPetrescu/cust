struct Pair { int x; int y; };
typedef struct Pair Row[2];
typedef Row *RowPtr;
typedef const struct Pair ConstRow[2];
typedef ConstRow *ConstRowPtr;

Row values[2] = {
    {{1, 2}, {3, 4}},
    {{5, 6}, {7, 8}}
};

RowPtr get_row(void);
RowPtr forward_row(RowPtr row);
ConstRowPtr get_const_row(void);

RowPtr get_row(void) {
    return values + 1;
}

RowPtr forward_row(RowPtr row) {
    return row;
}

ConstRowPtr get_const_row(void) {
    return values;
}

int read_row(ConstRowPtr row) {
    return row[0][1].y;
}

int main(void) {
    RowPtr row = forward_row(get_row());
    if (row[0][1].y != 8) return 1;
    if (read_row(get_const_row()) != 4) return 2;
    int marker = 0;
    if (sizeof(get_row()[marker++][marker++].x) != sizeof(int)) return 3;
    if (marker != 0) return 4;
    return 0;
}
