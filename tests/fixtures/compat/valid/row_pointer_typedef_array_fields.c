typedef int (*RowPtr)[2];
typedef double (*DoubleRowPtr)[2];
struct View { RowPtr rows[2]; };
struct DoubleView { DoubleRowPtr rows[1]; };

int main(void) {
    int values[2][2] = {{1, 2}, {3, 4}};
    struct View view = {{values, values + 1}};
    struct View designated = {.rows[1] = values + 1};
    double doubles[1][2] = {{1.5, 2.5}};
    struct DoubleView double_view = {{doubles}};

    if (view.rows[1][0][1] != 4) return 1;
    if (designated.rows[1][0][1] != 4) return 2;
    if (double_view.rows[0][0][1] != 2.5) return 3;
    if (sizeof(view.rows) != 2 * sizeof(view.rows[0])) return 4;
    if (sizeof(view.rows[0][0]) != 2 * sizeof(int)) return 5;
    if (sizeof(double_view.rows[0][0]) != 2 * sizeof(double)) return 6;
    return 0;
}
