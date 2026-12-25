typedef int (*RowPtr)[2];
typedef const int (*ConstRowPtr)[2];

int read_direct(int (*rows[2])[2]) {
    return rows[1][0][1];
}

int write_typedef(ConstRowPtr rows[1], int values[1][2]) {
    rows[0] = values;
    return rows[0][0][0] == 1 ? 0 : 1;
}

int forward_direct(int (*rows[2])[2]) {
    return read_direct(rows);
}

int main(void) {
    int values[2][2] = {{1, 2}, {3, 4}};
    int (*rows[2])[2] = {values, values + 1};
    if (forward_direct(rows) != 4) return 1;

    ConstRowPtr const_rows[1] = {values};
    int one[1][2] = {{1, 2}};
    if (write_typedef(const_rows, one) != 0) return 2;
    if (rows[1][0][1] != 4) return 3;

    if (sizeof(rows[0][0][1]) != sizeof(int)) return 4;
    return 0;
}
