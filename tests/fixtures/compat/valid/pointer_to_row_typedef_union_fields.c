typedef int (*IntRow)[2];
typedef double (*DoubleRow)[2];
typedef char (*CharRow)[2];
typedef _Bool (*BoolRow)[2];

union IntView { IntRow rows; };
union DoubleView { DoubleRow rows; };
union CharView { CharRow rows; };
union BoolView { BoolRow rows; };

int main(void) {
    int ints[2][2] = {{1, 2}, {3, 4}};
    double doubles[2][2] = {{1.5, 2.5}, {3.5, 4.5}};
    char chars[2][2] = {{1, 2}, {3, 4}};
    _Bool bools[2][2] = {{1, 0}, {0, 1}};
    union IntView int_view = {ints};
    union DoubleView double_view = {doubles};
    union CharView char_view = {chars};
    union BoolView bool_view = {bools};

    if (int_view.rows[1][0] != 3) return 1;
    if (double_view.rows[1][0] != 3.5) return 2;
    if (char_view.rows[0][1] != 2) return 3;
    if (!bool_view.rows[0][0] || bool_view.rows[0][1]) return 4;

    int_view.rows[0][1] = 6;
    double_view.rows[0][1] = 6.5;
    char_view.rows[0][1] = 8;
    bool_view.rows[0][1] = 1;
    if (ints[0][1] != 6 || doubles[0][1] != 6.5) return 5;
    if (chars[0][1] != 8 || !bools[0][1]) return 6;
    return 0;
}
