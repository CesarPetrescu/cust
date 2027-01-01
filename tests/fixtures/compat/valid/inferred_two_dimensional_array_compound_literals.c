typedef int Row[3];

int calls;

int next_value(void) {
    calls += 1;
    return 4;
}

int main(void) {
    int (*row)[3] = (int[][3]){{1, 2, 3}, {4, 5, 6}};
    int (*alias_row)[3] = (Row[]){{7, 8, 9}, {10, 11, 12}};
    double (*double_row)[2] = (double[][2]){{1.5, 2.5}, {3.5, 4.5}};
    if (row[1][2] != 6 || alias_row[0][2] != 9 || double_row[1][0] != 3.5) {
        return 1;
    }

    int size = sizeof((int[][3]){{next_value(), 2, 3}, {4, 5, 6}});
    if (calls != 0 || size != 6 * sizeof(int)) return 2;
    if (sizeof((Row[]){{1, 2, 3}, {4, 5, 6}}) != 6 * sizeof(int)) return 3;
    if (sizeof(((double[][2]){{1.5, 2.5}})[0]) != 2 * sizeof(double)) return 4;
    return 0;
}
