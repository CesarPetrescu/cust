typedef int (*RowPtr)[2];
typedef double (*DoubleRowPtr)[2];
RowPtr global_rows[1];

int main(void) {
    int values[2][2] = {{1, 2}, {3, 4}};
    RowPtr rows[2] = {values, values + 1}, other[1] = {values + 1};
    DoubleRowPtr doubles[1];
    double dvalues[1][2] = {{1.5, 2.5}};
    doubles[0] = dvalues;
    global_rows[0] = values;
    int marker = 0;

    if (global_rows[0][1][1] != 4) return 1;
    if (rows[1][0][1] != 4) return 2;
    if (other[0][0][0] != 3) return 3;
    if (doubles[0][0][1] != 2.5) return 4;
    if (sizeof(rows) != 2 * sizeof(rows[0])) return 5;
    if (sizeof(rows[0][0]) != 2 * sizeof(int)) return 6;
    if (sizeof(rows[marker++][0][marker++]) != sizeof(int)) return 7;
    if (marker != 0) return 8;
    if (sizeof(global_rows) != sizeof(global_rows[0])) return 9;
    return 0;
}
