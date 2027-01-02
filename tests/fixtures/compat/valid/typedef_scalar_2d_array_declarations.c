typedef int Row[3];
typedef char Bytes[2];
typedef _Bool Flags[2];
typedef double Reals[2];

Row global[] = {{1, 2, 3}, {4, 5, 6}};

int main(void) {
    Row fixed[2] = {{7, 8, 9}, {10, 11, 12}};
    Row other[1] = {{13, 14, 15}};
    Row inferred[] = {{16, 17, 18}, {19, 20, 21}};
    static Row local[1] = {{22, 23, 24}};
    Bytes bytes[] = {{'A', 'B'}};
    Flags flags[] = {{1, 0}, {2, 3}};
    Reals reals[] = {{1.5, 2.5}};
    int marker = 0;
    Row counted[] = {{marker = marker + 1, 2, 3}};
    int *row = inferred[1];

    if (marker != 1) return 1;
    if (sizeof(global) != 2 * sizeof(Row)) return 2;
    if (sizeof(global[0]) != sizeof(Row)) return 3;
    if (sizeof(fixed) != 2 * sizeof(Row)) return 4;
    if (sizeof(other) != sizeof(Row)) return 5;
    if (sizeof(inferred) != 2 * sizeof(Row)) return 6;
    if (sizeof(counted) != sizeof(Row)) return 7;
    if (row[2] != 21) return 8;
    if (global[1][2] != 6) return 9;
    if (fixed[1][2] + other[0][2] + local[0][2] != 51) return 10;
    if (bytes[0][1] != 'B') return 11;
    if (flags[1][1] != 1) return 12;
    if (reals[0][1] != 2.5) return 13;

    for (Row values[] = {{30, 31, 32}, {33, 34, 35}}; marker == 1; marker = 2) {
        if (values[1][2] != 35) return 14;
        return 0;
    }
    return 15;
}
