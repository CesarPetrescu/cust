int global_values[2][2] = {{1, 2}, {3, 4}};
int (*global_rows[2])[2] = {global_values, global_values + 1},
    (*global_other[1])[2] = {global_values + 1};

int main(void) {
    int values[2][2] = {{5, 6}, {7, 8}};
    int (*rows[2])[2] = {values, values + 1}, (*other[1])[2] = {values + 1};
    if (rows[1][0][1] != 8) return 1;
    if (other[0][0][0] != 7) return 2;
    if (global_rows[1][0][0] != 3 || global_other[0][0][1] != 4) return 3;
    if (sizeof(rows) != 2 * sizeof(rows[0])) return 4;
    if (sizeof(rows[0][0]) != 2 * sizeof(int)) return 5;
    int marker = 0;
    if (sizeof(rows[marker++][0][marker++]) != sizeof(int)) return 6;
    if (marker != 0) return 7;
    return 0;
}
